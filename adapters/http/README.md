# HTTP adapter

`<http>` sends an HTTP or HTTPS request to an explicitly allowed destination.
Native adapters run with the Pongate user's OS permissions. Install only trusted binaries.

## Install and run

Package the binary next to `pongate-adapter.toml`. On Windows, use
`pongate-http.exe` and rename `pongate-adapter.windows.toml` to `pongate-adapter.toml`.
To build the binary from this directory, use Rust 1.95 or later and
`cargo build --release --locked`. The binary is in `target/release`.

Replace `api.example.com` here and in [health.pg](examples/health.pg) with your API host.
Run in Bash or PowerShell with the package in `dist`:

```sh
pongate adapter install ./dist
pongate adapter allow http --net api.example.com:443
pongate run examples/health.pg --device edge-01
```

On Pongate 1.5.0, run `adapter allow` without `PONGATE_DB` in its environment. That version interprets it as an adapter database grant. Keep the inventory setting for `pongate run`.

The URL determines the destination, not the inventory device. No destinations
are allowed by default. Prefer an exact `host:port` grant. `*.example.com:443`
matches subdomains only. `api.example.com:*` allows any port on that host.
Grants match the URL hostname and effective port, not the resolved IP address.
The worker verifies TLS certificates, ignores proxies and never follows redirects.

## Authenticated JSON request

Grant an existing vault username/password with
`pongate adapter allow http --net api.example.com:443 --secret api-reader`.
Only a named `credential` attribute enables Basic authentication, over HTTPS only.
Device credentials are not sent. Keep secrets out of URLs, block bodies and logs.
Use endpoints whose responses are safe to store in run history.

```xml
<http method="POST" url="https://api.example.com/status" credential="api-reader" as="result" response="json" timeout_ms="5000" fail_on_error="true" headers='{"Accept":"application/json"}'>
  {"scope":"interfaces"}
</http>
<log>HTTP {{ result.structured.status }}</log>
```

Methods: `GET` (default), `HEAD`, `POST`, `PUT`, `PATCH`, `DELETE`. `timeout_ms`
is an unsigned millisecond count. Omitted, zero or above 30000 means 30 seconds.
The host may enforce a shorter deadline. Responses must be UTF-8 and at most 1 MiB.

## XML and SOAP

A nonempty body defaults to `application/json`, or `text/xml; charset=utf-8`
when it starts with `<` or uses SOAPAction. Override with `content_type`.
`soap_action` takes an unquoted action and adds the quotes on the wire.

For SOAP 1.2 use `content_type='application/soap+xml; charset=utf-8; action="urn:Status"'` and the `http://www.w3.org/2003/05/soap-envelope` namespace. Use `{{ value | escape }}` for text inserted into XML. The response parser strips namespace prefixes, collects repeated elements into arrays, and exposes attributes under `@name` and mixed text under `#text`. DTD processing is disabled. Limits: 32 levels and 32,768 nodes.

```xml
<http method="POST" url="https://api.example.com/soap" soap_action="urn:Status" content_type="text/xml; charset=utf-8" response="xml" as="result">
  <s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/">
    <s:Body><Status xmlns="urn:service"/></s:Body>
  </s:Envelope>
</http>
<log>HTTP {{ result.structured.status }}, success: {{ result.structured.ok }}</log>
```

## Results and errors

`result.raw` contains the response text. `response="auto"` (default) attempts
XML for XML media types or a leading `<` except HTML, otherwise JSON. Unparsed
bodies remain available as text. Use `response="json"` or `response="xml"` to
require valid data, or `response="text"` to disable parsing.

`result.structured` contains `status`, `headers`, `json`, `xml`, `fault` and `ok`.
Unused decoded fields are `null`. `ok` requires a 2xx status and no parsed SOAP
fault. By default, inspect `status` and `fault` in the script. Set
`fail_on_error="true"` to fail the block instead. Transport errors, denied
destinations, timeouts and invalid explicit formats always fail the block.

Use `timeout="6s"` for the host deadline and `timeout_ms="5000"` for the HTTP request. Leave room for worker startup. `on_error="continue"` exposes a failed block's message as `result.error`. The host hides worker error details. With `on_error="continue"`, later blocks still execute but the CLI reports a nonzero exit status for the failed block. Use `on_error="retry(2)"` only for operations that can safely be repeated. A timeout does not mean the server did not process a write.

```xml
<http url="https://api.example.com/health" response="json" as="result" timeout="6s" timeout_ms="5000" fail_on_error="true" on_error="continue"></http>
<log>{% if result.status == 'failed' %}Health check failed{% else %}HTTP {{ result.structured.status }}{% endif %}</log>
```

`headers` accepts a JSON object of string values for `Accept`, `Accept-Language`,
`Content-Type`, `If-Match`, `If-None-Match`, `User-Agent`, `SOAPAction` and
`X-Request-ID` only. Dedicated attributes override corresponding headers.
`result.structured.headers` exposes only `content-type`, `content-length`,
`date`, `etag`, `last-modified`, `retry-after` and `x-request-id` when present.
