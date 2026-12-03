//! store.rs — lapisan database SQLite (port store/store.go + backup.go +
//! formulas.go + params.go). FASE 2: skema + migrasi setara Go, CRUD arsip,
//! baris stock, parameter, formula, audit, dan backup .zgb.
//!
//! Koneksi memakai rusqlite dengan feature `bundled` sehingga SQLite
//! dikompilasi statis ke dalam binary (tidak bergantung libsqlite sistem).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::Digest;

use crate::calc::{self, Params, RowResult};

// ── model ──────────────────────────────────────────────────────────────────

/// Archive: satu arsip mutasi stock (port store.Archive).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct Archive {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub kind: String,
    pub name: String,
    pub auto: i64,
    pub locked: i64,
    pub deleted_at: String,
    pub source_file: String,
    pub sha256: String,
    pub sheet: String,
    pub layout_version: String,
    pub period_start: String,
    pub period_end: String,
    pub row_count: i64,
    pub note: String,
    pub cell_selection: String,
    #[serde(default, skip_serializing_if = "is_zero_i64")]
    pub param_profile_id: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub param_profile_name: String,
    pub created_at: String,
    pub updated_at: String,
}

fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

/// Row: satu baris stock tersimpan (port store.Row). Nama field JSON
/// dibuat PascalCase persis Go agar backup .zgb antar-platform identik.
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Row {
    #[serde(rename = "ID")]
    pub id: i64,
    #[serde(rename = "ArchiveID")]
    pub archive_id: i64,
    #[serde(rename = "SourceRow")]
    pub source_row: i64,
    #[serde(rename = "Cell")]
    pub cell: String,
    #[serde(rename = "Unit")]
    pub unit: String,
    #[serde(rename = "ItemCode")]
    pub item_code: String,
    #[serde(rename = "ItemName")]
    pub item_name: String,
    #[serde(rename = "Brand")]
    pub brand: String,
    #[serde(rename = "TileType")]
    pub tile_type: String,
    #[serde(rename = "SizeRaw")]
    pub size_raw: String,
    #[serde(rename = "SizeKey")]
    pub size_key: String,
    #[serde(rename = "Lot")]
    pub lot: String,
    #[serde(rename = "IoID")]
    pub io_id: String,
    #[serde(rename = "IoValue")]
    pub io_value: String,
    #[serde(rename = "SubIoID")]
    pub sub_io_id: String,
    #[serde(rename = "AtID")]
    pub at_id: String,
    #[serde(rename = "TagNo")]
    pub tag_no: String,
    #[serde(rename = "SaldoAwal")]
    pub saldo_awal: i64,
    #[serde(rename = "ReceiptHP")]
    pub receipt_hp: i64,
    #[serde(rename = "HasilProd")]
    pub hasil_prod: i64,
    #[serde(rename = "Spb")]
    pub spb: i64,
    #[serde(rename = "TacIn")]
    pub tac_in: i64,
    #[serde(rename = "TacOut")]
    pub tac_out: i64,
    #[serde(rename = "Adjustment")]
    pub adjustment: i64,
    #[serde(rename = "Bpr")]
    pub bpr: i64,
    #[serde(rename = "InterOrgIn")]
    pub inter_org_in: i64,
    #[serde(rename = "InterOrgOut")]
    pub inter_org_out: i64,
    #[serde(rename = "Issuing")]
    pub issuing: i64,
    #[serde(rename = "KoreksiHP")]
    pub koreksi_hp: i64,
    #[serde(rename = "Pemakaian")]
    pub pemakaian: i64,
    #[serde(rename = "KoreksiPemakaian")]
    pub koreksi_pemakaian: i64,
    #[serde(rename = "TransferHP")]
    pub transfer_hp: i64,
    #[serde(rename = "Bpb")]
    pub bpb: i64,
    #[serde(rename = "ShipConfirm")]
    pub ship_confirm: i64,
    #[serde(rename = "Other")]
    pub other: i64,
    #[serde(rename = "SaldoAkhirFile")]
    pub saldo_akhir_file: i64,
    #[serde(rename = "SaldoCalc")]
    pub saldo_calc: i64,
    #[serde(rename = "TotalP")]
    pub total_p: i64,
    #[serde(rename = "Mismatch")]
    pub mismatch: i64,
}

/// FormulaRow: satu rumus untuk satu baris (port store.FormulaRow).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct FormulaRow {
    pub col: i64,
    pub ref_: String,
    pub formula: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub value: String,
    pub supported: bool,
}

/// FormulaCell: masukan untuk SaveFormulas (port importer.FormulaCell).
#[derive(Clone, Debug, Default)]
pub struct FormulaCell {
    pub sheet: String,
    pub row: i64,
    pub col: i64,
    pub ref_: String,
    pub formula: String,
    pub value: String,
    pub supported: bool,
}

/// ParamProfile: satu profil parameter (port store.ParamProfile).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ParamProfile {
    pub id: i64,
    pub name: String,
    pub params: Params,
    pub is_default: bool,
    pub created_at: String,
    pub updated_at: String,
}

