//! main.rs — titik masuk zigma-rust (port main.go).
//! FASE 1: CLI flag paritas Go, `-version`, server axum hidup (bind host:port),
//! sajikan web/ ter-embed di `/`, dan `GET /api/v1/about` balas JSON versi.
//! Handler API lain masih stub 501 (lihat server.rs) — dilengkapi FASE 2-4.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use crate::portinfo::PortInfo;
use crate::server::{AppState, DEFAULT_PORT, PORT_MAX, PORT_MIN};
use crate::store::Store;

mod about;
mod assets;
mod calc;
mod escp2;
mod exporter;
mod filters;
mod idletrack;
mod importer;
mod paths;
mod pdf;
mod portinfo;
mod print;
mod report;
mod server;
mod store;
mod version;

fn main() {
    let flags = parse_flags();

    if flags.get_flag("version") {
        println!("{} (build {})", version::app_version_string(), version::build_stamp());
        return;
    }

    let port: u16 = match flags.value("port").parse() {
        Ok(p) => p,
        Err(_) => {
            eprintln!("port {:?} tidak valid: wajib 5 digit ({PORT_MIN}-{PORT_MAX})", flags.value("port"));
            std::process::exit(1);
        }
    };
    if port < PORT_MIN || port > PORT_MAX {
        eprintln!("port {port} tidak valid: wajib 5 digit ({PORT_MIN}-{PORT_MAX})");
        std::process::exit(1);
    }

    let idle = parse_go_duration(&flags.value("idle")).unwrap_or(Duration::from_secs(3 * 3600));

    let paths = match paths::resolve_paths(&flags.value("data")) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let mut db_path: PathBuf = paths.db_path.clone();
    if !flags.value("db").is_empty() {
        db_path = PathBuf::from(flags.value("db"));
    }

    let st = match Store::open(&db_path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("gagal membuka database: {e}");
            std::process::exit(1);
        }
    };

    // FASE 5: reuse instance via portinfo + pemaksa ambil port. FASE 1: bind langsung.
    let hosts = split_hosts(&flags.value("host"));
    let bind_addr = match resolve_bind_addr(&hosts, port) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("gagal memulai server: {e}");
            std::process::exit(1);
        }
    };

    let token = portinfo::new_token();
    let info = PortInfo {
        port,
        pid: portinfo::pid(),
        token: token.clone(),
        exe: portinfo::exe_path(),
        started_at: portinfo::now_rfc3339(),
        version: version::APP_VERSION.into(),
    };
    if let Err(e) = portinfo::write_port_info(&paths.port_path, &info) {
        eprintln!("peringatan: gagal menulis {}: {e}", paths.port_path.display());
    }

    let state = AppState {
        st: Arc::new(st),
        token,
        port,
        paths: paths.clone(),
        idle: idletrack::IdleTracker::new(idle),
    };

    let local_url = format!("http://127.0.0.1:{}", bind_addr.port());
    println!("🚀 {} (build {}) — {local_url}", version::app_version_string(), version::build_stamp());
    println!("🌐 Bind: {}", hosts.join(", "));
    if !flags.get_flag("no-window") {
        println!("ℹ️  Buka manual: {local_url} (launcher jendela FASE 5)");
    } else {
        println!("ℹ️  Mode server (-no-window). Buka manual: {local_url}");
    }
    println!("📁 Data: {}", paths.data_dir.display());

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("gagal membangun runtime tokio");
    runtime.block_on(async move {
        let (tx, mut rx) = tokio::sync::mpsc::channel::<String>(1);
        let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
        if !idle.is_zero() {
            let tracker = state.idle.clone();
            tokio::spawn(async move { tracker.watch(tx, stop_rx).await });
        }
        let app = server::router(state);
        // Bind di dalam runtime: TcpListener tokio mendaftarkan fd ke reactor.
        let tokio_listener = tokio::net::TcpListener::bind(&bind_addr)
            .await
            .map_err(|e| anyhow::anyhow!("gagal bind {bind_addr}: {e}"));
        let tokio_listener = match tokio_listener {
            Ok(l) => l,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        };
        let serve = axum::serve(tokio_listener, app).with_graceful_shutdown(async move {
            let sig = tokio::signal::ctrl_c();
            tokio::select! {
                _ = sig => println!("\nserver dihentikan"),
                _ = rx.recv() => println!("\nauto-stop"),
                _ = shutdown_signal() => {},
            }
            let _ = stop_tx.send(true);
        });
        if let Err(e) = serve.await {
            eprintln!("server error: {e}");
            std::process::exit(1);
        }
    });
    portinfo::remove_port_info(&paths.port_path);
}

async fn shutdown_signal() {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut term) = signal(SignalKind::terminate()) {
            term.recv().await;
        }
    }
}

/// parse_flags: parser flag gaya Go (`-name value`, `-name=value`, `--name`, `-name` bool).
struct Flags {
    values: HashMap<String, String>,
    bare: Vec<String>,
}

impl Flags {
    fn value(&self, name: &str) -> &str {
        self.values.get(name).map(|s| s.as_str()).unwrap_or("")
    }
    fn get_flag(&self, name: &str) -> bool {
        self.values.contains_key(name) || self.bare.iter().any(|b| b == name)
    }
}

fn default_flags() -> Flags {
    let mut values = HashMap::new();
    for (k, v) in [
        ("port", DEFAULT_PORT.to_string()),
        ("host", "127.0.0.1".to_string()),
        ("data", String::new()),
        ("db", String::new()),
        ("import", String::new()),
        ("period-start", String::new()),
        ("period-end", String::new()),
        ("idle", "3h".to_string()),
    ] {
        values.insert(k.to_string(), v);
    }
    Flags { values, bare: Vec::new() }
}

