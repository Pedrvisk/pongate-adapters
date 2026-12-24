use std::io::{self, Read};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use base64::{Engine, engine::general_purpose::STANDARD};
use pongate_adapter_sdk::v1::{Reply, ReplyOutput, Request, VERSION, worker_loop};
use reqwest::header::{CONTENT_TYPE, HeaderMap, HeaderName, HeaderValue};
use reqwest::{Method, Url, blocking::Client, redirect::Policy};
use serde_json::{Value, json};

#[cfg(test)]
mod tests;
mod xml;

const MAX_BYTES: usize = 1024 * 1024;
const TIMEOUT: Duration = Duration::from_secs(30);
type Result<T> = std::result::Result<T, &'static str>;

fn allows(rule: &str, host: &str, port: u16) -> bool {
    let Some((name, service)) = rule.rsplit_once(':') else {
        return false;
    };
    let host = host.trim_end_matches('.');
    let name = name.to_ascii_lowercase();
    let matches = match name.strip_prefix("*.") {
        Some(suffix) => host.ends_with(&format!(".{suffix}")),
        None => host == name,
    };
    matches && (service == "*" || service.parse::<u16>() == Ok(port))
}

fn destination(request: &Request<'_>) -> Result<Url> {
    let invalid = "invalid HTTP URL";
    let input = request.attr("url").ok_or(invalid)?;
    let (_, rest) = input.split_once("://").ok_or(invalid)?;
    let authority = rest.split(['/', '?', '#']).next().ok_or(invalid)?;
    if authority.is_empty()
        || authority.contains('@')
        || input.contains(['\\', '#'])
        || input.chars().any(|c| c.is_control() || c.is_whitespace())
    {
        return Err(invalid);
    }
    let url = Url::parse(input).map_err(|_| invalid)?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err(invalid);
    }
    let host = url.host_str().ok_or(invalid)?;
    let port = url
        .port_or_known_default()
        .filter(|p| *p != 0)
        .ok_or(invalid)?;
    if !request.net.iter().any(|rule| allows(rule, host, port)) {
        return Err("HTTP destination not allowed");
    }
    Ok(url)
}

struct Basic<'a> {
    password: &'a str,
    token: String,
}

fn authorization<'a>(request: &'a Request<'_>, url: &Url) -> Result<Option<Basic<'a>>> {
    if request.attr("credential").is_none() {
        return Ok(None);
    }
    if url.scheme() != "https" {
        return Err("HTTP Basic authentication requires HTTPS");
    }
    let invalid = "HTTP credential unavailable or invalid";
    let login = request.credential.as_ref().ok_or(invalid)?;
    let user = login.username.as_deref().ok_or(invalid)?;
    if user.trim().is_empty() || user.contains(':') || login.password.is_empty() {
        return Err(invalid);
    }
    Ok(Some(Basic {
        password: &login.password,
        token: STANDARD.encode(format!("{user}:{}", login.password)),
    }))
}

fn reflected(value: &Value, secret: &str) -> bool {
    match value {
        Value::String(s) => s.contains(secret),
        Value::Array(items) => items.iter().any(|v| reflected(v, secret)),
        Value::Object(items) => items
            .iter()
            .any(|(k, v)| k.contains(secret) || reflected(v, secret)),
        _ => false,
    }
}

fn timeout(request: &Request<'_>) -> Result<Duration> {
    let ms = request
        .attr("timeout_ms")
        .unwrap_or("0")
        .parse::<u64>()
        .map_err(|_| "invalid HTTP timeout_ms")?;
    Ok(if ms == 0 {
        TIMEOUT
    } else {
        Duration::from_millis(ms).min(TIMEOUT)
    })
}

fn request_headers(request: &Request<'_>) -> Result<HeaderMap> {
    let invalid = "invalid or unsupported HTTP header";
    let mut headers = HeaderMap::new();
    if let Some(input) = request.attr("headers") {
        let fields: std::collections::BTreeMap<String, String> =
            serde_json::from_str(input).map_err(|_| invalid)?;
        for (key, value) in fields {
            let name = HeaderName::from_bytes(key.as_bytes()).map_err(|_| invalid)?;
            if !matches!(
                name.as_str(),
                "accept"
                    | "accept-language"
                    | "content-type"
                    | "if-match"
                    | "if-none-match"
                    | "user-agent"
                    | "soapaction"
                    | "x-request-id"
            ) || headers.contains_key(&name)
            {
                return Err(invalid);
            }
            headers.insert(name, HeaderValue::from_str(&value).map_err(|_| invalid)?);
        }
    }
    if let Some(action) = request.attr("soap_action") {
        if action.contains('"') {
            return Err(invalid);
        }
        headers.insert(
            "soapaction",
            HeaderValue::from_str(&format!("\"{action}\"")).map_err(|_| invalid)?,
        );
    }
    if let Some(kind) = request.attr("content_type") {
        headers.insert(
            CONTENT_TYPE,
            HeaderValue::from_str(kind).map_err(|_| invalid)?,
        );
    } else if !request.body.is_empty() && !headers.contains_key(CONTENT_TYPE) {
        let kind =
            if headers.contains_key("soapaction") || request.body.trim_start().starts_with('<') {
                "text/xml; charset=utf-8"
            } else {
                "application/json"
            };
        headers.insert(CONTENT_TYPE, HeaderValue::from_static(kind));
    }
    Ok(headers)
}