// ── skema (port const schema di store.go) ─────────────────────────────────

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS archives (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  parent_id INTEGER,
  kind TEXT NOT NULL DEFAULT 'archive',
  name TEXT NOT NULL,
  auto INTEGER NOT NULL DEFAULT 0,
  locked INTEGER NOT NULL DEFAULT 0,
  locked_at TEXT, locked_by TEXT,
  deleted_at TEXT,
  source_file TEXT, sha256 TEXT, sheet TEXT, layout_version TEXT,
  period_start TEXT, period_end TEXT,
  row_count INTEGER DEFAULT 0, note TEXT,
  params_snapshot TEXT, cell_selection TEXT,
  created_at TEXT, updated_at TEXT
);
CREATE TABLE IF NOT EXISTS stock_rows (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  archive_id INTEGER NOT NULL,
  source_row INTEGER, cell TEXT, unit TEXT, item_code TEXT, item_name TEXT,
  brand TEXT, tile_type TEXT, size_raw TEXT, size_key TEXT, lot TEXT,
  saldo_awal INTEGER, receipt_hp INTEGER, hasil_produksi INTEGER, spb INTEGER,
  tac_in INTEGER, tac_out INTEGER, adjustment INTEGER, bpr INTEGER,
  inter_org_in INTEGER, inter_org_out INTEGER, issuing INTEGER,
  koreksi_hp INTEGER, pemakaian INTEGER, koreksi_pemakaian INTEGER,
  transfer_hp INTEGER, bpb INTEGER, ship_confirm INTEGER, other INTEGER,
  saldo_akhir_file INTEGER, saldo_akhir_calc INTEGER, total_pallet INTEGER, mismatch INTEGER
);
CREATE INDEX IF NOT EXISTS idx_rows_archive ON stock_rows(archive_id);
CREATE INDEX IF NOT EXISTS idx_rows_cell ON stock_rows(cell);
CREATE INDEX IF NOT EXISTS idx_rows_size ON stock_rows(size_key);
CREATE TABLE IF NOT EXISTS parameters (key TEXT PRIMARY KEY, value TEXT, unit TEXT, updated_at TEXT);
CREATE TABLE IF NOT EXISTS size_params (
  size_key TEXT PRIMARY KEY, dus_per_pallet INTEGER, pallets_per_row INTEGER, row_alloc_pct REAL
);
CREATE TABLE IF NOT EXISTS audit_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT, entity TEXT, entity_id TEXT, field TEXT,
  old_value TEXT, new_value TEXT, actor TEXT, created_at TEXT
);
CREATE TABLE IF NOT EXISTS exports (
  id INTEGER PRIMARY KEY AUTOINCREMENT, archive_id INTEGER, format TEXT, created_at TEXT
);
CREATE TABLE IF NOT EXISTS row_formulas (
  archive_id INTEGER NOT NULL, sheet TEXT NOT NULL, source_row INTEGER NOT NULL,
  col INTEGER NOT NULL, ref TEXT, formula TEXT, cached_value TEXT,
  supported INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_formulas_archive ON row_formulas(archive_id, sheet);
CREATE TABLE IF NOT EXISTS param_profiles (
  id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL,
  params_json TEXT NOT NULL, is_default INTEGER NOT NULL DEFAULT 0,
  created_at TEXT, updated_at TEXT
);
CREATE TABLE IF NOT EXISTS archive_prefs (
  archive_id INTEGER NOT NULL, key TEXT NOT NULL, value TEXT,
  updated_at TEXT, PRIMARY KEY(archive_id,key)
);
"#;

/// kolom tambahan hasil migrasi (port ensureColumns di store.go).
const EXTRA_ARCHIVE_COLS: [(&str, &str); 2] =
    [("param_profile_id", "INTEGER"), ("param_profile_name", "TEXT")];
const EXTRA_ROW_COLS: [(&str, &str); 5] = [
    ("io_id", "TEXT"),
    ("io_value", "TEXT"),
    ("sub_io_id", "TEXT"),
    ("at_id", "TEXT"),
    ("tag_no", "TEXT"),
];

pub fn now() -> String {
    chrono::Utc::now().to_rfc3339()
}

// ── koneksi + migrasi ─────────────────────────────────────────────────────

pub struct Store {
    conn: Mutex<Connection>,
}

impl Store {
    /// Open: buka/membuat file database + PRAGMA dasar setara DSN Go
    /// (foreign_keys, journal_mode WAL, busy_timeout) lalu migrasi skema.
    pub fn open(db_path: &Path) -> anyhow::Result<Self> {
        if let Some(parent) = db_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(db_path)
            .map_err(|e| anyhow::anyhow!("gagal membuka database {db_path:?}: {e}"))?;
        // busy_timeout dulu agar koneksi bersamaan tidak langsung gagal.
        conn.busy_timeout(std::time::Duration::from_millis(5000))?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let st = Self { conn: Mutex::new(conn) };
        st.migrate()?;
        Ok(st)
    }

    /// Open in-memory (untuk unit test).
    pub fn open_in_memory() -> anyhow::Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.busy_timeout(std::time::Duration::from_millis(5000))?;
        conn.pragma_update(None, "journal_mode", "MEMORY")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let st = Self { conn: Mutex::new(conn) };
        st.migrate()?;
        Ok(st)
    }

    pub fn close(&self) {
        // Connection ditutup otomatis saat Store di-drop (Mutex<Connection>).
    }

    fn migrate(&self) -> anyhow::Result<()> {
        let conn = self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))?;
        conn.execute_batch(SCHEMA)?;
        self.seed_params(&conn)?;
        self.ensure_columns(&conn)?;
        self.migrate_profiles(&conn)?;
        self.strip_default_hardcode(&conn)?;
        conn.pragma_update(None, "user_version", 3)?;
        Ok(())
    }

    /// ensureColumns menambahkan kolom provenance profil + kolom layout 32
    /// pada stock_rows (idempoten).
    fn ensure_columns(&self, conn: &Connection) -> anyhow::Result<()> {
        for (col, typ) in EXTRA_ARCHIVE_COLS {
            if !column_exists(conn, "archives", col)? {
                conn.execute(&format!("ALTER TABLE archives ADD COLUMN {col} {typ}"), [])?;
            }
        }
        for (col, typ) in EXTRA_ROW_COLS {
            if !column_exists(conn, "stock_rows", col)? {
                conn.execute(&format!("ALTER TABLE stock_rows ADD COLUMN {col} {typ}"), [])?;
            }
        }
        Ok(())
    }

    /// seedParams mengisi size_params + grid_total_rows dari EmptyParams.
    fn seed_params(&self, conn: &Connection) -> anyhow::Result<()> {
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM size_params", [], |r| r.get(0))?;
        if n > 0 {
            return Ok(());
        }
        let p = calc::empty_params();
        for (size, &dus) in &p.dus_per_pallet {
            conn.execute(
                "INSERT OR IGNORE INTO size_params(size_key,dus_per_pallet,pallets_per_row,row_alloc_pct) VALUES(?,?,?,?)",
                params![size, dus, *p.pallets_per_row.get(size).unwrap_or(&0), *p.row_alloc_pct.get(size).unwrap_or(&0.0)],
            )?;
        }
        conn.execute(
            "INSERT OR IGNORE INTO parameters(key,value,unit,updated_at) VALUES('grid_total_rows',?,'baris',?)",
            params![p.grid_total_rows.to_string(), now()],
        )?;
        Ok(())
    }

    /// migrateProfiles membuat profil default dari parameter global lama lalu
    /// mengisi snapshot arsip yang masih kosong (idempoten).
    fn migrate_profiles(&self, conn: &Connection) -> anyhow::Result<()> {
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM param_profiles", [], |r| r.get(0))?;
        if n == 0 {
            let p = self.params_conn(conn)?;
            let body = serde_json::to_string(&p)?;
            conn.execute(
                "INSERT INTO param_profiles(name,params_json,is_default,created_at,updated_at) VALUES(?,?,1,?,?)",
                params!["Default", body, now(), now()],
            )?;
        }
        let def_json: String = conn
            .query_row(
                "SELECT params_json FROM param_profiles WHERE is_default=1 ORDER BY id LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap_or_default();
        if def_json.is_empty() {
            return Ok(());
        }
        let ids: Vec<i64> = {
            let mut stmt = conn.prepare("SELECT id FROM archives WHERE COALESCE(params_snapshot,'')=''")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            rows.filter_map(|r| r.ok()).collect()
        };
        for id in ids {
            conn.execute(
                "UPDATE archives SET params_snapshot=? WHERE id=?",
                params![def_json, id],
            )?;
        }
        Ok(())
    }

    /// stripDefaultHardcode mengosongkan profil "Default" hanya bila isinya
    /// persis sama dengan DefaultParams (hardcode lama). Idempoten.
    fn strip_default_hardcode(&self, conn: &Connection) -> anyhow::Result<()> {
        let hard = serde_json::to_string(&calc::default_params()).unwrap_or_default();
        let empty = serde_json::to_string(&calc::empty_params()).unwrap_or_default();
        let hits: Vec<(i64, String)> = {
            let mut stmt = conn.prepare("SELECT id,params_json FROM param_profiles WHERE is_default=1")?;
            let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.filter_map(|r| r.ok()).collect()
        };
        for (id, raw) in hits {
            if raw == hard {
                conn.execute(
                    "UPDATE param_profiles SET params_json=?, updated_at=? WHERE id=?",
                    params![empty, now(), id],
                )?;
            }
        }
        Ok(())
    }

    // ── parameter (port Params/SaveParams + params.go) ────────────────────

    fn params_conn(&self, conn: &Connection) -> anyhow::Result<Params> {
        let mut p = Params::default();
        let mut stmt = conn.prepare("SELECT size_key,dus_per_pallet,pallets_per_row,row_alloc_pct FROM size_params")?;
        let rows = stmt.query_map([], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?, r.get::<_, f64>(3)?))
        })?;
        for row in rows {
            let (k, d, pr, alloc) = row?;
            p.dus_per_pallet.insert(k.clone(), d);
            p.pallets_per_row.insert(k.clone(), pr);
            p.row_alloc_pct.insert(k, alloc);
        }
        if let Ok(v) = conn.query_row("SELECT value FROM parameters WHERE key='grid_total_rows'", [], |r| r.get::<_, String>(0)) {
            if let Ok(n) = v.trim().parse::<i64>() {
                p.grid_total_rows = n;
            }
        }
        Ok(p)
    }

    /// Params: parameter global dari size_params + grid_total_rows.
    pub fn params(&self) -> anyhow::Result<Params> {
        let conn = self.lock()?;
        self.params_conn(&conn)
    }

    /// SaveParams: simpan parameter global (port SaveParams).
    pub fn save_params(&self, p: &Params, _actor: &str) -> anyhow::Result<()> {
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        save_params_conn(&tx, p)?;
        tx.commit()?;
        Ok(())
    }

    /// ParamsFor: snapshot parameter satu arsip (port ParamsFor di params.go).
    pub fn params_for(&self, id: i64) -> anyhow::Result<Params> {
        let conn = self.lock()?;
        let raw: Option<String> = conn
            .query_row("SELECT params_snapshot FROM archives WHERE id=?1", params![id], |r| r.get(0))
            .optional()?;
        match raw {
            Some(s) if !s.is_empty() => Ok(serde_json::from_str(&s).unwrap_or_default()),
            _ => self.params_conn(&conn),
        }
    }

    /// SaveParamsFor: simpan snapshot parameter + provenance profil arsip.
    pub fn save_params_for(&self, id: i64, p: &Params, profile_id: i64, profile_name: &str, _actor: &str) -> anyhow::Result<()> {
        let body = serde_json::to_string(p)?;
        let conn = self.lock()?;
        if profile_id > 0 {
            conn.execute(
                "UPDATE archives SET params_snapshot=?, param_profile_id=?, param_profile_name=?, updated_at=? WHERE id=?",
                params![body, profile_id, profile_name, now(), id],
            )?;
        } else {
            conn.execute(
                "UPDATE archives SET params_snapshot=?, updated_at=? WHERE id=?",
                params![body, now(), id],
            )?;
        }
        Ok(())
    }

    /// DefaultProfileParams: parameter profil default (fallback import).
    pub fn default_profile_params(&self) -> anyhow::Result<Params> {
        let conn = self.lock()?;
        let raw: Option<String> = conn
            .query_row(
                "SELECT params_json FROM param_profiles WHERE is_default=1 ORDER BY id LIMIT 1",
                [],
                |r| r.get(0),
            )
            .optional()?;
        Ok(match raw {
            Some(s) if !s.is_empty() => serde_json::from_str(&s).unwrap_or_default(),
            _ => self.params_conn(&conn)?,
        })
    }

    /// Profile: satu profil parameter (id, nama, params).
    pub fn profile(&self, id: i64) -> anyhow::Result<(i64, String, Params)> {
        let conn = self.lock()?;
        let (name, body): (String, String) = conn.query_row(
            "SELECT name,params_json FROM param_profiles WHERE id=?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let p = serde_json::from_str(&body).unwrap_or_default();
        Ok((id, name, p))
    }

    /// ProfileFull: satu profil parameter lengkap (port Profile di params.go).
    pub fn profile_full(&self, id: i64) -> anyhow::Result<ParamProfile> {
        let conn = self.lock()?;
        let (name, raw, def, created, updated): (String, String, i64, String, String) = conn.query_row(
            "SELECT name,params_json,is_default,COALESCE(created_at,''),COALESCE(updated_at,'') FROM param_profiles WHERE id=?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
        )?;
        Ok(ParamProfile {
            id,
            name,
            params: serde_json::from_str(&raw).unwrap_or_else(|_| calc::empty_params()),
            is_default: def == 1,
            created_at: created,
            updated_at: updated,
        })
    }

    /// ListProfiles: semua profil (port ListProfiles).
    pub fn list_profiles(&self) -> anyhow::Result<Vec<ParamProfile>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id,name,params_json,is_default,COALESCE(created_at,''),COALESCE(updated_at,'') FROM param_profiles ORDER BY is_default DESC, name",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, i64>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
            ))
        })?;
        let mut out = Vec::new();
        for row in rows {
            let (id, name, raw, def, created, updated) = row?;
            out.push(ParamProfile {
                id,
                name,
                params: serde_json::from_str(&raw).unwrap_or_else(|_| calc::empty_params()),
                is_default: def == 1,
                created_at: created,
                updated_at: updated,
            });
        }
        Ok(out)
    }

    /// CreateProfile: profil baru; is_default=true me-reset profil default lain.
    pub fn create_profile(&self, name: &str, p: &Params, is_default: bool) -> anyhow::Result<i64> {
        let body = serde_json::to_string(p)?;
        let conn = self.lock()?;
        let def = if is_default { 1 } else { 0 };
        if is_default {
            conn.execute("UPDATE param_profiles SET is_default=0", [])?;
        }
        conn.execute(
            "INSERT INTO param_profiles(name,params_json,is_default,created_at,updated_at) VALUES(?1,?2,?3,?4,?5)",
            params![name, body, def, now(), now()],
        )?;
        Ok(conn.last_insert_rowid())
    }

    /// UpdateProfile: ubah nama + parameter profil.
    pub fn update_profile(&self, id: i64, name: &str, p: &Params) -> anyhow::Result<()> {
        let body = serde_json::to_string(p)?;
        let conn = self.lock()?;
        conn.execute(
            "UPDATE param_profiles SET name=?1,params_json=?2,updated_at=?3 WHERE id=?4",
            params![name, body, now(), id],
        )?;
        Ok(())
    }

    /// RenameProfile: ubah nama profil saja.
    pub fn rename_profile(&self, id: i64, name: &str) -> anyhow::Result<()> {
        let conn = self.lock()?;
        conn.execute("UPDATE param_profiles SET name=?1,updated_at=?2 WHERE id=?3", params![name, now(), id])?;
        Ok(())
    }

    /// CloneProfile: salin profil jadi profil baru dengan nama lain.
    pub fn clone_profile(&self, id: i64, name: &str) -> anyhow::Result<i64> {
        let (_pid, _pname, p) = self.profile(id)?;
        self.create_profile(name, &p, false)
    }

    /// DeleteProfile: hapus profil parameter.
    pub fn delete_profile(&self, id: i64) -> anyhow::Result<()> {
        let conn = self.lock()?;
        conn.execute("DELETE FROM param_profiles WHERE id=?1", params![id])?;
        Ok(())
    }

    /// ProfileExistsByName: apakah profil dengan nama itu masih ada.
    pub fn profile_exists_by_name(&self, name: &str) -> bool {
        if name.is_empty() {
            return false;
        }
        let Ok(conn) = self.lock() else { return false };
        conn.query_row("SELECT COUNT(*) FROM param_profiles WHERE name=?1", params![name], |r| r.get::<_, i64>(0))
            .map(|n| n > 0)
            .unwrap_or(false)
    }

    /// ArchiveProfileName: nama profil tercatat untuk arsip ("" bila tak ada).
    pub fn archive_profile_name(&self, id: i64) -> String {
        let Ok(conn) = self.lock() else { return String::new() };
        conn.query_row("SELECT param_profile_name FROM archives WHERE id=?1", params![id], |r| r.get::<_, Option<String>>(0))
            .unwrap_or(None)
            .unwrap_or_default()
    }

    // ── preferensi UI per arsip (port ArchivePrefs/SaveArchivePrefs) ───────

    /// ArchivePrefs: seluruh preferensi UI arsip sebagai map key→string.
    pub fn archive_prefs(&self, archive_id: i64) -> anyhow::Result<BTreeMap<String, String>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT key, COALESCE(value,'') FROM archive_prefs WHERE archive_id=?1")?;
        let rows = stmt.query_map(params![archive_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
        let mut out: BTreeMap<String, String> = BTreeMap::new();
        for row in rows {
            let (k, v) = row?;
            out.insert(k, v);
        }
        Ok(out)
    }

    /// SaveArchivePrefs: timpa preferensi arsip dengan map key→string.
    pub fn save_archive_prefs(&self, archive_id: i64, prefs: &BTreeMap<String, String>) -> anyhow::Result<()> {
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM archive_prefs WHERE archive_id=?1", params![archive_id])?;
        {
            let mut stmt = tx.prepare("INSERT INTO archive_prefs(archive_id,key,value,updated_at) VALUES(?1,?2,?3,?4)")?;
            for (k, v) in prefs {
                stmt.execute(params![archive_id, k, v, now()])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    // ── status (dipakai /api/v1/state) ────────────────────────────────────

    /// HasData: true bila ada arsip nyata yang belum dihapus.
    pub fn has_data(&self) -> bool {
        let Ok(conn) = self.lock() else { return false };
        conn.query_row(
            "SELECT COUNT(*) FROM archives WHERE kind='archive' AND deleted_at IS NULL",
            [],
            |r| r.get::<_, i64>(0),
        )
        .map(|n| n > 0)
        .unwrap_or(false)
    }

    /// StoredRNGCount: jumlah nilai RNG tersimpan di profil parameter.
    pub fn stored_rng_count(&self) -> anyhow::Result<usize> {
        let conn = self.lock()?;
        let exists: bool = conn.query_row(
            "SELECT COUNT(*) > 0 FROM sqlite_master WHERE type='table' AND name='param_profiles'",
            [],
            |r| r.get(0),
        )?;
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
}

impl Row {
    /// to_importer_row: ubah baris stock tersimpan ke bentuk importer::Row
    /// (memetakan saldo_akhir_file → saldo_akhir_file, dipakai kalkulasi ulang).
    pub fn to_importer_row(&self) -> crate::importer::Row {
        crate::importer::Row {
            source_row: self.source_row,
            io_id: self.io_id.clone(),
            unit: self.unit.clone(),
            cell: self.cell.clone(),
            io_value: self.io_value.clone(),
            sub_io_id: self.sub_io_id.clone(),
            at_id: self.at_id.clone(),
            item_code: self.item_code.clone(),
            item_name: self.item_name.clone(),
            tag_no: self.tag_no.clone(),
            brand: self.brand.clone(),
            tile_type: self.tile_type.clone(),
            size_raw: self.size_raw.clone(),
            lot: self.lot.clone(),
            saldo_awal: self.saldo_awal,
            receipt_hp: self.receipt_hp,
            inter_org_in: self.inter_org_in,
            inter_org_out: self.inter_org_out,
            issuing: self.issuing,
            hasil_produksi: self.hasil_prod,
            koreksi_hp: self.koreksi_hp,
            pemakaian: self.pemakaian,
            koreksi_pemakaian: self.koreksi_pemakaian,
            transfer_hp: self.transfer_hp,
            bpb: self.bpb,
            bpr: self.bpr,
            adjustment: self.adjustment,
            spb: self.spb,
            tac_in: self.tac_in,
            tac_out: self.tac_out,
            ship_confirm: self.ship_confirm,
            other: self.other,
            saldo_akhir_file: self.saldo_akhir_file,
        }
    }
}

impl Store {
    fn lock(&self) -> anyhow::Result<std::sync::MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|e| anyhow::anyhow!("{e}"))
    }

    // ── arsip CRUD (port CreateArchive/ListArchives/Archive/dll) ──────────

    /// CreateArchive: simpan arsip + seluruh baris hasil perhitungan dalam
    /// satu transaksi, dikelompokkan ke folder tahun/bulan otomatis.
    pub fn create_archive(
        &self,
        file: &str,
        sheet: &str,
        layout: &str,
        name: &str,
        period_start: &str,
        period_end: &str,
        params: &Params,
        computed: &[RowResult],
        sha: &str,
    ) -> anyhow::Result<i64> {
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        ensure_auto_group(&tx, period_start)?;
        let parent = auto_group_id(&tx, period_start)?;
        let ps = serde_json::to_string(params)?;
        let sel = "[]";
        conn.execute(
            "INSERT INTO archives(parent_id,kind,name,auto,source_file,sha256,sheet,layout_version,period_start,period_end,row_count,params_snapshot,cell_selection,created_at,updated_at)
             VALUES(?1,'archive',?2,0,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![parent, name, file, sha, sheet, layout, period_start, period_end, computed.len() as i64, ps, sel, now(), now()],
        )?;
        let id = tx.last_insert_rowid();
        insert_rows(&tx, id, computed)?;
        tx.commit()?;
        Ok(id)
    }

    /// ListArchives: daftar arsip (folder + arsip), opsional sertakan sampah.
    pub fn list_archives(&self, include_trash: bool) -> anyhow::Result<Vec<Archive>> {
        let conn = self.lock()?;
        let mut q = String::from(
            "SELECT id,parent_id,kind,name,auto,locked,COALESCE(deleted_at,''),COALESCE(source_file,''),COALESCE(sha256,''),COALESCE(sheet,''),COALESCE(layout_version,''),COALESCE(period_start,''),COALESCE(period_end,''),row_count,COALESCE(note,''),COALESCE(cell_selection,''),COALESCE(created_at,''),COALESCE(updated_at,'') FROM archives",
        );
        if !include_trash {
            q.push_str(" WHERE deleted_at IS NULL");
        }
        q.push_str(" ORDER BY kind DESC, name");
        let mut stmt = conn.prepare(&q)?;
        let rows = stmt.query_map([], row_mapper_basic)?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    /// Archive: satu arsip berdasarkan id.
    pub fn archive(&self, id: i64) -> anyhow::Result<Archive> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id,parent_id,kind,name,auto,locked,COALESCE(deleted_at,''),COALESCE(source_file,''),COALESCE(sha256,''),COALESCE(sheet,''),COALESCE(layout_version,''),COALESCE(period_start,''),COALESCE(period_end,''),row_count,COALESCE(note,''),COALESCE(cell_selection,''),COALESCE(param_profile_id,0),COALESCE(param_profile_name,''),COALESCE(created_at,''),COALESCE(updated_at,'') FROM archives WHERE id=?1",
        )?;
        match stmt.query_row(params![id], row_mapper_full) {
            Ok(a) => Ok(a),
            Err(rusqlite::Error::QueryReturnedNoRows) => anyhow::bail!("arsip tidak ditemukan"),
            Err(e) => Err(e.into()),
        }
    }

    /// SetLocked: kunci/buka arsip (port SetLocked).
    pub fn set_locked(&self, id: i64, locked: bool, actor: &str) -> anyhow::Result<()> {
        let conn = self.lock()?;
        conn.execute(
            "UPDATE archives SET locked=?1, locked_at=?2, locked_by=?3, updated_at=?4 WHERE id=?5",
            params![if locked { 1 } else { 0 }, now(), actor, now(), id],
        )?;
        Ok(())
    }

    /// SetDeleted: pindah ke/pulihkan dari Sampah (soft delete).
    pub fn set_deleted(&self, id: i64, deleted: bool) -> anyhow::Result<()> {
        let conn = self.lock()?;
        if deleted {
            conn.execute("UPDATE archives SET deleted_at=?1, updated_at=?2 WHERE id=?3", params![now(), now(), id])?;
        } else {
            conn.execute("UPDATE archives SET deleted_at=NULL, updated_at=?1 WHERE id=?2", params![now(), id])?;
        }
        Ok(())
    }

    /// Rename: ubah nama arsip.
    pub fn rename(&self, id: i64, name: &str) -> anyhow::Result<()> {
        let conn = self.lock()?;
        conn.execute("UPDATE archives SET name=?1, updated_at=?2 WHERE id=?3", params![name, now(), id])?;
        Ok(())
    }

    /// Move: pindahkan arsip ke folder lain (port Move di backup.go).
    pub fn move_to(&self, id: i64, parent_id: Option<i64>) -> anyhow::Result<()> {
        let conn = self.lock()?;
        conn.execute("UPDATE archives SET parent_id=?1, updated_at=?2 WHERE id=?3", params![parent_id, now(), id])?;
        Ok(())
    }

    /// SetCellSelection: simpan daftar cell terpilih (JSON array).
    pub fn set_cell_selection(&self, id: i64, cells: &[String]) -> anyhow::Result<()> {
        let body = serde_json::to_string(cells)?;
        let conn = self.lock()?;
        conn.execute("UPDATE archives SET cell_selection=?1, updated_at=?2 WHERE id=?3", params![body, now(), id])?;
        Ok(())
    }

    /// Duplicate: salin arsip + baris + formula (port Duplicate).
    pub fn duplicate(&self, id: i64) -> anyhow::Result<i64> {
        let src = self.archive(id)?;
        let snap: String = {
            let conn = self.lock()?;
            conn.query_row("SELECT COALESCE(params_snapshot,'') FROM archives WHERE id=?1", params![id], |r| r.get(0)).unwrap_or_default()
        };
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO archives(parent_id,kind,name,auto,source_file,sha256,sheet,layout_version,period_start,period_end,row_count,note,params_snapshot,cell_selection,param_profile_id,param_profile_name,created_at,updated_at)
             VALUES(?1,'archive',?2,0,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16)",
            params![src.parent_id, format!("{} (copy)", src.name), src.source_file, src.sha256, src.sheet, src.layout_version, src.period_start, src.period_end, src.row_count, src.note, snap, src.cell_selection, src.param_profile_id, src.param_profile_name, now(), now()],
        )?;
        let new_id = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO stock_rows(archive_id,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
             saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
             inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
             saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch,io_id,io_value,sub_io_id,at_id,tag_no)
             SELECT ?1,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
             saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
             inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
             saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch,io_id,io_value,sub_io_id,at_id,tag_no FROM stock_rows WHERE archive_id=?2",
            params![new_id, id],
        )?;
        copy_formulas(&conn, id, new_id)?;
        Ok(new_id)
    }

    /// HardDelete: hapus permanen dari Sampah (port HardDelete).
    pub fn hard_delete(&self, id: i64) -> anyhow::Result<()> {
        let ar = self.archive(id)?;
        if ar.deleted_at.is_empty() {
            anyhow::bail!("hard delete hanya dari Sampah");
        }
        if ar.locked == 1 {
            anyhow::bail!("arsip terkunci");
        }
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM stock_rows WHERE archive_id=?1", params![id])?;
        tx.execute("DELETE FROM archives WHERE id=?1", params![id])?;
        tx.commit()?;
        Ok(())
    }
}

