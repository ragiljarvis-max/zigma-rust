//! main.rs — titik masuk zigma-rust (port main.go).
//! FASE 5: reuse instance via portinfo, bindAll multi-host + pemaksa ambil port,
//! launcher jendela (--app), idle auto-stop, dan mode CLI `-import`.

use std::collections::HashMap;
use std::net::{SocketAddr, TcpListener};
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
mod launch;
mod paths;
mod pdf;
mod portinfo;
mod portowner;
mod print;
mod report;
mod server;
mod store;
mod version;

fn main() {
    let flags = parse_flags();

    if flags.get_flag("version") {
        println!(
            "{} (build {})",
            version::app_version_string(),
            version::build_stamp()
        );
        return;
    }

    let port: u16 = match flags.value("port").parse() {
        Ok(p) => p,
        Err(_) => {
            eprintln!(
                "port {:?} tidak valid: wajib 5 digit ({PORT_MIN}-{PORT_MAX})",
                flags.value("port")
            );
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

    // Mode CLI: import satu file Excel lalu keluar.
    if !flags.value("import").is_empty() {
        if let Err(e) = run_import(
            &st,
            flags.value("import"),
            flags.value("period-start"),
            flags.value("period-end"),
        ) {
            eprintln!("import gagal: {e}");
            std::process::exit(1);
        }
        return;
    }

    let no_window = flags.get_flag("no-window");

    // Reuse instance: bila instance ZIGMA sama sudah jalan → buka jendela lalu keluar.
    if reuse_existing(port, no_window, &paths.port_path, &paths.data_dir) {
        return;
    }

    let hosts = split_hosts(&flags.value("host"));
    let listeners = match bind_all(&hosts, port, &paths.port_path) {
        Ok(l) => l,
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
        eprintln!(
            "peringatan: gagal menulis {}: {e}",
            paths.port_path.display()
        );
    }

    let state = AppState {
        st: Arc::new(st),
        token,
        port,
        paths: paths.clone(),
        idle: idletrack::IdleTracker::new(idle),
    };

    let local_url = format!("http://127.0.0.1:{}", listeners[0].local_addr().map(|a| a.port()).unwrap_or(port));
    println!(
        "🚀 {} (build {}) — {local_url}",
        version::app_version_string(),
        version::build_stamp()
    );
    println!("🌐 Bind: {}", hosts.join(", "));
    for h in &hosts {
        if h != "127.0.0.1" && h != "localhost" {
            println!("   → http://{h}:{port}");
        }
    }
    if !idle.is_zero() {
        println!("⏱  Auto-stop idle: {}", fmt_idle(idle));
    }
    println!("📁 Data: {}", paths.data_dir.display());

    if !no_window {
        if launch::open_window(&local_url, &paths.data_dir) {
            println!("🪟  Window dibuka (mode --app)");
        } else {
            println!("ℹ️  Browser tidak ditemukan — buka manual: {local_url}");
        }
    } else {
        println!("ℹ️  Mode server (-no-window). Buka manual: {local_url}");
    }

    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("gagal membangun runtime tokio");
    let server_result = runtime.block_on(async move {
        let (idle_tx, idle_rx) = tokio::sync::mpsc::channel::<String>(1);
        let (stop_tx, stop_rx) = tokio::sync::watch::channel(false);
        if !idle.is_zero() {
            let tracker = state.idle.clone();
            tokio::spawn(async move { tracker.watch(idle_tx, stop_rx).await });
        }
        let app = server::router(state);
        // Listener di-bind di luar runtime (bindAll), lalu didaftarkan ke reactor tokio.
        let mut tokio_listeners = Vec::with_capacity(listeners.len());
        for l in listeners {
            l.set_nonblocking(true)?;
            tokio_listeners.push(tokio::net::TcpListener::from_std(l)?);
        }
        serve_all(tokio_listeners, app, idle_rx, stop_tx).await
    });
    portinfo::remove_port_info(&paths.port_path);
    if let Err(e) = server_result {
        eprintln!("server error: {e}");
        std::process::exit(1);
    }
}

/// serve_all: sajikan SEMUA listener pada port sama; shutdown lewat satu sinyal bersama
/// (Ctrl+C / SIGTERM / idle auto-stop).
async fn serve_all(
    listeners: Vec<tokio::net::TcpListener>,
    app: axum::Router,
    mut idle_rx: tokio::sync::mpsc::Receiver<String>,
    stop_tx: tokio::sync::watch::Sender<bool>,
) -> Result<(), anyhow::Error> {
    let mut stop_rx = stop_tx.subscribe();
    let shutdown = async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => println!("\nserver dihentikan"),
            reason = idle_rx.recv() => {
                if let Some(r) = reason {
                    println!("\nauto-stop: {r}");
                }
            }
            _ = shutdown_signal() => println!("\nserver dihentikan"),
            _ = stop_rx.changed() => {},
        }
        let _ = stop_tx.send(true);
    };
    tokio::pin!(shutdown);
    let mut set = tokio::task::JoinSet::new();
    for l in listeners {
        let app = app.clone();
        set.spawn(async move { axum::serve(l, app).await });
    }
    let mut first_err: Option<anyhow::Error> = None;
    loop {
        tokio::select! {
            res = set.join_next(), if !set.is_empty() => {
                match res {
                    Some(Ok(Ok(()))) => {}
                    Some(Ok(Err(e))) => {
                        if first_err.is_none() {
                            first_err = Some(anyhow::anyhow!("server error: {e}"));
                        }
                    }
                    Some(Err(e)) => {
                        if first_err.is_none() {
                            first_err = Some(anyhow::anyhow!("task error: {e}"));
                        }
                    }
                    None => break,
                }
            }
            _ = &mut shutdown => {
                set.abort_all();
                while set.join_next().await.is_some() {}
                return Ok(());
            }
        }
    }
    match first_err {
        Some(e) => Err(e),
        None => Ok(()),
    }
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

/// reuseExisting: probe /healthz; bila token cocok dengan portinfo → instance sudah jalan.
fn reuse_existing(port: u16, no_window: bool, port_path: &PathBuf, data_dir: &PathBuf) -> bool {
    if let Some(h) = portinfo::probe_health(port, version::APP_NAME) {
        if let Some(info) = portinfo::read_port_info(port_path) {
            if info.port == port && h.token == info.token {
                let url = format!("http://127.0.0.1:{port}");
                println!("ℹ️  Instance ZIGMA sudah jalan — memakai {url}");
                if !no_window {
                    launch::open_window(&url, data_dir);
                }
                return true;
            }
        }
    }
    false
}

/// bindAll: bind semua host pada port yang SAMA. Port tidak pernah diganti: bila
/// terpakai, hentikan pemegang port (SIGTERM→3s→SIGKILL / taskkill /T /F) lalu
/// bind ulang. Proses sistem tidak pernah dimatikan.
fn bind_all(hosts: &[String], port: u16, port_path: &PathBuf) -> anyhow::Result<Vec<TcpListener>> {
    let try_bind = || -> Option<Vec<TcpListener>> {
        let mut out = Vec::new();
        for h in hosts {
            let addr: SocketAddr = match format!("{h}:{port}").parse() {
                Ok(a) => a,
                Err(_) => {
                    for o in out {
                        drop(o);
                    }
                    return None;
                }
            };
            match TcpListener::bind(addr) {
                Ok(l) => out.push(l),
                Err(_) => {
                    for o in out {
                        drop(o);
                    }
                    return None;
                }
            }
        }
        Some(out)
    };

    if let Some(lns) = try_bind() {
        return Ok(lns);
    }

    // Pemegang port: instance ZIGMA (zombie) atau proses lain — sama-sama dihentikan
    // paksa, kecuali proses sistem (session 0 / SYSTEM / PID ≤ 4).
    let mut owner = "proses lain".to_string();
    let mut pid = portowner::port_owner_pid(port);
    if let Some(info) = portinfo::read_port_info(port_path) {
        if info.port == port
            && portowner::process_alive(info.pid)
            && portowner::is_own_process(info.pid, &info.exe)
        {
            pid = info.pid;
            owner = "instance ZIGMA lama".into();
        }
    }
    if pid > 0 {
        let name = portowner::port_owner_name(pid);
        if !name.is_empty() {
            owner = format!("{} (PID {pid})", portowner::short_name(&name));
        } else if owner == "proses lain" {
            owner = format!("PID {pid}");
        }
        if portowner::is_system_process(pid) {
            anyhow::bail!(
                "port {port} dipakai proses sistem {owner} — tutup proses itu lalu jalankan ulang"
            );
        }
        println!("ℹ️  Port {port} dipakai {owner} — menghentikan paksa…");
        if portowner::terminate(pid) {
            for _ in 0..3 {
                if let Some(lns) = try_bind() {
                    return Ok(lns);
                }
                std::thread::sleep(Duration::from_millis(250));
            }
        }
    }
    anyhow::bail!("port {port} dipakai {owner} — tutup proses itu lalu jalankan ulang");
}

/// run_import: mode CLI `-import` (port runImport di handlers.go).
fn run_import(st: &Store, path: &str, ps: &str, pe: &str) -> anyhow::Result<()> {
    let days = crate::calc::period_days(ps, pe).map_err(|e| anyhow::anyhow!("PERIOD_INVALID: {e}"))?;
    let wb = importer::import(std::path::Path::new(path))?;
    let mut params = st.default_profile_params()?;
    params.days = days;
    crate::calc::normalize_cell_totals(&mut params);
    crate::calc::validate_cell_size_rows(&params)?;
    let inputs = importer::to_inputs(&wb.rows);
    let computed = crate::calc::compute(&inputs, &params);
    let name = std::path::Path::new(path)
        .file_stem()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string());
    let id = st.create_archive(
        &wb.file,
        &wb.sheet,
        &wb.layout,
        &name,
        ps,
        pe,
        &params,
        &computed,
        "",
    )?;
    let s = crate::calc::compute_summary(&computed, &params.flatten_cell_profiles());
    println!(
        "import ok: id={} baris={} dus={} pallet={} total_baris_import={}",
        id,
        s.rows,
        s.dus_total,
        s.filled,
        computed.len()
    );
    Ok(())
}

