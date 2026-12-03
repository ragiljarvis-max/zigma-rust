//! paths.rs — resolusi folder data & berkas (port paths.go).

use std::path::PathBuf;

/// Paths: semua lokasi berkas turunan folder data.
#[derive(Clone, Debug)]
pub struct Paths {
    pub data_dir: PathBuf,
    pub db_path: PathBuf,
    pub port_path: PathBuf,
    pub lock_path: PathBuf,
    pub log_path: PathBuf,
}

impl Paths {
    pub fn backup_dir(&self) -> PathBuf {
        self.data_dir.join("backups")
    }
    pub fn browser_profile_dir(&self) -> PathBuf {
        self.data_dir.join("browser-profile")
    }
}

/// portable_dir: bila folder tempat binary bisa ditulis → pakai <exe>/data.
fn portable_dir() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
    let dir = exe.parent()?.to_path_buf();
    let probe = dir.join(".zigma-write-test");
    std::fs::write(&probe, b"").ok()?;
    let _ = std::fs::remove_file(&probe);
    Some(dir.join("data"))
}

/// resolve_paths(flag_data): flag > portable dir > config dir OS ("zigma").
pub fn resolve_paths(flag_data: &str) -> anyhow::Result<Paths> {
    let data_dir = if !flag_data.is_empty() {
        PathBuf::from(flag_data)
    } else if let Some(d) = portable_dir() {
        d
    } else if let Some(cfg) = dirs::config_dir() {
        cfg.join("zigma")
    } else {
        anyhow::bail!("tidak bisa menentukan folder data");
    };
    std::fs::create_dir_all(&data_dir)
        .map_err(|e| anyhow::anyhow!("gagal membuat folder data: {e}"))?;
    Ok(Paths {
        db_path: data_dir.join("zigma.db"),
        port_path: data_dir.join("zigma.port"),
        lock_path: data_dir.join("zigma.lock"),
        log_path: data_dir.join("zigma.log"),
        data_dir,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_derived_from_data_dir() {
        let p = resolve_paths("/tmp/zigma-rust-test-data").unwrap();
        assert_eq!(p.db_path, PathBuf::from("/tmp/zigma-rust-test-data/zigma.db"));
        assert_eq!(p.port_path, PathBuf::from("/tmp/zigma-rust-test-data/zigma.port"));
        assert_eq!(p.backup_dir(), PathBuf::from("/tmp/zigma-rust-test-data/backups"));
        let _ = std::fs::remove_dir_all("/tmp/zigma-rust-test-data");
    }
}