impl Store {
    // ── baris stock ───────────────────────────────────────────────────────

    /// Rows: seluruh baris stock satu arsip, berurutan sesuai id.
    pub fn rows(&self, archive_id: i64) -> anyhow::Result<Vec<Row>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT id,archive_id,source_row,COALESCE(cell,''),COALESCE(unit,''),COALESCE(item_code,''),COALESCE(item_name,''),COALESCE(brand,''),COALESCE(tile_type,''),COALESCE(size_raw,''),COALESCE(size_key,''),COALESCE(lot,''),
             COALESCE(saldo_awal,0),COALESCE(receipt_hp,0),COALESCE(hasil_produksi,0),COALESCE(spb,0),COALESCE(tac_in,0),COALESCE(tac_out,0),COALESCE(adjustment,0),COALESCE(bpr,0),
             COALESCE(inter_org_in,0),COALESCE(inter_org_out,0),COALESCE(issuing,0),COALESCE(koreksi_hp,0),COALESCE(pemakaian,0),COALESCE(koreksi_pemakaian,0),COALESCE(transfer_hp,0),COALESCE(bpb,0),COALESCE(ship_confirm,0),COALESCE(other,0),
             COALESCE(saldo_akhir_file,0),COALESCE(saldo_akhir_calc,0),COALESCE(total_pallet,0),COALESCE(mismatch,0),
             COALESCE(io_id,''),COALESCE(io_value,''),COALESCE(sub_io_id,''),COALESCE(at_id,''),COALESCE(tag_no,'') FROM stock_rows WHERE archive_id=?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![archive_id], |r| {
            Ok(Row {
                id: r.get(0)?,
                archive_id: r.get(1)?,
                source_row: r.get(2)?,
                cell: r.get(3)?,
                unit: r.get(4)?,
                item_code: r.get(5)?,
                item_name: r.get(6)?,
                brand: r.get(7)?,
                tile_type: r.get(8)?,
                size_raw: r.get(9)?,
                size_key: r.get(10)?,
                lot: r.get(11)?,
                saldo_awal: r.get(12)?,
                receipt_hp: r.get(13)?,
                hasil_prod: r.get(14)?,
                spb: r.get(15)?,
                tac_in: r.get(16)?,
                tac_out: r.get(17)?,
                adjustment: r.get(18)?,
                bpr: r.get(19)?,
                inter_org_in: r.get(20)?,
                inter_org_out: r.get(21)?,
                issuing: r.get(22)?,
                koreksi_hp: r.get(23)?,
                pemakaian: r.get(24)?,
                koreksi_pemakaian: r.get(25)?,
                transfer_hp: r.get(26)?,
                bpb: r.get(27)?,
                ship_confirm: r.get(28)?,
                other: r.get(29)?,
                saldo_akhir_file: r.get(30)?,
                saldo_calc: r.get(31)?,
                total_p: r.get(32)?,
                mismatch: r.get(33)?,
                io_id: r.get(34)?,
                io_value: r.get(35)?,
                sub_io_id: r.get(36)?,
                at_id: r.get(37)?,
                tag_no: r.get(38)?,
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    /// Cells: daftar cell unik satu arsip (urut).
    pub fn cells(&self, archive_id: i64) -> anyhow::Result<Vec<String>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT DISTINCT cell FROM stock_rows WHERE archive_id=?1 AND COALESCE(cell,'')<>'' ORDER BY cell")?;
        let rows = stmt.query_map(params![archive_id], |r| r.get(0))?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    /// BeforeRows: baris mentah dalam 32 kolom layout v1 (dipakai export BEFORE).
    pub fn before_rows(&self, archive_id: i64) -> anyhow::Result<Vec<crate::importer::Row>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare(
            "SELECT COALESCE(io_id,''),COALESCE(unit,''),COALESCE(cell,''),COALESCE(io_value,''),
             COALESCE(sub_io_id,''),COALESCE(at_id,''),COALESCE(item_code,''),COALESCE(item_name,''),COALESCE(tag_no,''),
             COALESCE(brand,''),COALESCE(tile_type,''),COALESCE(size_raw,''),COALESCE(lot,''),
             COALESCE(saldo_awal,0),COALESCE(receipt_hp,0),COALESCE(inter_org_in,0),COALESCE(inter_org_out,0),
             COALESCE(issuing,0),COALESCE(hasil_produksi,0),COALESCE(koreksi_hp,0),COALESCE(pemakaian,0),
             COALESCE(koreksi_pemakaian,0),COALESCE(transfer_hp,0),COALESCE(bpb,0),COALESCE(bpr,0),
             COALESCE(adjustment,0),COALESCE(spb,0),COALESCE(tac_in,0),COALESCE(tac_out,0),
             COALESCE(ship_confirm,0),COALESCE(other,0),COALESCE(saldo_akhir_file,0)
             FROM stock_rows WHERE archive_id=?1 ORDER BY id",
        )?;
        let rows = stmt.query_map(params![archive_id], |r| {
            Ok(crate::importer::Row {
                io_id: r.get(0)?,
                unit: r.get(1)?,
                cell: r.get(2)?,
                io_value: r.get(3)?,
                sub_io_id: r.get(4)?,
                at_id: r.get(5)?,
                item_code: r.get(6)?,
                item_name: r.get(7)?,
                tag_no: r.get(8)?,
                brand: r.get(9)?,
                tile_type: r.get(10)?,
                size_raw: r.get(11)?,
                lot: r.get(12)?,
                saldo_awal: r.get(13)?,
                receipt_hp: r.get(14)?,
                inter_org_in: r.get(15)?,
                inter_org_out: r.get(16)?,
                issuing: r.get(17)?,
                hasil_produksi: r.get(18)?,
                koreksi_hp: r.get(19)?,
                pemakaian: r.get(20)?,
                koreksi_pemakaian: r.get(21)?,
                transfer_hp: r.get(22)?,
                bpb: r.get(23)?,
                bpr: r.get(24)?,
                adjustment: r.get(25)?,
                spb: r.get(26)?,
                tac_in: r.get(27)?,
                tac_out: r.get(28)?,
                ship_confirm: r.get(29)?,
                other: r.get(30)?,
                saldo_akhir_file: r.get(31)?,
                ..Default::default()
            })
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }

    // ── formula (port formulas.go) ────────────────────────────────────────

    /// SaveFormulas: ganti seluruh formula milik satu arsip.
    pub fn save_formulas(&self, archive_id: i64, cells: &[FormulaCell]) -> anyhow::Result<()> {
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute("DELETE FROM row_formulas WHERE archive_id=?1", params![archive_id])?;
        {
            let mut stmt = tx.prepare("INSERT INTO row_formulas(archive_id,sheet,source_row,col,ref,formula,cached_value,supported) VALUES(?1,?2,?3,?4,?5,?6,?7,?8)")?;
            for c in cells {
                stmt.execute(params![archive_id, c.sheet, c.row, c.col, c.ref_, c.formula, c.value, if c.supported { 1 } else { 0 }])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// CopyFormulas: salin formula antar arsip (duplicate/restore).
    pub fn copy_formulas(&self, from_id: i64, to_id: i64) -> anyhow::Result<()> {
        let conn = self.lock()?;
        copy_formulas(&conn, from_id, to_id)
    }

    /// Formulas: map source_row → daftar rumus untuk satu sheet.
    pub fn formulas(&self, archive_id: i64, sheet: &str) -> anyhow::Result<std::collections::BTreeMap<i64, Vec<FormulaRow>>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT source_row,col,COALESCE(ref,''),COALESCE(formula,''),COALESCE(cached_value,''),supported FROM row_formulas WHERE archive_id=?1 AND sheet=?2 ORDER BY source_row,col")?;
        let rows = stmt.query_map(params![archive_id, sheet], |r| {
            let sup: i64 = r.get(5)?;
            Ok((
                r.get::<_, i64>(0)?,
                FormulaRow { col: r.get(1)?, ref_: r.get(2)?, formula: r.get(3)?, value: r.get(4)?, supported: sup == 1 },
            ))
        })?;
        let mut out: std::collections::BTreeMap<i64, Vec<FormulaRow>> = Default::default();
        for row in rows {
            let (sr, f) = row?;
            out.entry(sr).or_default().push(f);
        }
        Ok(out)
    }

    /// FormulaCount: jumlah formula tersimpan satu arsip.
    pub fn formula_count(&self, archive_id: i64) -> i64 {
        let Ok(conn) = self.lock() else { return 0 };
        conn.query_row("SELECT COUNT(*) FROM row_formulas WHERE archive_id=?1", params![archive_id], |r| r.get(0)).unwrap_or(0)
    }

    // ── audit (port Audit/AuditList) ──────────────────────────────────────

    pub fn audit(&self, entity: &str, entity_id: &str, field: &str, old_v: &str, new_v: &str, actor: &str) -> anyhow::Result<()> {
        let conn = self.lock()?;
        conn.execute(
            "INSERT INTO audit_log(entity,entity_id,field,old_value,new_value,actor,created_at) VALUES(?1,?2,?3,?4,?5,?6,?7)",
            params![entity, entity_id, field, old_v, new_v, actor, now()],
        )?;
        Ok(())
    }

    pub fn audit_list(&self, limit: i64) -> anyhow::Result<Vec<serde_json::Value>> {
        let conn = self.lock()?;
        let mut stmt = conn.prepare("SELECT entity,entity_id,field,old_value,new_value,actor,created_at FROM audit_log ORDER BY id DESC LIMIT ?1")?;
        let rows = stmt.query_map(params![limit], |r| {
            Ok(serde_json::json!({
                "entity": r.get::<_, String>(0)?,
                "entity_id": r.get::<_, String>(1)?,
                "field": r.get::<_, String>(2)?,
                "old": r.get::<_, String>(3)?,
                "new": r.get::<_, String>(4)?,
                "actor": r.get::<_, String>(5)?,
                "at": r.get::<_, String>(6)?,
            }))
        })?;
        Ok(rows.filter_map(|r| r.ok()).collect())
    }
}

fn save_params_conn(conn: &Connection, p: &Params) -> anyhow::Result<()> {
    for (k, &d) in &p.dus_per_pallet {
        let pr = p.pallets_per_row.get(k).copied().unwrap_or(0);
        let alloc = p.row_alloc_pct.get(k).copied().unwrap_or(0.0);
        conn.execute(
            "INSERT INTO size_params(size_key,dus_per_pallet,pallets_per_row,row_alloc_pct) VALUES(?,?,?,?)
             ON CONFLICT(size_key) DO UPDATE SET dus_per_pallet=excluded.dus_per_pallet,
             pallets_per_row=excluded.pallets_per_row, row_alloc_pct=excluded.row_alloc_pct",
            params![k, d, pr, alloc],
        )?;
    }
    conn.execute(
        "INSERT INTO parameters(key,value,unit,updated_at) VALUES('grid_total_rows',?,'baris',?)
         ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at",
        params![p.grid_total_rows.to_string(), now()],
    )?;
    Ok(())
}

fn column_exists(conn: &Connection, table: &str, col: &str) -> anyhow::Result<bool> {
    let name: Option<String> = conn
        .query_row(
            "SELECT name FROM pragma_table_info(?1) WHERE name=?2",
            params![table, col],
            |r| r.get(0),
        )
        .optional()?;
    Ok(name.is_some())
}

// ── backup .zgb (port backup.go ExportZGB/RestoreZGB/BackupDB) ────────────

#[derive(Serialize, Deserialize)]
struct ZgbManifest<'a> {
    version: String,
    archive: Archive,
    rows_sha256: String,
    created_at: String,
    #[serde(skip)]
    _marker: std::marker::PhantomData<&'a ()>,
}

impl Store {
    /// ExportZGB: kemas satu arsip + barisnya jadi berkas .zgb (zip).
    pub fn export_zgb(&self, id: i64) -> anyhow::Result<Vec<u8>> {
        let ar = self.archive(id)?;
        let rows = self.rows(id)?;
        let mut rows_buf = String::new();
        for r in &rows {
            rows_buf.push_str(&serde_json::to_string(r)?);
            rows_buf.push('\n');
        }
        let sum = sha2::Sha256::digest(rows_buf.as_bytes());
        let man = ZgbManifest {
            version: "0.1.0".into(),
            archive: ar,
            rows_sha256: hex_encode(&sum),
            created_at: now(),
            _marker: Default::default(),
        };
        let man_buf = serde_json::to_vec_pretty(&man)?;
        let mut out = std::io::Cursor::new(Vec::new());
        {
            let mut zw = zip::ZipWriter::new(&mut out);
            let opts: zip::write::SimpleFileOptions = Default::default();
            zw.start_file("manifest.json", opts)?;
            std::io::Write::write_all(&mut zw, &man_buf)?;
            zw.start_file("rows.jsonl", opts)?;
            std::io::Write::write_all(&mut zw, rows_buf.as_bytes())?;
            zw.finish()?;
        }
        Ok(out.into_inner())
    }

    /// RestoreZGB: baca .zgb, verifikasi checksum, lalu buat arsip baru.
    pub fn restore_zgb(&self, data: &[u8], parent_id: Option<i64>) -> anyhow::Result<i64> {
        let cursor = std::io::Cursor::new(data);
        let mut zr = zip::ZipArchive::new(cursor).map_err(|_| anyhow::anyhow!("bukan berkas .zgb yang sah"))?;
        let mut man: Option<ZgbManifest<'_>> = None;
        let mut rows_raw: Vec<u8> = Vec::new();
        for i in 0..zr.len() {
            let mut f = zr.by_index(i)?;
            match f.name().to_string().as_str() {
                "manifest.json" => {
                    let mut buf = String::new();
                    std::io::Read::read_to_string(&mut f, &mut buf)?;
                    man = Some(serde_json::from_str(&buf)?);
                }
                "rows.jsonl" => {
                    let mut buf = Vec::new();
                    std::io::Read::read_to_end(&mut f, &mut buf)?;
                    rows_raw = buf;
                }
                _ => {}
            }
        }
        let man = man.ok_or_else(|| anyhow::anyhow!("manifest tidak ditemukan"))?;
        let sum = sha2::Sha256::digest(&rows_raw);
        if hex_encode(&sum) != man.rows_sha256 {
            anyhow::bail!("checksum rusak — restore ditolak");
        }
        let pid = parent_id.or(man.archive.parent_id);
        let conn = self.lock()?;
        let tx = conn.unchecked_transaction()?;
        tx.execute(
            "INSERT INTO archives(parent_id,kind,name,auto,source_file,sha256,sheet,layout_version,period_start,period_end,row_count,note,params_snapshot,cell_selection,created_at,updated_at)
             VALUES(?1,'archive',?2,0,?3,?4,?5,?6,?7,?8,?9,?10,'',?11,?12,?13)",
            params![pid, man.archive.name, man.archive.source_file, man.archive.sha256, man.archive.sheet, man.archive.layout_version, man.archive.period_start, man.archive.period_end, man.archive.row_count, man.archive.note, man.archive.cell_selection, now(), now()],
        )?;
        let id = tx.last_insert_rowid();
        restore_rows(&tx, id, &rows_raw)?;
        tx.commit()?;
        Ok(id)
    }

    /// BackupDB: salin database ke folder backup memakai VACUUM INTO.
    pub fn backup_db(&self, backup_dir: &Path) -> anyhow::Result<PathBuf> {
        std::fs::create_dir_all(backup_dir)?;
        let name = format!("zigma_{}.db", chrono::Utc::now().format("%Y%m%d-%H%M%S"));
        let dest = backup_dir.join(name);
        let conn = self.lock()?;
        conn.execute("VACUUM INTO ?1", params![dest.to_string_lossy().as_bytes()])?;
        Ok(dest)
    }

    /// ListBackups: daftar berkas .db di folder backup.
    pub fn list_backups(&self, backup_dir: &Path) -> anyhow::Result<Vec<String>> {
        let mut out = Vec::new();
        let entries = match std::fs::read_dir(backup_dir) {
            Ok(e) => e,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(out),
            Err(e) => return Err(e.into()),
        };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_file() && p.extension().map(|x| x == "db").unwrap_or(false) {
                out.push(p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default());
            }
        }
        out.sort();
        Ok(out)
    }
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

// ── helper bebas (port fungsi level paket di store.go) ────────────────────

/// baca 18 kolom dasar arsip → Archive (tanpa provenance profil).
fn row_mapper_basic(r: &rusqlite::Row<'_>) -> rusqlite::Result<Archive> {
    let parent: Option<i64> = r.get(1)?;
    Ok(Archive {
        id: r.get(0)?,
        parent_id: parent,
        kind: r.get(2)?,
        name: r.get(3)?,
        auto: r.get(4)?,
        locked: r.get(5)?,
        deleted_at: r.get(6)?,
        source_file: r.get(7)?,
        sha256: r.get(8)?,
        sheet: r.get(9)?,
        layout_version: r.get(10)?,
        period_start: r.get(11)?,
        period_end: r.get(12)?,
        row_count: r.get(13)?,
        note: r.get(14)?,
        cell_selection: r.get(15)?,
        created_at: r.get(16)?,
        updated_at: r.get(17)?,
        ..Default::default()
    })
}

/// baca 20 kolom arsip termasuk provenance profil.
fn row_mapper_full(r: &rusqlite::Row<'_>) -> rusqlite::Result<Archive> {
    let parent: Option<i64> = r.get(1)?;
    Ok(Archive {
        id: r.get(0)?,
        parent_id: parent,
        kind: r.get(2)?,
        name: r.get(3)?,
        auto: r.get(4)?,
        locked: r.get(5)?,
        deleted_at: r.get(6)?,
        source_file: r.get(7)?,
        sha256: r.get(8)?,
        sheet: r.get(9)?,
        layout_version: r.get(10)?,
        period_start: r.get(11)?,
        period_end: r.get(12)?,
        row_count: r.get(13)?,
        note: r.get(14)?,
        cell_selection: r.get(15)?,
        param_profile_id: r.get(16)?,
        param_profile_name: r.get(17)?,
        created_at: r.get(18)?,
        updated_at: r.get(19)?,
    })
}

/// insert_rows: masukkan hasil perhitungan (RowResult) ke stock_rows (38 kolom).
fn insert_rows(conn: &Connection, archive_id: i64, computed: &[RowResult]) -> anyhow::Result<()> {
    let mut stmt = conn.prepare(
        "INSERT INTO stock_rows(archive_id,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
         saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
         inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
         saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch,io_id,io_value,sub_io_id,at_id,tag_no)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27,?28,?29,?30,?31,?32,?33,?34,?35,?36,?37,?38)",
    )?;
    for r in computed {
        let i = &r.input;
        stmt.execute(params![
            archive_id, i.source_row, i.cell, "", i.item_code, i.item_name, r.brand_code, "", i.size_raw, r.size_key, i.lot,
            i.saldo_awal, i.receipt_hp, i.hasil_prod, i.spb, i.tac_in, i.tac_out, i.adjustment, i.bpr,
            i.inter_org_in, i.inter_org_out, i.issuing, i.koreksi_hp, i.pemakaian, i.koreksi_pemakaian, i.transfer_hp, i.bpb, i.ship_confirm, i.other,
            i.saldo_akhir, r.saldo_calc, r.total_p, if r.mismatch { 1 } else { 0 },
            i.io_id, i.io_value, i.sub_io_id, i.at_id, i.tag_no
        ])?;
    }
    Ok(())
}

/// restore_rows: baca rows.jsonl (satu Row per baris) lalu sisipkan.
fn restore_rows(conn: &Connection, archive_id: i64, rows_raw: &[u8]) -> anyhow::Result<()> {
    let text = std::str::from_utf8(rows_raw)?;
    let mut stmt = conn.prepare(
        "INSERT INTO stock_rows(archive_id,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
         saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
         inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
         saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch,io_id,io_value,sub_io_id,at_id,tag_no)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14,?15,?16,?17,?18,?19,?20,?21,?22,?23,?24,?25,?26,?27,?28,?29,?30,?31,?32,?33,?34,?35,?36,?37,?38)",
    )?;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let r: Row = serde_json::from_str(line)?;
        stmt.execute(params![
            archive_id, r.source_row, r.cell, "", r.item_code, r.item_name, r.brand, "", r.size_raw, r.size_key, r.lot,
            r.saldo_awal, r.receipt_hp, r.hasil_prod, r.spb, r.tac_in, r.tac_out, r.adjustment, r.bpr,
            r.inter_org_in, r.inter_org_out, r.issuing, r.koreksi_hp, r.pemakaian, r.koreksi_pemakaian, r.transfer_hp, r.bpb, r.ship_confirm, r.other,
            r.saldo_akhir_file, r.saldo_calc, r.total_p, r.mismatch,
            r.io_id, r.io_value, r.sub_io_id, r.at_id, r.tag_no
        ])?;
    }
    Ok(())
}

