//! store.rs — lapisan database SQLite (port store/store.go).
//! FASE 1: kerangka koneksi (rusqlite bundled, STATIS) + method yang dipakai
//! server (/api/v1/state). Skema, migrasi, dan CRUD arsip diport pada FASE 2.

use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Open: buka/membuat file database + PRAGMA dasar. Migrasi skema FASE 2.
    pub fn open(db_path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)
            .map_err(|e| anyhow::anyhow!("gagal membuka database {db_path:?}: {e}"))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(Self { conn: Mutex::new(conn) })
    }

    /// HasData: true bila tabel arsip sudah ada dan berisi baris (FASE 2 nyata).
    pub fn has_data(&self) -> bool {
        let conn = match self.conn.lock() {
            Ok(c) => c,
            Err(_) => return false,
        };
        let exists: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='archives'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !exists {
            return false;
        }
        conn.query_row("SELECT COUNT(*) > 0 FROM archives", [], |r| r.get(0))
            .unwrap_or(false)
    }

    /// StoredRNGCount: jumlah nilai RNG tersimpan di parameter profil (FASE 2 nyata).
    pub fn stored_rng_count(&self) -> anyhow::Result<usize> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        let exists: bool = conn
            .query_row(
                "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='param_profiles'",
                [],
                |r| r.get(0),
            )
            .unwrap_or(false);
        if !exists {
            return Ok(0);
        }
        let n: i64 = conn.query_row(
            "SELECT COALESCE(SUM(json_array_length(params_json, '$.RNGFields')), 0) FROM param_profiles",
            [],
            |r| r.get(0),
        )?;
        Ok(n.max(0) as usize)
    }

    pub fn close(&self) {
        // Connection ditutup otomatis saat Store di-drop (Mutex<Connection>).
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_creates_db_and_empty_state() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("zigma.db");
        let st = Store::open(&db).unwrap();
        assert!(db.exists());
        assert!(!st.has_data());
        assert_eq!(st.stored_rng_count().unwrap(), 0);
    }
}
