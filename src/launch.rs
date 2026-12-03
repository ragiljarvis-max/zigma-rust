//! launch.rs — buka jendela browser mode `--app` (port ui.go + window_windows.go).
//! Hanya `std::process::Command`, TANPA dependency webview.

use std::path::Path;
use std::process::Command;

#[cfg(unix)]
use crate::version::APP_NAME;

/// argumen Chrome/Chromium mode --app (urutan persis skill go-single-binary-webapp).
pub fn app_args(url: &str, profile: &Path) -> Vec<String> {
    vec![
        format!("--app={url}"),
        "--window-size=1280,860".into(),
        format!("--user-data-dir={}", profile.display()),
        "--no-first-run".into(),
        "--no-default-browser-check".into(),
        "--disable-component-update".into(),
        "--disable-background-networking".into(),
        "--disable-session-crashed-bubble".into(),
        "--disable-features=Translate,TranslateUI,msEdgeTranslate".into(),
    ]
}

/// kandidat browser Chrome/Chromium (urutan prioritas).
pub const CHROME_CANDIDATES: [&str; 8] = [
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "microsoft-edge",
    "microsoft-edge-stable",
    "brave-browser",
    "vivaldi",
];

#[cfg(unix)]
pub fn open_window(url: &str, data_dir: &Path) -> bool {
    let profile = data_dir.join("browser-profile");
    let _ = std::fs::create_dir_all(&profile);
    let first_run = profile.join("First Run");
    if std::fs::metadata(&first_run).is_err() {
        let _ = std::fs::write(&first_run, b"");
    }

    for name in CHROME_CANDIDATES {
        let Some(path) = look_path(name) else { continue };
        let mut cmd = Command::new(&path);
        cmd.args(app_args(url, &profile));
        #[cfg(unix)]
        cmd.arg(format!("--class={APP_NAME}"));
        if cmd.spawn().is_ok() {
            return true;
        }
    }

    // Firefox: profil terpisah agar tidak ganggu profil pengguna.
    let ff_profile = data_dir.join("ff-profile");
    let _ = std::fs::create_dir_all(&ff_profile);
    if let Some(path) = look_path("firefox") {
        let mut cmd = Command::new(&path);
        cmd.args(["--new-window", "-profile"]).arg(&ff_profile).arg(url);
        if cmd.spawn().is_ok() {
            return true;
        }
    }

    if let Some(path) = look_path("xdg-open") {
        if Command::new(&path).arg(url).spawn().is_ok() {
            return true;
        }
    }
    false
}

#[cfg(unix)]
fn look_path(name: &str) -> Option<std::path::PathBuf> {
    if name.contains('/') {
        let p = std::path::PathBuf::from(name);
        return if p.is_file() { Some(p) } else { None };
    }
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|c| c.is_file())
}

#[cfg(windows)]
pub fn open_window(url: &str, data_dir: &Path) -> bool {
    // Fallback browser Chromium/Edge (WebView2 runtime tidak dijamin terpasang):
    // mode --app memakai jendela aplikasi, tanpa dependency webview.
    let profile = data_dir.join("browser-profile");
    let _ = std::fs::create_dir_all(&profile);
    let candidates = [
        "msedge.exe",
        "microsoft-edge",
        "chrome.exe",
        "google-chrome",
        "chromium",
    ];
    for name in candidates {
        let Some(path) = look_path(name) else { continue };
        let mut cmd = Command::new(&path);
        cmd.args(app_args(url, &profile));
        if cmd.spawn().is_ok() {
            return true;
        }
    }
    // Default browser OS, lalu handler protokol.
    if Command::new("cmd").args(["/c", "start", "", url]).spawn().is_ok() {
        return true;
    }
    if Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .is_ok()
    {
        return true;
    }
    false
}

#[cfg(windows)]
fn look_path(name: &str) -> Option<std::path::PathBuf> {
    if name.contains('\\') || name.contains('/') || name.eq_ignore_ascii_case("cmd") {
        let p = std::path::PathBuf::from(name);
        return if p.is_file() { Some(p) } else { None };
    }
    let path = std::env::var_os("PATH")?;
    let exe = if name.to_lowercase().ends_with(".exe") {
        name.to_string()
    } else {
        format!("{name}.exe")
    };
    std::env::split_paths(&path)
        .map(|dir| dir.join(&exe))
        .find(|c| c.is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_args_contract() {
        let profile = Path::new("/data/browser-profile");
        let args = app_args("http://127.0.0.1:40111", profile);
        assert_eq!(args[0], "--app=http://127.0.0.1:40111");
        assert!(args.iter().any(|a| a == "--window-size=1280,860"));
        assert!(args.iter().any(|a| a == "--user-data-dir=/data/browser-profile"));
        assert!(args.iter().any(|a| a == "--no-first-run"));
        assert!(args.iter().any(|a| a == "--no-default-browser-check"));
        assert!(args.iter().any(|a| a == "--disable-component-update"));
        assert!(args.iter().any(|a| a == "--disable-background-networking"));
        assert!(args.iter().any(|a| a == "--disable-session-crashed-bubble"));
        assert!(args.iter().any(|a| a.starts_with("--disable-features=Translate")));
    }

    #[test]
    fn chrome_candidates_order() {
        assert_eq!(CHROME_CANDIDATES[0], "google-chrome");
        assert_eq!(CHROME_CANDIDATES[1], "google-chrome-stable");
        assert_eq!(CHROME_CANDIDATES[2], "chromium");
        assert_eq!(CHROME_CANDIDATES[3], "chromium-browser");
    }
}