/// ensureAutoGroup: pastikan folder tahun + bulan otomatis ada.
fn ensure_auto_group(tx: &Connection, period_start: &str) -> anyhow::Result<()> {
    let (year, month) = group_parts(period_start);
    if year.is_empty() {
        return Ok(());
    }
    let y_id: i64 = match tx.query_row(
        "SELECT id FROM archives WHERE kind='folder' AND name=?1 AND auto=1",
        params![year],
        |r| r.get(0),
    ) {
        Ok(id) => id,
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            tx.execute(
                "INSERT INTO archives(parent_id,kind,name,auto,created_at,updated_at) VALUES(NULL,'folder',?1,1,?2,?3)",
                params![year, now(), now()],
            )?;
            tx.last_insert_rowid()
        }
        Err(e) => return Err(e.into()),
    };
    if let Err(e) = tx.query_row(
        "SELECT id FROM archives WHERE kind='folder' AND name=?1 AND auto=1",
        params![month],
        |r| r.get::<_, i64>(0),
    ) {
        if e == rusqlite::Error::QueryReturnedNoRows {
            tx.execute(
                "INSERT INTO archives(parent_id,kind,name,auto,created_at,updated_at) VALUES(?1,'folder',?2,1,?3,?4)",
                params![y_id, month, now(), now()],
            )?;
        } else {
            return Err(e.into());
        }
    }
    Ok(())
}

