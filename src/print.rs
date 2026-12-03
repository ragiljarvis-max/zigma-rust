//! print.rs — deteksi & cetak printer (port print_unix.go / print_windows.go).
//!
//! Linux/macOS: enumerasi via CUPS (`lpstat -a`), cetak RAW via `lp -d <printer>`
//! dengan media kertas + portrait. Windows: cetak RAW via `print` (cmd) ke
//! printer default/share — tanpa dependency winspool agar build tetap offline.

/// cup_media: kertas → nama media CUPS.
pub fn cup_media(paper: &str) -> &'static str {
    match paper {
        "letter85" => "Letter",
        "a4" => "A4",
        _ => "Custom.8x11in",
    }
}

#[cfg(unix)]
pub fn list_printers() -> anyhow::Result<Vec<String>> {
    let out = std::process::Command::new("lpstat").arg("-a").output()?;
    let mut names = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        let first = line.split_whitespace().next().unwrap_or("");
        if !first.is_empty() {
            names.push(first.to_string());
        }
    }
    Ok(names)
}

#[cfg(unix)]
pub fn default_printer() -> Option<String> {
    let out = std::process::Command::new("lpstat").arg("-d").output().ok()?;
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if let Some(i) = line.find(':') {
            let v = line[i + 1..].trim();
            if !v.is_empty() {
                return Some(v.to_string());
            }
        }
    }
    None
}

/// raw_print: `lp -d <printer> -o portrait -o media=...` membaca teks dari stdin.
#[cfg(unix)]
pub fn raw_print(printer: &str, data: &[u8], paper: &str) -> anyhow::Result<()> {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let mut child = Command::new("lp")
        .args(["-d", printer, "-o", "portrait", "-o", &format!("media={}", cup_media(paper)), "-"])
        .stdin(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(data)?;
    }
    let status = child.wait()?;
    if !status.success() {
        anyhow::bail!("lp keluar dengan status {}", status);
    }
    Ok(())
}

#[cfg(windows)]
pub fn list_printers() -> anyhow::Result<Vec<String>> {
    // `wmic printer get name` — tersedia pada Windows; gagal → daftar kosong.
    let out = std::process::Command::new("cmd")
        .args(["/c", "wmic printer get name"])
        .output()?;
    let mut names = Vec::new();
    for (i, line) in String::from_utf8_lossy(&out.stdout).lines().enumerate() {
        let name = line.trim();
        if i > 0 && !name.is_empty() {
            names.push(name.to_string());
        }
    }
    Ok(names)
}

#[cfg(windows)]
pub fn default_printer() -> Option<String> {
    let out = std::process::Command::new("cmd")
        .args(["/c", "wmic printer where default='TRUE' get name"])
        .output().ok()?;
    for (i, line) in String::from_utf8_lossy(&out.stdout).lines().enumerate() {
        let name = line.trim();
        if i > 0 && !name.is_empty() {
            return Some(name.to_string());
        }
    }
    None
}

/// raw_print (Windows): kirim teks via `print /D:\\machine\printer file`.
#[cfg(windows)]
pub fn raw_print(printer: &str, data: &[u8], _paper: &str) -> anyhow::Result<()> {
    let tmp = std::env::temp_dir().join(format!("zigma-print-{}.prn", std::process::id()));
    std::fs::write(&tmp, data)?;
    let target = if printer.contains('\\') {
        printer.to_string()
    } else {
        format!(r"\\localhost\{printer}")
    };
    let status = std::process::Command::new("cmd")
        .args(["/c", "print", "/D:", &target])
        .arg(&tmp)
        .status()?;
    let _ = std::fs::remove_file(&tmp);
    if !status.success() {
        anyhow::bail!("print keluar dengan status {status}");
    }
    Ok(())
}

#[cfg(not(any(unix, windows)))]
pub fn list_printers() -> anyhow::Result<Vec<String>> {
    Ok(Vec::new())
}

#[cfg(not(any(unix, windows)))]
pub fn default_printer() -> Option<String> {
    None
}

#[cfg(not(any(unix, windows)))]
pub fn raw_print(_printer: &str, _data: &[u8], _paper: &str) -> anyhow::Result<()> {
    anyhow::bail!("pencetakan tidak didukung pada platform ini")
}
