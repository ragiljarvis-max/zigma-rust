//! portinfo.rs — file zigma.port (port, PID, token) + health probe (port portinfo.go).

use std::path::{Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PortInfo {
    pub port: u16,
    pub pid: u32,
    pub token: String,
    pub exe: String,
    pub started_at: String,
    pub version: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct HealthInfo {
    pub app: String,
    pub version: String,
    pub pid: u32,
    pub token: String,
}

pub fn new_token() -> String {
    use rand::RngCore;
    let mut b = [0u8; 16];
    rand::rng().fill_bytes(&mut b);
    crate::about::hex_encode(&b)
}

pub fn write_port_info(port_path: &Path, info: &PortInfo) -> std::io::Result<()> {
    let b = serde_json::to_string_pretty(info)?;
    let tmp: PathBuf = port_path.with_extension("port.tmp");
    std::fs::write(&tmp, b)?;
    std::fs::rename(&tmp, port_path)
}

pub fn read_port_info(port_path: &Path) -> Option<PortInfo> {
    let b = std::fs::read(port_path).ok()?;
    serde_json::from_slice(&b).ok()
}

pub fn remove_port_info(port_path: &Path) {
    let _ = std::fs::remove_file(port_path);
}

pub fn pid() -> u32 {
    std::process::id()
}

pub fn exe_path() -> String {
    match std::env::current_exe() {
        Ok(exe) => std::fs::canonicalize(&exe)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|_| exe.to_string_lossy().into_owned()),
        Err(_) => String::new(),
    }
}

/// probe_health: GET /healthz pada 127.0.0.1:port; hanya cocok bila app == APP_NAME.
pub fn probe_health(port: u16, app_name: &str) -> Option<HealthInfo> {
    let url = format!("http://127.0.0.1:{port}/healthz");
    let body = http_get(&url, 800)?;
    let h: HealthInfo = serde_json::from_str(&body).ok()?;
    if h.app != app_name {
        return None;
    }
    Some(h)
}

/// http_get minimal via TcpStream (tanpa dependency HTTP client).
fn http_get(url: &str, timeout_ms: u64) -> Option<String> {
    use std::io::{Read, Write};
    use std::net::TcpStream;
    use std::time::Duration;
    let addr = url.strip_prefix("http://")?;
    let (host, path) = addr.split_once('/').unwrap_or((addr, ""));
    let mut stream = TcpStream::connect(host).ok()?;
    stream.set_read_timeout(Some(Duration::from_millis(timeout_ms))).ok()?;
    stream.set_write_timeout(Some(Duration::from_millis(timeout_ms))).ok()?;
    let req = format!("GET /{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).ok()?;
    let mut buf = Vec::new();
    stream.read_to_end(&mut buf).ok()?;
    let text = String::from_utf8_lossy(&buf);
    let body = text.split("\r\n\r\n").nth(1)?;
    // dukung chunked sederhana
    if text.to_lowercase().contains("transfer-encoding: chunked") {
        Some(dechunk(body))
    } else {
        Some(body.to_string())
    }
}

fn dechunk(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    loop {
        let Some(nl) = rest.find("\r\n") else { break };
        let size_str = rest[..nl].split(';').next().unwrap_or("0").trim();
        let Ok(n) = usize::from_str_radix(size_str, 16) else { break };
        if n == 0 { break }
        let start = nl + 2;
        if rest.len() < start + n { break }
        out.push_str(&rest[start..start + n]);
        rest = &rest[start + n + 2..];
    }
    out
}

pub fn now_rfc3339() -> String {
    Utc::now().to_rfc3339()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn port_info_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("zigma.port");
        let info = PortInfo {
            port: 40111,
            pid: 1234,
            token: new_token(),
            exe: "/tmp/zigma".into(),
            started_at: now_rfc3339(),
            version: crate::version::APP_VERSION.into(),
        };
        assert!(info.token.len() == 32);
        write_port_info(&p, &info).unwrap();
        let back = read_port_info(&p).unwrap();
        assert_eq!(back.port, 40111);
        assert_eq!(back.token, info.token);
        remove_port_info(&p);
        assert!(read_port_info(&p).is_none());
    }

    #[test]
    fn token_hex_32() {
        let t = new_token();
        assert_eq!(t.len(), 32);
        assert!(t.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
