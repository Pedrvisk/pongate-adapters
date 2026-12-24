use super::*;
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread;

fn request(url: &str, rule: &str) -> Request<'static> {
    serde_json::from_value(json!({
        "version": VERSION, "session": 1, "tag": "http",
        "target": {"host":"device", "port":22, "platform":"test"},
        "body":"", "attrs":{"url": url}, "config":{}, "vars":{}, "db":[], "net":[rule],
        "credential":{"username":"reader", "password":"hidden"}
    }))
    .unwrap()
}

fn exchange(status: &str, body: &str) -> Result<ReplyOutput> {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = listener.local_addr().unwrap().to_string();
    let mut r = request(&format!("http://{endpoint}/health"), &endpoint);
    r.attrs.to_mut().insert("method".into(), "post".into());
    r.attrs
        .to_mut()
        .insert("headers".into(), r#"{"Accept":"application/json"}"#.into());
    r.body = "{}".into();
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nX-Request-ID: abc\r\nSet-Cookie: session=hidden\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let server = thread::spawn(move || {
        let (mut socket, _) = listener.accept().unwrap();
        socket.set_read_timeout(Some(TIMEOUT)).unwrap();
        let mut input = BufReader::new(&socket);
        let mut line = String::new();
        input.read_line(&mut line).unwrap();
        assert_eq!(line, "POST /health HTTP/1.1\r\n");
        let mut accept = false;
        loop {
            line.clear();
            assert_ne!(input.read_line(&mut line).unwrap(), 0);
            if line == "\r\n" {
                break;
            }
            assert!(!line.to_ascii_lowercase().starts_with("authorization:"));
            accept |= line.eq_ignore_ascii_case("accept: application/json\r\n");
        }
        assert!(accept);
        let mut data = [0; 2];
        input.read_exact(&mut data).unwrap();
        assert_eq!(&data, b"{}");
        socket.write_all(reply.as_bytes()).unwrap();
    });
    let output = execute(r)?;
    server.join().unwrap();
    Ok(output)
}

#[test]
fn silent_endpoint_hits_request_deadline() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = listener.local_addr().unwrap().to_string();
    let mut r = request(&format!("http://{endpoint}"), &endpoint);
    r.attrs.to_mut().insert("timeout_ms".into(), "100".into());
    assert_eq!(execute(r).err(), Some("HTTP request timed out"));
}

#[test]
fn post_without_device_auth_returns_status_raw_and_json() {
    let body = r#"{"ok":true}"#;
    let output = exchange("201 Created", body).unwrap();
    assert_eq!(output.raw, body);
    let parsed = output.parsed.unwrap();
    assert_eq!(parsed["status"], 201);
    assert_eq!(parsed["json"], json!({"ok":true}));
    assert_eq!(parsed["ok"], true);
    assert_eq!(parsed["headers"]["x-request-id"], "abc");
    assert!(parsed["headers"].get("set-cookie").is_none());
}

#[test]
fn redirects_are_not_followed_and_bodies_are_bounded() {
    let output = exchange("302 Found\r\nLocation: http://127.0.0.1:1/", "moved").unwrap();
    let parsed = output.parsed.unwrap();
    assert_eq!(parsed["status"], 302);
    assert_eq!(parsed["ok"], false);
    assert!(parsed["headers"].get("location").is_none());
    assert_eq!(
        exchange("200 OK", &"a".repeat(MAX_BYTES + 1)).err(),
        Some("HTTP response exceeds 1 MiB")
    );
}

#[test]
fn permissions_check_host_boundaries_and_effective_port() {
    for url in [
        "https://example.com",
        "https://badexample.com",
        "https://a.example.com:444",
        "https://reader:hidden@a.example.com",
        "https://@a.example.com",
        "ftp://a.example.com:443",
    ] {
        assert!(destination(&request(url, "*.example.com:443")).is_err());
    }
    let url = "https://a.example.com/";
    assert!(destination(&request(url, "*.EXAMPLE.com:443")).is_ok());
    assert!(destination(&request(url, "a.example.com:*")).is_ok());
    let mut r = request(url, "a.example.com:443");
    r.net.to_mut().clear();
    assert!(destination(&r).is_err());
}

#[test]
fn basic_requires_explicit_credential_and_https_and_blocks_reflections() {
    let mut r = request("https://example.com", "example.com:443");
    let url = destination(&r).unwrap();
    r.attrs
        .to_mut()
        .insert("credential".into(), "vault-entry".into());
    assert!(authorization(&r, &Url::parse("http://example.com").unwrap()).is_err());
    let auth = authorization(&r, &url).unwrap().unwrap();
    assert_eq!(auth.token, STANDARD.encode("reader:hidden"));
    for raw in [
        auth.token,
        "hidden".into(),
        r#"{"value":"hidd\u0065n"}"#.into(),
    ] {
        assert_eq!(
            output(
                200,
                raw,
                &HeaderMap::new(),
                "auto",
                false,
                authorization(&r, &url).unwrap()
            )
            .err(),
            Some("HTTP response contains credentials")
        );
    }
    r.credential = None;
    assert!(authorization(&r, &url).is_err());
}

#[test]
fn timeout_and_request_headers_are_bounded() {
    let mut r = request("https://example.com", "example.com:443");
    assert_eq!(timeout(&r), Ok(TIMEOUT));
    for (input, expected) in [("0", 30000), ("100", 100), ("30001", 30000)] {
        r.attrs.to_mut().insert("timeout_ms".into(), input.into());
        assert_eq!(timeout(&r), Ok(Duration::from_millis(expected)));
    }
    r.attrs.to_mut().insert("timeout_ms".into(), "-1".into());
    assert!(timeout(&r).is_err());
    for input in [
        r#"{"Authorization":"hidden"}"#,
        r#"{"Host":"elsewhere"}"#,
        r#"{"Cookie":"hidden"}"#,
        r#"{"Accept":"ok\r\nHost: other"}"#,
    ] {
        r.attrs.to_mut().insert("headers".into(), input.into());
        assert!(request_headers(&r).is_err());
    }
    r.attrs.to_mut().remove("headers");
    r.attrs
        .to_mut()
        .insert("soap_action".into(), "urn:Status".into());
    r.attrs
        .to_mut()
        .insert("content_type".into(), "application/soap+xml".into());
    let headers = request_headers(&r).unwrap();
    assert_eq!(headers[CONTENT_TYPE], "application/soap+xml");
    assert_eq!(headers["soapaction"], "\"urn:Status\"");
}

#[test]
fn soap_faults_and_strict_response_modes() {
    let body = r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/"><s:Body><s:Fault><faultstring>Bad request</faultstring></s:Fault></s:Body></s:Envelope>"#;
    let parsed = exchange("200 OK\r\nContent-Type: application/soap+xml", body)
        .unwrap()
        .parsed
        .unwrap();
    assert_eq!(parsed["ok"], false);
    assert!(!parsed["fault"].is_null());
    let headers = HeaderMap::new();
    assert!(output(200, body.into(), &headers, "xml", true, None).is_err());
    assert!(output(500, "{}".into(), &headers, "json", true, None).is_err());
    for mode in ["json", "xml"] {
        assert!(output(200, "not structured".into(), &headers, mode, false, None).is_err());
    }
    assert!(!looks_xml("<HTML></HTML>", &headers));
    assert!(looks_xml("  <data/>", &headers));
    let parsed = output(200, "{}".into(), &headers, "text", false, None)
        .unwrap()
        .parsed
        .unwrap();
    assert!(parsed["json"].is_null());
}
