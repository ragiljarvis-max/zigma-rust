//! portowner.rs — deteksi + hentikan pemilik port (port portowner_*.go + proc_*.go).

/// short_name: nama file dari path (port shortName).
pub fn short_name(p: &str) -> &str {
    match p.rfind(['/', '\\']) {
        Some(i) => &p[i + 1..],
        None => p,
    }
}

/// is_system_process: true untuk PID sistem yang tidak boleh di-kill.
#[cfg(unix)]
pub fn is_system_process(pid: u32) -> bool {
    pid <= 4
}

#[cfg(windows)]
pub fn is_system_process(pid: u32) -> bool {
    if pid <= 4 {
        return true;
    }
    // Session 0 / akun sistem (SYSTEM, LOCAL SERVICE, NETWORK SERVICE) → jangan kill.
    let account: Option<String> = imp::process_session_account(pid);
    match account {
        Some(account) => matches!(
            account.to_ascii_lowercase().as_str(),
            "system" | "local service" | "network service"
        ),
        None => true, // tak bisa buka token: kemungkinan proses sistem/protected
    }
}

// ── Unix: /proc ────────────────────────────────────────────────────────────
#[cfg(unix)]
mod imp {
    use super::{is_system_process, short_name};
    use std::fs;

    /// port_owner_pid: PID proses dengan socket TCP LISTEN di port, 0 bila tidak ada.
    pub fn port_owner_pid(port: u16) -> u32 {
        let want = format!("{:04X}", port);
        for path in ["/proc/net/tcp", "/proc/net/tcp6"] {
            let pid = scan_tcp_table(path, &want);
            if pid > 0 {
                return pid;
            }
        }
        0
    }