/// autoGroupID: id folder bulan otomatis (None bila periode kosong).
fn auto_group_id(tx: &Connection, period_start: &str) -> anyhow::Result<Option<i64>> {
    let (_year, month) = group_parts(period_start);
    if month.is_empty() {
        return Ok(None);
    }
    let id = tx.query_row(
        "SELECT id FROM archives WHERE kind='folder' AND name=?1 AND auto=1",
        params![month],
        |r| r.get(0),
    )?;
    Ok(Some(id))
}

fn group_parts(period_start: &str) -> (String, String) {
    if period_start.len() < 7 {
        return (String::new(), String::new());
    }
    (period_start[..4].to_string(), period_start[..7].to_string())
}

/// copy_formulas: salin rumus antar arsip (dipakai duplicate).
fn copy_formulas(conn: &Connection, from_id: i64, to_id: i64) -> anyhow::Result<()> {
    conn.execute(
        "INSERT INTO row_formulas(archive_id,sheet,source_row,col,ref,formula,cached_value,supported)
         SELECT ?1,sheet,source_row,col,ref,formula,cached_value,supported FROM row_formulas WHERE archive_id=?2",
        params![to_id, from_id],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::{self, RowInput};

    fn sample_input(sr: i64, cell: &str) -> RowInput {
        RowInput {
            source_row: sr,
            cell: cell.into(),
            item_code: "F1A".into(),
            item_name: "Keramik 30X30 Merah".into(),
            brand: "ASIA".into(),
            size_raw: "30x30".into(),
            lot: "L1".into(),
            saldo_awal: 100,
            receipt_hp: 50,
            spb: 20,
            saldo_akhir: 130,
            ..Default::default()
        }
    }

    fn computed(rows: &[RowInput]) -> Vec<RowResult> {
        calc::compute(rows, &calc::empty_params())
    }

    #[test]
    fn open_creates_schema_and_empty_state() {
        let st = Store::open_in_memory().unwrap();
        // semua tabel & index dasar harus ada.
        let conn = st.lock().unwrap();
        for t in ["archives", "stock_rows", "parameters", "size_params", "audit_log", "exports", "row_formulas", "param_profiles", "archive_prefs"] {
            let n: i64 = conn
                .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1", params![t], |r| r.get(0))
                .unwrap();
            assert_eq!(n, 1, "tabel {t} hilang");
        }
        for ix in ["idx_rows_archive", "idx_rows_cell", "idx_rows_size", "idx_formulas_archive"] {
            let n: i64 = conn
                .query_row("SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name=?1", params![ix], |r| r.get(0))
                .unwrap();
            assert_eq!(n, 1, "index {ix} hilang");
        }
        // kolom tambahan hasil migrasi.
        for c in ["io_id", "io_value", "sub_io_id", "at_id", "tag_no"] {
            assert!(column_exists(&conn, "stock_rows", c).unwrap(), "kolom stock_rows.{c} hilang");
        }
        for c in ["param_profile_id", "param_profile_name"] {
            assert!(column_exists(&conn, "archives", c).unwrap(), "kolom archives.{c} hilang");
        }
        drop(conn);
        assert!(!st.has_data());
        assert_eq!(st.stored_rng_count().unwrap(), 0);
    }

    #[test]
    fn migrate_seeds_profile_and_size_params() {
        let st = Store::open_in_memory().unwrap();
        let conn = st.lock().unwrap();
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM param_profiles WHERE is_default=1", [], |r| r.get(0)).unwrap();
        assert!(n >= 1, "profil default tidak di-seed");
        drop(conn);
        let p = st.default_profile_params().unwrap();
        let _ = p;
    }

    #[test]
    fn archive_and_rows_roundtrip() {
        let st = Store::open_in_memory().unwrap();
        let inputs = vec![sample_input(2, "C1"), sample_input(3, "C2")];
        let comp = computed(&inputs);
        let p = calc::empty_params();
        let id = st
            .create_archive("book.xlsx", "BEFORE", "v1", "Arsip Uji", "2024-01-15", "2024-01-31", &p, &comp, "deadbeef")
            .unwrap();
        assert!(id > 0);

        let ar = st.archive(id).unwrap();
        assert_eq!(ar.name, "Arsip Uji");
        assert_eq!(ar.kind, "archive");
        assert_eq!(ar.sheet, "BEFORE");
        assert_eq!(ar.layout_version, "v1");
        assert_eq!(ar.row_count, 2);
        assert_eq!(ar.sha256, "deadbeef");
        assert!(ar.parent_id.is_some(), "arsip dikelompokkan ke folder bulan");

        // folder otomatis tahun + bulan dibuat.
        let list = st.list_archives(false).unwrap();
        assert!(list.iter().any(|a| a.kind == "folder" && a.name == "2024"));
        assert!(list.iter().any(|a| a.kind == "folder" && a.name == "2024-01"));

        let rows = st.rows(id).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].cell, "C1");
        assert_eq!(rows[0].source_row, 2);
        assert_eq!(rows[0].size_key, "30X30");
        assert_eq!(rows[0].saldo_akhir_file, 130);
        // saldo_calc = identitas saldo (jumlah SEMUA kolom mutasi), bukan saldo akhir file.
        assert_eq!(rows[0].saldo_calc, 170); // 100+50-20
        assert_eq!(rows[0].mismatch, 1); // 170 != 130

        let cells = st.cells(id).unwrap();
        assert_eq!(cells, vec!["C1", "C2"]);
    }

    #[test]
    fn archive_lifecycle_lock_delete_duplicate_harddelete() {
        let st = Store::open_in_memory().unwrap();
        let comp = computed(&[sample_input(2, "C1")]);
        let id = st
            .create_archive("b.xlsx", "BEFORE", "v1", "A", "2024-02-01", "2024-02-10", &calc::empty_params(), &comp, "")
            .unwrap();

        st.set_locked(id, true, "op").unwrap();
        assert_eq!(st.archive(id).unwrap().locked, 1);
        // hard delete ditolak saat belum di Sampah.
        assert!(st.hard_delete(id).is_err());

        st.set_deleted(id, true).unwrap();
        assert!(!st.has_data());
        assert!(st.list_archives(false).unwrap().iter().all(|a| a.id != id));
        assert!(st.list_archives(true).unwrap().iter().any(|a| a.id == id));

        // hard delete ditolak saat terkunci.
        assert!(st.hard_delete(id).is_err());
        st.set_locked(id, false, "op").unwrap();
        st.hard_delete(id).unwrap();
        assert!(st.archive(id).is_err());
    }

    #[test]
    fn duplicate_copies_rows() {
        let st = Store::open_in_memory().unwrap();
        let comp = computed(&[sample_input(2, "C1"), sample_input(3, "C1")]);
        let id = st
            .create_archive("b.xlsx", "BEFORE", "v1", "Asli", "2024-03-01", "2024-03-05", &calc::empty_params(), &comp, "")
            .unwrap();
        let copy = st.duplicate(id).unwrap();
        assert_ne!(copy, id);
        assert_eq!(st.archive(copy).unwrap().name, "Asli (copy)");
        assert_eq!(st.rows(copy).unwrap().len(), 2);
    }

    #[test]
    fn params_snapshot_roundtrip() {
        let st = Store::open_in_memory().unwrap();
        let comp = computed(&[sample_input(2, "C1")]);
        let id = st
            .create_archive("b.xlsx", "BEFORE", "v1", "A", "2024-04-01", "2024-04-05", &calc::empty_params(), &comp, "")
            .unwrap();
        let mut p = calc::empty_params();
        p.grid_total_rows = 42;
        st.save_params_for(id, &p, 0, "", "op").unwrap();
        assert_eq!(st.params_for(id).unwrap().grid_total_rows, 42);
        assert_eq!(st.archive(id).unwrap().param_profile_id, 0);
    }

    #[test]
    fn zgb_backup_restore_roundtrip() {
        let st = Store::open_in_memory().unwrap();
        let comp = computed(&[sample_input(2, "C1"), sample_input(3, "C2")]);
        let id = st
            .create_archive("b.xlsx", "BEFORE", "v1", "ZGB", "2024-05-01", "2024-05-05", &calc::empty_params(), &comp, "ff00")
            .unwrap();
        let blob = st.export_zgb(id).unwrap();
        assert!(blob.len() > 0);

        // checksum rusak → restore ditolak.
        let mut tampered = blob.clone();
        let last = tampered.len() - 1;
        tampered[last] = tampered[last].wrapping_add(1);
        let res = st.restore_zgb(&tampered, None);
        // kemungkinan gagal di unzip ATAU di checksum; keduanya ok selama ditolak.
        if let Ok(bad_id) = res {
            let _ = bad_id;
            panic!("restore harusnya ditolak karena checksum rusak");
        }

        let new_id = st.restore_zgb(&blob, None).unwrap();
        assert_ne!(new_id, id);
        let ar = st.archive(new_id).unwrap();
        assert_eq!(ar.name, "ZGB");
        assert_eq!(ar.sha256, "ff00");
        let rows = st.rows(new_id).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].cell, "C1");
        assert_eq!(rows[0].saldo_akhir_file, 130);
    }

    #[test]
    fn audit_and_formulas() {
        let st = Store::open_in_memory().unwrap();
        st.audit("archive", "1", "import", "", "b.xlsx", "op").unwrap();
        let list = st.audit_list(10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0]["field"], "import");

        let comp = computed(&[sample_input(2, "C1")]);
        let id = st
            .create_archive("b.xlsx", "BEFORE", "v1", "F", "2024-06-01", "2024-06-02", &calc::empty_params(), &comp, "")
            .unwrap();
        st.save_formulas(id, &[FormulaCell { sheet: "BEFORE".into(), row: 2, col: 13, ref_: "N2".into(), formula: "=SUM(N2:N2)".into(), value: "100".into(), supported: true }])
            .unwrap();
        assert_eq!(st.formula_count(id), 1);
        let f = st.formulas(id, "BEFORE").unwrap();
        assert_eq!(f.get(&2).map(|v| v.len()), Some(1));

        // duplicate ikut menyalin formula.
        let copy = st.duplicate(id).unwrap();
        assert_eq!(st.formula_count(copy), 1);
    }

    #[test]
    fn before_rows_maps_32_columns() {
        let st = Store::open_in_memory().unwrap();
        let comp = computed(&[sample_input(2, "C1")]);
        let id = st
            .create_archive("b.xlsx", "BEFORE", "v1", "B", "2024-07-01", "2024-07-02", &calc::empty_params(), &comp, "")
            .unwrap();
        let before = st.before_rows(id).unwrap();
        assert_eq!(before.len(), 1);
        assert_eq!(before[0].cell, "C1");
        assert_eq!(before[0].saldo_akhir_file, 130);
        assert_eq!(before[0].item_name, "Keramik 30X30 Merah");
    }
}