fn looks_xml(raw: &str, headers: &HeaderMap) -> bool {
    let kind = headers
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let start = raw.trim_start_matches('\u{feff}').trim_start();
    if matches!(kind.as_str(), "text/html" | "application/xhtml+xml")
        || ["<html", "<!doctype html"].iter().any(|prefix| {
            start
                .get(..prefix.len())
                .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
        })
    {
        return false;
    }
    kind.ends_with("/xml") || kind.ends_with("+xml") || start.starts_with('<')
}

fn output(
    status: u16,
    raw: String,
    headers: &HeaderMap,
    mode: &str,
    fail: bool,
    basic: Option<Basic<'_>>,
) -> Result<ReplyOutput> {
    let mut json = Value::Null;
    let mut xml = Value::Null;
    match mode {
        "json" => json = serde_json::from_str(&raw).map_err(|_| "invalid JSON response")?,
        "xml" => xml = xml::parse(&raw)?,
        "auto" if looks_xml(&raw, headers) => xml = xml::parse(&raw).unwrap_or(Value::Null),
        "auto" => json = serde_json::from_str(&raw).unwrap_or(Value::Null),
        "text" => (),
        _ => return Err("invalid HTTP response mode"),
    }
    let fault = xml::fault(&xml);
    let ok = (200..300).contains(&status) && fault.is_none();
    if fail && !ok {
        return Err("HTTP error status or SOAP fault");
    }
    let mut safe = serde_json::Map::new();
    for name in [
        "content-type",
        "content-length",
        "date",
        "etag",
        "last-modified",
        "retry-after",
        "x-request-id",
    ] {
        if let Some(value) = headers.get(name).and_then(|v| v.to_str().ok()) {
            safe.insert(name.into(), Value::String(value.into()));
        }
    }
    let safe = Value::Object(safe);
    if let Some(auth) = basic
        && [auth.password, &auth.token].iter().any(|s| {
            raw.contains(*s) || reflected(&json, s) || reflected(&xml, s) || reflected(&safe, s)
        })
    {
        return Err("HTTP response contains credentials");
    }
    Ok(ReplyOutput::structured(
        raw,
        json!({"status": status, "ok": ok, "headers": safe, "json": json, "xml": xml, "fault": fault}),
    ))
}

fn execute(request: Request<'_>) -> Result<ReplyOutput> {
    let url = destination(&request)?;
    let basic = authorization(&request, &url)?;
    let timeout = timeout(&request)?;
    let headers = request_headers(&request)?;
    let mode = request.attr("response").unwrap_or("auto");
    if !matches!(mode, "auto" | "json" | "xml" | "text") {
        return Err("invalid HTTP response mode");
    }
    let fail = request
        .attr("fail_on_error")
        .unwrap_or("false")
        .parse::<bool>()
        .map_err(|_| "invalid HTTP fail_on_error")?;
    let method = match request
        .attr("method")
        .unwrap_or("GET")
        .to_ascii_uppercase()
        .as_str()
    {
        "GET" => Method::GET,
        "HEAD" => Method::HEAD,
        "POST" => Method::POST,
        "PUT" => Method::PUT,
        "PATCH" => Method::PATCH,
        "DELETE" => Method::DELETE,
        _ => return Err("unsupported HTTP method"),
    };
    let failed = "HTTP request failed";
    let client = Client::builder()
        .no_proxy()
        .redirect(Policy::none())
        .timeout(timeout)
        .build()
        .map_err(|_| failed)?;
    let mut builder = client.request(method, url).headers(headers);
    if let Some(auth) = &basic {
        let mut header = reqwest::header::HeaderValue::from_str(&format!("Basic {}", auth.token))
            .map_err(|_| failed)?;
        header.set_sensitive(true);
        builder = builder.header(reqwest::header::AUTHORIZATION, header);
    }
    if !request.body.is_empty() {
        builder = builder.body(request.body.to_string());
    }
    let start = Instant::now();
    let mut response = builder.send().map_err(|err| {
        if err.is_timeout() {
            "HTTP request timed out"
        } else {
            failed
        }
    })?;
    let mut bytes = Vec::new();
    let mut chunk = [0; 8192];
    loop {
        let count = response.read(&mut chunk).map_err(|_| failed)?;
        if start.elapsed() >= timeout {
            return Err("HTTP request timed out");
        }
        if count == 0 {
            break;
        }
        if bytes.len() + count > MAX_BYTES {
            return Err("HTTP response exceeds 1 MiB");
        }
        bytes.extend_from_slice(&chunk[..count]);
    }
    let raw = String::from_utf8(bytes).map_err(|_| "HTTP response is not UTF-8")?;
    output(
        response.status().as_u16(),
        raw,
        response.headers(),
        mode,
        fail,
        basic,
    )
}

fn main() -> ExitCode {
    let result = worker_loop(
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        |request| match request {
            Ok(r) if r.version == VERSION && r.tag == "http" => match execute(r) {
                Ok(output) => Reply::success(output),
                Err(error) => Reply::failure(error),
            },
            Ok(_) => Reply::failure("unsupported version or tag"),
            Err(_) => Reply::failure("invalid request"),
        },
    );
    if result.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
