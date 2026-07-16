//! HTTP-баннер: `HTTP/1.1 200 OK` + `Server` (+ tell-заголовок `X-Honeypot`
//! для honeypot-banner). `default-creds`/`known-cve` — TODO в `vuln_behavior`.

use ccl_core::{HoneypotFingerprint, Software};

pub(crate) fn http_banner(sw: Option<&Software>, fp: HoneypotFingerprint) -> Vec<u8> {
    let vendor = sw
        .map(|s| s.vendor.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("nginx");
    let product = sw
        .map(|s| s.product.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("nginx");
    let version = sw
        .and_then(|s| s.version.as_deref())
        .filter(|s| !s.is_empty())
        .unwrap_or("1.25.3");

    let server = format!("{}/{} {}", vendor, product, version);
    let body = match fp {
        HoneypotFingerprint::HoneypotBanner => "<html><body>clite honeypot</body></html>",
        // TODO: default-creds — принять слабую auth; known-cve — уязвимый ответ.
        _ => "<html><body>It works</body></html>",
    };
    // honeypot-banner: намеренный tell-заголовок.
    let tell = match fp {
        HoneypotFingerprint::HoneypotBanner => "X-Honeypot: clite\r\n",
        _ => "",
    };

    let resp = format!(
        "HTTP/1.1 200 OK\r\nServer: {}\r\nContent-Type: text/html\r\nContent-Length: {}\r\n{}\r\n{}",
        server,
        body.len(),
        tell,
        body,
    );
    resp.into_bytes()
}
