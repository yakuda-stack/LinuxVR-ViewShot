use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;
use viewshot_core::tr::services::DEFAULT_LIBRE_URL;

pub const LIBRE_PORT_URLS: [&str; 2] = ["http://127.0.0.1:5000", "http://localhost:5000"];

fn split_url(url: &str) -> Option<(String, String)> {
    let rest = url.trim().strip_prefix("http://")?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let host = if host.contains(':') { host.to_string() } else { format!("{host}:80") };
    Some((host, path.to_string()))
}

pub fn get(url: &str, timeout: Duration) -> Option<(u16, String)> {
    let (host, path) = split_url(url)?;
    let addr = host.to_socket_addrs().ok()?.next()?;
    let mut stream = TcpStream::connect_timeout(&addr, timeout).ok()?;
    stream.set_read_timeout(Some(timeout)).ok()?;
    stream.set_write_timeout(Some(timeout)).ok()?;
    let request = format!("GET {path} HTTP/1.0\r\nHost: {host}\r\nUser-Agent: LinuxVR-ViewShot\r\nConnection: close\r\n\r\n");
    stream.write_all(request.as_bytes()).ok()?;
    let mut raw = Vec::new();
    stream.take(1 << 20).read_to_end(&mut raw).ok();
    let text = String::from_utf8_lossy(&raw).to_string();
    let status = text.split_whitespace().nth(1)?.parse().ok()?;
    let body = text.split_once("\r\n\r\n").map(|(_, b)| b.to_string()).unwrap_or_default();
    Some((status, body))
}

pub fn libre_answers(url: &str) -> bool {
    let url = format!("{}/languages", url.trim_end_matches('/'));
    get(&url, Duration::from_secs(2)).is_some_and(|(status, body)| status == 200 && body.trim_start().starts_with('['))
}

pub fn find_libre(configured: &str) -> Option<String> {
    let first = if configured.trim().is_empty() { DEFAULT_LIBRE_URL } else { configured.trim() };
    std::iter::once(first).chain(LIBRE_PORT_URLS).find(|u| libre_answers(u)).map(String::from)
}

pub fn ollama_running(url: &str) -> bool {
    get(&format!("{}/api/version", url.trim_end_matches('/')), Duration::from_millis(500)).is_some_and(|(s, _)| s == 200)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;

    #[test]
    fn urls_and_fake_server() {
        assert_eq!(split_url("http://127.0.0.1:5000"), Some(("127.0.0.1:5000".into(), "/".into())));
        assert_eq!(split_url("http://host/a/b"), Some(("host:80".into(), "/a/b".into())));
        assert!(split_url("https://x").is_none());
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = s.read(&mut buf);
                let _ = s.write_all(b"HTTP/1.0 200 OK\r\nContent-Type: application/json\r\n\r\n[{\"code\":\"de\"}]");
            }
        });
        assert!(libre_answers(&url));
        assert!(!ollama_running("http://127.0.0.1:1"));
    }
}