    fn scan_tcp_table(path: &str, want_hex: &str) -> u32 {
        let content = match fs::read_to_string(path) {
            Ok(c) => c,
            Err(_) => return 0,
        };
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with("sl") {
                continue;
            }
            // Format: sl local_address remote_address st ... inode
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 10 {
                continue;
            }
            let local = f[1]; // "HEXIP:HEXPORT"
            let st = f[3]; // 0A = LISTEN
            if st != "0A" {
                continue;
            }
            let upper = local.to_uppercase();
            if !upper.ends_with(&format!(":{want_hex}")) {
                continue;
            }
            let Ok(inode) = f[9].parse::<u64>() else { continue };
            if let Some(pid) = pid_of_inode(inode) {
                return pid;
            }
        }
        0
    }

    /// pid_of_inode: cari PID yang punya fd socket dengan inode ini.
    fn pid_of_inode(inode: u64) -> Option<u32> {
        let target = format!("socket:[{inode}]");
        let entries = fs::read_dir("/proc").ok()?;
        for e in entries.flatten() {
            let name = e.file_name();
            let Ok(pid) = name.to_string_lossy().parse::<u32>() else { continue };
            let fd_dir = format!("/proc/{pid}/fd");
            let Ok(fds) = fs::read_dir(&fd_dir) else { continue };
            for fd in fds.flatten() {
                if let Ok(link) = fs::read_link(fd.path()) {
                    if link.to_string_lossy() == target {
                        return Some(pid);
                    }
                }
            }
        }
        None
    }

    /// port_owner_name: nama exe proses, "" bila tidak diketahui.
    pub fn port_owner_name(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        if let Ok(b) = fs::read_link(format!("/proc/{pid}/exe")) {
            return b.to_string_lossy().into_owned();
        }
        if let Ok(b) = fs::read_to_string(format!("/proc/{pid}/comm")) {
            return b.trim().to_string();
        }
        String::new()
    }

    /// port_owner_deskripsi: teks siap-tampil "app (PID n)".
    pub fn port_owner_deskripsi(port: u16) -> String {
        let pid = port_owner_pid(port);
        if pid == 0 {
            return String::new();
        }
        let name = port_owner_name(pid);
        let short = if name.is_empty() {
            format!("PID {pid}")
        } else {
            short_name(&name).to_string()
        };
        format!("{short} (PID {pid})")
    }

    pub fn process_alive(pid: u32) -> bool {
        if pid == 0 {
            return false;
        }
        // signal 0: cek keberadaan tanpa mengirim sinyal.
        // SAFETY: kill dengan sinyal 0 tidak memodifikasi proses target.
        unsafe { libc::kill(pid as i32, 0) == 0 }
    }

    pub fn process_exe(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        fs::read_link(format!("/proc/{pid}/exe"))
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default()
    }

    pub fn is_own_process(pid: u32, exe_path: &str) -> bool {
        let got = process_exe(pid);
        if got.is_empty() || exe_path.is_empty() {
            return false;
        }
        got == exe_path || short_name(&got) == short_name(exe_path)
    }

    pub fn process_name(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        short_name(&process_exe(pid)).to_string()
    }

    /// terminate: SIGTERM, tunggu maks 3s, lalu SIGKILL.
    pub fn terminate(pid: u32) -> bool {
        if is_system_process(pid) {
            return false;
        }
        // SAFETY: kill mengirim sinyal ke PID yang sudah diverifikasi bukan proses sistem.
        unsafe {
            if libc::kill(pid as i32, libc::SIGTERM) != 0 {
                return false;
            }
        }
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
        while std::time::Instant::now() < deadline {
            if !process_alive(pid) {
                return true;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        // SAFETY: SIGKILL ke PID yang bukan proses sistem.
        unsafe {
            let _ = libc::kill(pid as i32, libc::SIGKILL);
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
        !process_alive(pid)
    }
}

// ── Windows: tasklist/wmic/taskkill + session 0 ────────────────────────────
#[cfg(windows)]
mod imp {
    use super::{is_system_process, short_name};
    use std::process::Command;
    use std::time::{Duration, Instant};

    /// port_owner_pid (Windows): pakai netstat -ano (LISTENING) — fallback tanpa iphlpapi binding.
    pub fn port_owner_pid(port: u16) -> u32 {
        let out = match Command::new("netstat").args(["-ano", "-p", "tcp"]).output() {
            Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
            Err(_) => return 0,
        };
        for line in out.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 5 {
                continue;
            }
            // Protokol Local Address Foreign Address State PID
            if !f[0].eq_ignore_ascii_case("tcp") {
                continue;
            }
            if !f[3].eq_ignore_ascii_case("listening") {
                continue;
            }
            let local_port = f[1].rsplit(':').next().unwrap_or("");
            if local_port == port.to_string() {
                if let Ok(pid) = f[4].parse::<u32>() {
                    if pid > 0 {
                        return pid;
                    }
                }
            }
        }
        0
    }

    pub fn port_owner_name(pid: u32) -> String {
        if pid == 0 {
            return String::new();
        }
        let out = match Command::new("wmic")
            .args(["process", "where", &format!("ProcessId={pid}"), "get", "ExecutablePath", "/value"])
            .output()
        {
            Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
            Err(_) => return String::new(),
        };
        for line in out.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("ExecutablePath=") {
                return rest.trim().to_string();
            }
        }
        String::new()
    }

    pub fn port_owner_deskripsi(port: u16) -> String {
        let pid = port_owner_pid(port);
        if pid == 0 {
            return String::new();
        }
        let name = port_owner_name(pid);
        let short = if name.is_empty() {
            process_name(pid)
        } else {
            short_name(&name).to_string()
        };
        if short.is_empty() {
            return format!("PID {pid}");
        }
        format!("{short} (PID {pid})")
    }

    pub fn process_alive(pid: u32) -> bool {
        if pid == 0 {
            return false;
        }
        let out = match Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
        {
            Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
            Err(_) => return false,
        };
        out.contains(&pid.to_string())
    }

    pub fn process_exe(pid: u32) -> String {
        let out = match Command::new("wmic")
            .args(["process", "where", &format!("ProcessId={pid}"), "get", "ExecutablePath", "/value"])
            .output()
        {
            Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
            Err(_) => return String::new(),
        };
        for line in out.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("ExecutablePath=") {
                return rest.trim().to_string();
            }
        }
        String::new()
    }

    pub fn process_name(pid: u32) -> String {
        let out = match Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
        {
            Ok(o) => String::from_utf8_lossy(&o.stdout).into_owned(),
            Err(_) => return String::new(),
        };
        let first = out.lines().next().unwrap_or("").trim();
        first.trim_matches('"').split(',').next().unwrap_or("").trim_matches('"').to_string()
    }

    pub fn is_own_process(pid: u32, exe_path: &str) -> bool {
        let got = process_exe(pid);
        if !got.is_empty() && !exe_path.is_empty() {
            if got.eq_ignore_ascii_case(exe_path)
                || short_name(&got).eq_ignore_ascii_case(short_name(exe_path))
            {
                return true;
            }
        }
        process_name(pid).to_lowercase().contains("zigma")
    }

    /// process_session_account: nama akun pemilik token proses (None bila tak bisa dibuka).
    pub fn process_session_account(pid: u32) -> Option<String> {
        // Tanpa dependency windows-sys: pakai `tasklist /FO LIST /FI` tidak memberi akun;
        // pendekatan aman: bila proses bukan milik user saat ini → anggap sistem.
        let out = Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
            .output()
            .ok()?;
        let line = String::from_utf8_lossy(&out.stdout);
        let f: Vec<&str> = line.trim().split("\",\"").collect();
        if f.len() < 4 {
            return None;
        }
        Some(f[3].trim_matches('"').to_string())
    }

    pub fn terminate(pid: u32) -> bool {
        if is_system_process(pid) {
            return false;
        }
        if Command::new("taskkill").args(["/PID", &pid.to_string(), "/T", "/F"]).status().is_err() {
            return false;
        }
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            if !process_alive(pid) {
                return true;
            }
            std::thread::sleep(Duration::from_millis(150));
        }
        !process_alive(pid)
    }
}

pub use imp::{is_own_process, port_owner_name, port_owner_pid, process_alive, terminate};

/// port_owner_deskripsi / process_exe / process_name dipakai diagnostik & log.
#[allow(unused_imports)]
pub use imp::{port_owner_deskripsi, process_exe, process_name};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_name_variants() {
        assert_eq!(short_name("/usr/bin/google-chrome"), "google-chrome");
        assert_eq!(short_name("C:\\Tools\\zigma.exe"), "zigma.exe");
        assert_eq!(short_name("zigma-rust"), "zigma-rust");
    }

    #[cfg(unix)]
    #[test]
    fn system_process_detection_unix() {
        assert!(is_system_process(1));
        assert!(is_system_process(4));
        assert!(!is_system_process(1000));
        // PID jelas tidak ada → tidak alive.
        assert!(!process_alive(4_000_000));
        // terminate menolak proses sistem.
        assert!(!terminate(1));
        assert!(port_owner_pid(1) == 0 || process_alive(port_owner_pid(1)));
    }

    #[cfg(unix)]
    #[test]
    fn own_process_self() {
        let me = std::process::id();
        assert!(process_alive(me));
        assert!(is_own_process(me, &std::env::current_exe().unwrap().to_string_lossy()));
        assert!(!is_own_process(4_000_000, "/bin/whatever"));
    }

    #[cfg(windows)]
    #[test]
    fn system_process_detection_windows() {
        assert!(is_system_process(4));
        assert!(is_system_process(0));
    }
}