fn fmt_idle(d: Duration) -> String {
    let s = d.as_secs();
    if s % 3600 == 0 && s > 0 {
        format!("{}h0m0s", s / 3600)
    } else {
        format!("{s}s")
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
    Flags {
        values,
        bare: Vec::new(),
    }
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
    let v: f64 = num
        .parse()
        .map_err(|_| anyhow::anyhow!("angka tidak valid: {num:?}"))?;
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_and_port_contract() {
        assert_eq!(version::app_version_string(), "ZIGMA-rust v2.0.0");
        assert_eq!(DEFAULT_PORT, 40111);
        assert_eq!(PORT_MIN, 10000);
        assert_eq!(PORT_MAX, 65535);
        assert!(40000u16 >= PORT_MIN && 40000u16 <= PORT_MAX);
    }

    #[test]
    fn split_hosts_default() {
        assert_eq!(
            split_hosts("127.0.0.1,100.1.2.3"),
            vec!["127.0.0.1", "100.1.2.3"]
        );
        assert_eq!(split_hosts("  , "), vec!["127.0.0.1"]);
    }

    #[test]
    fn split_hosts_dedupe_and_trim() {
        // splitHosts Go: trim + buang kosong, TANPA dedupe.
        assert_eq!(
            split_hosts(" 127.0.0.1 , ,0.0.0.0 "),
            vec!["127.0.0.1", "0.0.0.0"]
        );
        assert_eq!(
            split_hosts("127.0.0.1,127.0.0.1"),
            vec!["127.0.0.1", "127.0.0.1"]
        );
    }

    #[test]
    fn go_duration() {
        assert_eq!(
            parse_go_duration("3h").unwrap(),
            Duration::from_secs(3 * 3600)
        );
        assert_eq!(
            parse_go_duration("1h30m").unwrap(),
            Duration::from_secs(5400)
        );
        assert_eq!(
            parse_go_duration("500ms").unwrap(),
            Duration::from_millis(500)
        );
        assert_eq!(parse_go_duration("0").unwrap(), Duration::ZERO);
        assert_eq!(parse_go_duration("90s").unwrap(), Duration::from_secs(90));
        assert_eq!(
            parse_go_duration("1m30s").unwrap(),
            Duration::from_secs(90)
        );
        assert_eq!(parse_go_duration("2us").unwrap(), Duration::from_nanos(2000));
        assert!(parse_go_duration("abc").is_err());
        assert!(parse_go_duration("3x").is_err());
    }

    #[test]
    fn port_validation_bounds() {
        let below = 9999u32;
        assert!(below < PORT_MIN as u32);
        let max = 65535u32;
        assert!(max <= PORT_MAX as u32);
        assert!(65536u32 > PORT_MAX as u32);
    }

    #[test]
    fn flag_parser_inline_and_bool() {
        // simulasi argumen tanpa memengaruhi env asli.
        let args = ["-port=40261", "-no-window", "--idle", "1h", "-host", "0.0.0.0"];
        let mut f = default_flags();
        let mut i = 0;
        while i < args.len() {
            let a = args[i];
            if let Some(rest) = a.strip_prefix('-') {
                let rest = rest.strip_prefix('-').unwrap_or(rest);
                match rest.split_once('=') {
                    Some((n, v)) => {
                        f.values.insert(n.into(), v.into());
                        i += 1;
                    }
                    None if is_bool_flag(rest) => {
                        f.values.insert(rest.into(), "true".into());
                        i += 1;
                    }
                    None => {
                        let v = args.get(i + 1).copied().unwrap_or_default();
                        f.values.insert(rest.into(), v.into());
                        i += 2;
                    }
                }
            } else {
                i += 1;
            }
        }
        assert_eq!(f.value("port"), "40261");
        assert!(f.get_flag("no-window"));
        assert_eq!(f.value("idle"), "1h");
        assert_eq!(f.value("host"), "0.0.0.0");
    }

    #[test]
    fn app_args_used_by_launcher() {
        // pastikan launcher memakai kontrak argumen --app.
        let args = launch::app_args("http://127.0.0.1:40111", std::path::Path::new("/tmp/prof"));
        assert!(args.iter().any(|a| a == "--app=http://127.0.0.1:40111"));
    }
}