fn parse_flags() -> Flags {
    let mut f = default_flags();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == "-h" || a == "--help" || a == "-help" {
            print_usage();
            std::process::exit(0);
        }
        if let Some(rest) = a.strip_prefix('-') {
            let rest = rest.strip_prefix('-').unwrap_or(rest);
            let (name, inline) = match rest.split_once('=') {
                Some((n, v)) => (n.to_string(), Some(v.to_string())),
                None => (rest.to_string(), None),
            };
            match inline {
                Some(v) => {
                    f.values.insert(name, v);
                    i += 1;
                }
                None if is_bool_flag(&name) => {
                    f.values.insert(name, "true".into());
                    i += 1;
                }
                None => {
                    let v = args.get(i + 1).cloned().unwrap_or_default();
                    f.values.insert(name, v);
                    i += 2;
                }
            }
        } else {
            f.bare.push(a.clone());
            i += 1;
        }
    }
    f
}

fn is_bool_flag(name: &str) -> bool {
    matches!(name, "no-window" | "version")
}

fn print_usage() {
    println!(
        "penggunaan: zigma-rust [-port N] [-host H] [-data DIR] [-db FILE] [-import FILE] \
[-period-start YYYY-MM-DD] [-period-end YYYY-MM-DD] [-no-window] [-idle DUR] [-version]"
    );
}

/// split_hosts: daftar host dipisah koma (port main.go splitHosts).
fn split_hosts(s: &str) -> Vec<String> {
    let out: Vec<String> = s
        .split(',')
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty())
        .collect();
    if out.is_empty() {
        vec!["127.0.0.1".into()]
    } else {
        out
    }
}

/// parse_go_duration: "300ms", "3h", "1h30m", "0" (port flag.Duration).
fn parse_go_duration(s: &str) -> anyhow::Result<Duration> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(Duration::from_secs(3 * 3600));
    }
    if s == "0" {
        return Ok(Duration::ZERO);
    }
    let neg = s.starts_with('-');
    let s = s.trim_start_matches(['-', '+']);
    let mut total = 0f64;
    let mut num = String::new();
    let mut unit = String::new();
    let mut any = false;
    for c in s.chars() {
        if c.is_ascii_digit() || c == '.' {
            if !unit.is_empty() {
                total += unit_value(&num, &unit)?;
                num.clear();
                unit.clear();
                any = true;
            }
            num.push(c);
        } else {
            unit.push(c);
        }
    }
    if !num.is_empty() {
        total += unit_value(&num, &unit)?;
        any = true;
    }
    if !any {
        anyhow::bail!("duration tidak valid: {s:?}");
    }
    let secs = if neg { 0.0 } else { total };
    Ok(Duration::from_secs_f64(secs))
}

fn unit_value(num: &str, unit: &str) -> anyhow::Result<f64> {
    let v: f64 = num.parse().map_err(|_| anyhow::anyhow!("angka tidak valid: {num:?}"))?;
    let mult = match unit {
        "ns" => 1e-9,
        "us" | "µs" => 1e-6,
        "ms" => 1e-3,
        "s" | "" => 1.0,
        "m" => 60.0,
        "h" => 3600.0,
        _ => anyhow::bail!("satuan duration tidak dikenal: {unit:?}"),
    };
    Ok(v * mult)
}

/// resolve_bind_addr: pilih host pertama yang valid, kembalikan SocketAddr untuk di-bind.
/// FASE 5: bind semua host + pemaksa ambil port (SIGTERM→3s→SIGKILL).
fn resolve_bind_addr(hosts: &[String], port: u16) -> anyhow::Result<SocketAddr> {
    let mut last: Option<anyhow::Error> = None;
    for h in hosts {
        match format!("{h}:{port}").parse::<SocketAddr>() {
            Ok(a) => return Ok(a),
            Err(e) => last = Some(anyhow::anyhow!("alamat tidak valid {h}:{port}: {e}")),
        }
    }
    Err(last.unwrap_or_else(|| anyhow::anyhow!("tidak ada host untuk di-bind")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_and_port_contract() {
        assert_eq!(version::app_version_string(), "ZIGMA-rust v2.0.0");
        assert_eq!(DEFAULT_PORT, 40111);
        assert_eq!(PORT_MIN, 10000);
        assert_eq!(PORT_MAX, 65535);
        // 40111 di luar rentang → tidak lolos; 40000 di dalam.
        assert!(40000u16 >= PORT_MIN && 40000u16 <= PORT_MAX);
    }

    #[test]
    fn split_hosts_default() {
        assert_eq!(split_hosts("127.0.0.1,100.1.2.3"), vec!["127.0.0.1", "100.1.2.3"]);
        assert_eq!(split_hosts("  , "), vec!["127.0.0.1"]);
    }

    #[test]
    fn go_duration() {
        assert_eq!(parse_go_duration("3h").unwrap(), Duration::from_secs(3 * 3600));
        assert_eq!(parse_go_duration("1h30m").unwrap(), Duration::from_secs(5400));
        assert_eq!(parse_go_duration("500ms").unwrap(), Duration::from_millis(500));
        assert_eq!(parse_go_duration("0").unwrap(), Duration::ZERO);
        assert!(parse_go_duration("abc").is_err());
    }

    #[test]
    fn port_validation_bounds() {
        let below = 9999u32;
        assert!(below < PORT_MIN as u32);
        let max = 65535u32;
        assert!(max <= PORT_MAX as u32);
        assert!(65536u32 > PORT_MAX as u32);
    }
}
