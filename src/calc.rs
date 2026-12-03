//! calc.rs — model perhitungan saldo (port calc/calc.go + normalize.go + period.go).

use std::collections::BTreeMap;

use regex::Regex;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(rename_all = "PascalCase")]
pub struct Params {
    #[serde(default)]
    pub dus_per_pallet: BTreeMap<String, i64>,
    #[serde(default)]
    pub pallets_per_row: BTreeMap<String, i64>,
    #[serde(default)]
    pub row_alloc_pct: BTreeMap<String, f64>,
    #[serde(default)]
    pub grid_total_rows: i64,
    #[serde(default)]
    pub cell_rows: BTreeMap<String, i64>,
    #[serde(default)]
    pub cell_size_rows: BTreeMap<String, BTreeMap<String, i64>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cell_total_rows: BTreeMap<String, i64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub cell_profiles: BTreeMap<String, CellProfile>,
    #[serde(rename = "RNGFields", default, skip_serializing_if = "Vec::is_empty")]
    pub rng_fields: Vec<String>,
    #[serde(default)]
    pub days: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct CellProfile {
    #[serde(default, skip_serializing_if = "crate::calc::is_zero_i64")]
    pub profile_id: i64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub profile_name: String,
    #[serde(rename = "DusPerPallet", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub dus_per_pallet: BTreeMap<String, i64>,
    #[serde(rename = "PalletsPerRow", default, skip_serializing_if = "BTreeMap::is_empty")]
    pub pallets_per_row: BTreeMap<String, i64>,
}

/// is_zero_i64: helper untuk serde skip_serializing_if.
pub fn is_zero_i64(v: &i64) -> bool {
    *v == 0
}

/// EmptyParams: parameter tanpa nilai hardcode.
pub fn empty_params() -> Params {
    Params::default()
}

/// DefaultParams: nilai hardcode lama (dipakai halaman uji cetak & stripDefaultHardcode).
pub fn default_params() -> Params {
    Params {
        dus_per_pallet: [
            ("30X30", 108i64),
            ("25X40", 132),
            ("40X40", 96),
            ("20X40", 120),
            ("30X60", 96),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect(),
        pallets_per_row: [
            ("30X30", 35i64),
            ("25X40", 28),
            ("40X40", 15),
            ("20X40", 28),
            ("30X60", 35),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect(),
        row_alloc_pct: [
            ("30X30", 5f64),
            ("25X40", 51.0),
            ("40X40", 15.0),
            ("20X40", 28.0),
            ("30X60", 1.0),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect(),
        grid_total_rows: 164,
        days: 17,
        ..Default::default()
    }
}

impl Params {
    fn matrix_total(&self) -> i64 {
        self.cell_size_rows
            .values()
            .flat_map(|m| m.values())
            .filter(|&&n| n > 0)
            .sum()
    }

    /// TotalRows: matriks cell×ukuran → Σ CellRows → GridTotalRows.
    pub fn total_rows(&self) -> i64 {
        let t = self.matrix_total();
        if t > 0 {
            return t;
        }
        let t: i64 = self.cell_rows.values().filter(|&&v| v > 0).sum();
        if t > 0 {
            t
        } else {
            self.grid_total_rows
        }
    }

    /// RowsFor: baris fisik untuk cell+ukuran dari matriks (0 bila tidak dialokasikan).
    pub fn rows_for(&self, cell: &str, size: &str) -> i64 {
        self.cell_size_rows.get(cell).and_then(|m| m.get(size)).copied().unwrap_or(0)
    }

    /// AllocRows: baris dialokasikan untuk satu ukuran.
    pub fn alloc_rows(&self, size: &str) -> f64 {
        if self.matrix_total() > 0 {
            self.cell_size_rows
                .values()
                .map(|m| m.get(size).copied().unwrap_or(0) as f64)
                .sum()
        } else {
            self.row_alloc_pct.get(size).copied().unwrap_or(0.0) / 100.0 * self.total_rows() as f64
        }
    }

    pub fn cell_rows_total(&self, cell: &str) -> i64 {
        self.cell_size_rows
            .get(cell)
            .map(|m| m.values().filter(|&&n| n > 0).sum())
            .unwrap_or(0)
    }

    /// ScopeCells: batasi parameter ke cell terpilih (lihat ScopeCells Go).
    pub fn scope_cells(&self, cells: &[String]) -> Params {
        let mut out = self.clone();
        if self.matrix_total() == 0 || cells.is_empty() {
            return out;
        }
        let any_keep = cells.iter().any(|c| self.cell_size_rows.contains_key(c));
        if !any_keep && !self.cell_size_rows.is_empty() {
            return out;
        }
        let keep: std::collections::HashSet<&str> = cells.iter().map(|s| s.as_str()).collect();
        let mut kept: std::collections::HashSet<String> = Default::default();
        let mut csr: BTreeMap<String, BTreeMap<String, i64>> = Default::default();
        for (cell, by_size) in &self.cell_size_rows {
            if !keep.contains(cell.as_str()) {
                continue;
            }
            let cp: BTreeMap<String, i64> = by_size.iter().filter(|(_, &n)| n != 0).map(|(k, &v)| (k.clone(), v)).collect();
            if !cp.is_empty() {
                csr.insert(cell.clone(), cp);
                kept.insert(cell.clone());
            }
        }
        for cell in self.cell_total_rows.keys() {
            if keep.contains(cell.as_str()) {
                kept.insert(cell.clone());
                csr.entry(cell.clone()).or_default();
            }
        }
        for cell in self.cell_profiles.keys() {
            if keep.contains(cell.as_str()) {
                kept.insert(cell.clone());
                csr.entry(cell.clone()).or_default();
            }
        }
        out.cell_size_rows = csr;
        out.cell_total_rows = self
            .cell_total_rows
            .iter()
            .filter(|(c, _)| kept.contains(*c))
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        out.cell_profiles = self
            .cell_profiles
            .iter()
            .filter(|(c, _)| kept.contains(*c))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        out.cell_rows = self
            .cell_rows
            .iter()
            .filter(|(c, _)| keep.contains(c.as_str()))
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        out.grid_total_rows = out.total_rows();
        out
    }

    /// ForCell: parameter efektif satu cell (profil per cell menimpa global).
    pub fn for_cell(&self, cell: &str) -> Params {
        let mut out = self.clone();
        if let Some(cp) = self.cell_profiles.get(cell) {
            if !cp.dus_per_pallet.is_empty() {
                let mut m = self.dus_per_pallet.clone();
                for (k, &v) in &cp.dus_per_pallet {
                    m.insert(k.clone(), v);
                }
                out.dus_per_pallet = m;
            }
            if !cp.pallets_per_row.is_empty() {
                let mut m = self.pallets_per_row.clone();
                for (k, &v) in &cp.pallets_per_row {
                    m.insert(k.clone(), v);
                }
                out.pallets_per_row = m;
            }
        }
        out
    }

    /// FlattenCellProfiles: gabungkan CellProfiles ke map global (positif saja).
    pub fn flatten_cell_profiles(&self) -> Params {
        let mut out = self.clone();
        if self.cell_profiles.is_empty() {
            return out;
        }
        let mut dus = self.dus_per_pallet.clone();
        let mut ppr = self.pallets_per_row.clone();
        for prof in self.cell_profiles.values() {
            for (k, &v) in &prof.dus_per_pallet {
                if v > 0 {
                    dus.insert(k.clone(), v);
                }
            }
            for (k, &v) in &prof.pallets_per_row {
                if v > 0 {
                    ppr.insert(k.clone(), v);
                }
            }
        }
        out.dus_per_pallet = dus;
        out.pallets_per_row = ppr;
        out
    }

    fn clone_deep(&self) -> Params {
        self.clone()
    }
}

// ── RNG provenance (port calc/rng.go) ──

pub const RNG_DUS_PER_PALLET: &str = "DusPerPallet";
pub const RNG_PALLETS_PER_ROW: &str = "PalletsPerRow";
pub const RNG_CELL_TOTAL_ROWS: &str = "CellTotalRows";
pub const RNG_CELL_SIZE_ROWS: &str = "CellSizeRows";

fn rng_key(field: &str, key: &str) -> String {
    format!("{field}:{key}")
}

impl Params {
    /// MarkRNG: tandai satu nilai sebagai hasil RNG (idempoten).
    pub fn mark_rng(mut self, field: &str, key: &str) -> Params {
        let k = rng_key(field, key);
        if !self.rng_fields.contains(&k) {
            self.rng_fields.push(k);
        }
        self
    }

    pub fn is_rng(&self, field: &str, key: &str) -> bool {
        self.rng_fields.contains(&rng_key(field, key))
    }

    pub fn rng_count(&self) -> usize {
        self.rng_fields.len()
    }

    /// DestroyRNG: kosongkan nilai bertanda RNG; kembalikan (params bersih, jumlah dihapus).
    pub fn destroy_rng(&self) -> (Params, usize) {
        let mut out = self.clone_deep();
        let mut removed = 0usize;
        for f in &self.rng_fields {
            let Some(i) = f.find(':') else { continue };
            if i == 0 {
                continue;
            }
            let (field, key) = (&f[..i], &f[i + 1..]);
            match field {
                RNG_DUS_PER_PALLET => {
                    if out.dus_per_pallet.contains_key(key) {
                        out.dus_per_pallet.insert(key.to_string(), 0);
                        removed += 1;
                    }
                }
                RNG_PALLETS_PER_ROW => {
                    if out.pallets_per_row.contains_key(key) {
                        out.pallets_per_row.insert(key.to_string(), 0);
                        removed += 1;
                    }
                }
                RNG_CELL_TOTAL_ROWS => {
                    if out.cell_total_rows.contains_key(key) {
                        out.cell_total_rows.insert(key.to_string(), 0);
                        removed += 1;
                    }
                }
                RNG_CELL_SIZE_ROWS => {
                    if let Some(j) = key.find('|') {
                        if j > 0 {
                            let (cell, size) = (&key[..j], &key[j + 1..]);
                            if let Some(by) = out.cell_size_rows.get_mut(cell) {
                                if by.contains_key(size) {
                                    by.insert(size.to_string(), 0);
                                    removed += 1;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        out.rng_fields = Vec::new();
        (out, removed)
    }
}

pub fn destroy_rng(p: Params) -> Params {
    p.destroy_rng().0
}

/// NormalizeCellTotals: isi CellTotalRows kosong/0 dengan Σ baris ukuran cell.
pub fn normalize_cell_totals(p: &mut Params) {
    for (cell, by_size) in &p.cell_size_rows {
        let sum: i64 = by_size.values().filter(|&&r| r > 0).sum();
        if sum > 0 && p.cell_total_rows.get(cell).copied().unwrap_or(0) < sum {
            p.cell_total_rows.insert(cell.clone(), sum);
        }
    }
}

/// ValidateCellSizeRows + ValidateCellProfiles.
pub fn validate_cell_size_rows(p: &Params) -> anyhow::Result<()> {
    for (cell, by_size) in &p.cell_size_rows {
        let mut total = 0i64;
        for (size, &rows) in by_size {
            if rows < 0 {
                anyhow::bail!("jumlah baris tidak boleh negatif: cell {cell:?} ukuran {size:?}");
            }
            total += rows;
        }
        if total > 0 {
            let limit = p.cell_total_rows.get(cell).copied().unwrap_or(0);
            if limit <= 0 {
                anyhow::bail!("cell {cell:?} memiliki {total} baris ukuran tetapi total baris per cell kosong/0");
            }
            if total > limit {
                anyhow::bail!("cell {cell:?} memiliki {total} baris, melebihi total baris per cell {limit}");
            }
        }
    }
    validate_cell_profiles(p)
}

pub fn validate_cell_profiles(p: &Params) -> anyhow::Result<()> {
    for (cell, prof) in &p.cell_profiles {
        if cell.trim().is_empty() {
            anyhow::bail!("parameter per cell tanpa nama cell");
        }
        for (size, &v) in &prof.dus_per_pallet {
            if v < 0 {
                anyhow::bail!("cell {cell:?} ukuran {size:?}: dus/pallet tidak boleh negatif");
            }
        }
        for (size, &v) in &prof.pallets_per_row {
            if v < 0 {
                anyhow::bail!("cell {cell:?} ukuran {size:?}: pallet/baris tidak boleh negatif");
            }
        }
    }
    Ok(())
}

// ── baris & perhitungan ──

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RowInput {
    pub source_row: i64,
    pub cell: String,
    pub item_code: String,
    pub item_name: String,
    pub brand: String,
    pub size_raw: String,
    pub lot: String,
    pub io_id: String,
    pub io_value: String,
    pub sub_io_id: String,
    pub at_id: String,
    pub tag_no: String,
    pub saldo_awal: i64,
    pub receipt_hp: i64,
    pub hasil_prod: i64,
    pub spb: i64,
    pub tac_in: i64,
    pub tac_out: i64,
    pub adjustment: i64,
    pub bpr: i64,
    pub saldo_akhir: i64,
    pub inter_org_in: i64,
    pub inter_org_out: i64,
    pub issuing: i64,
    pub koreksi_hp: i64,
    pub pemakaian: i64,
    pub koreksi_pemakaian: i64,
    pub transfer_hp: i64,
    pub bpb: i64,
    pub ship_confirm: i64,
    pub other: i64,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct RowResult {
    #[serde(flatten)]
    pub input: RowInput,
    pub size_key: String,
    pub saldo_calc: i64,
    pub total_p: i64,
    pub mismatch: bool,
    pub brand_code: String,
    pub unrounded_hp: f64,
}

/// BalanceIdentity: identitas saldo (semua kolom mutasi dijumlahkan).
pub fn balance_identity(r: &RowInput) -> i64 {
    r.saldo_awal
        + r.receipt_hp
        + r.inter_org_in
        - r.inter_org_out
        - r.issuing
        + r.hasil_prod
        + r.koreksi_hp
        - r.pemakaian
        + r.koreksi_pemakaian
        + r.transfer_hp
        + r.bpb
        + r.bpr
        + r.adjustment
        + r.spb
        + r.tac_in
        + r.tac_out
        + r.ship_confirm
        + r.other
}

/// TotalP: pallet = ceil(saldo / dus_per_pallet).
pub fn total_p(saldo_akhir: i64, size_key: &str, p: &Params) -> i64 {
    if saldo_akhir <= 0 {
        return 0;
    }
    let isi = p.dus_per_pallet.get(size_key).copied().unwrap_or(0);
    if isi <= 0 {
        return 0;
    }
    (saldo_akhir as f64 / isi as f64).ceil() as i64
}

pub fn compute(rows: &[RowInput], p: &Params) -> Vec<RowResult> {
    rows.iter()
        .map(|r| {
            let size = size_of(&r.item_name, &r.size_raw);
            let calc = balance_identity(r);
            let effective = p.for_cell(&r.cell);
            RowResult {
                input: r.clone(),
                size_key: size.clone(),
                saldo_calc: calc,
                total_p: total_p(calc, &size, &effective),
                mismatch: calc != r.saldo_akhir,
                brand_code: normalize_brand(r),
                unrounded_hp: unrounded(calc, &size, &effective),
            }
        })
        .collect()
}

fn unrounded(saldo: i64, size_key: &str, p: &Params) -> f64 {
    let isi = p.dus_per_pallet.get(size_key).copied().unwrap_or(0);
    if isi <= 0 || saldo <= 0 {
        0.0
    } else {
        saldo as f64 / isi as f64
    }
}

// ── normalisasi (port calc/normalize.go) ──

fn re_size() -> Regex {
    Regex::new(r"(\d+)(?:[.,]\d+)?\s*[xX×]\s*(\d+)(?:[.,]\d+)?").unwrap()
}

fn re_digits() -> Regex {
    Regex::new(r"\d+").unwrap()
}

pub fn normalize_size(raw: &str) -> String {
    let s = raw.trim().to_uppercase();
    if let Some(m) = re_size().captures(&s) {
        return format!("{}X{}", &m[1], &m[2]);
    }
    let parts: Vec<&str> = re_digits().find_iter(&s).map(|m| m.as_str()).collect();
    match parts.len() {
        n if n >= 2 => format!("{}X{}", parts[0], parts[1]),
        1 => parts[0].to_string(),
        _ => s,
    }
}

/// SizeOf: sumber utama Item Name, kolom Ukuran hanya fallback.
pub fn size_of(item_name: &str, size_raw: &str) -> String {
    if re_size().is_match(&item_name.to_uppercase()) {
        normalize_size(item_name)
    } else {
        normalize_size(size_raw)
    }
}

pub fn normalize_brand(r: &RowInput) -> String {
    let m = r.brand.to_uppercase();
    if m.contains("ASIA") {
        return "A".into();
    }
    if m.contains("PLATINUM") {
        return "P".into();
    }
    let code = r.item_code.to_uppercase();
    if ["F1A", "F2B", "F2Q", "F2S"].iter().any(|t| code.contains(t)) {
        "A".into()
    } else if code.contains("F1P") {
        "P".into()
    } else {
        String::new()
    }
}

// ── periode (port calc/period.go) ──

/// PeriodDays: jumlah hari inklusif antara dua tanggal ISO (YYYY-MM-DD).
pub fn period_days(start: &str, end: &str) -> anyhow::Result<i64> {
    let from = chrono::NaiveDate::parse_from_str(start, "%Y-%m-%d")
        .map_err(|e| anyhow::anyhow!("periode mulai tidak valid: {e}"))?;
    let to = chrono::NaiveDate::parse_from_str(end, "%Y-%m-%d")
        .map_err(|e| anyhow::anyhow!("periode akhir tidak valid: {e}"))?;
    if to < from {
        anyhow::bail!("periode akhir lebih awal dari periode mulai");
    }
    Ok((to - from).num_days() + 1)
}

// ── rekap (port calc/rekap.go) ──

pub const SIZE_ORDER: [&str; 5] = ["30X30", "25X40", "40X40", "20X40", "30X60"];

pub fn is_canonical_size(size: &str) -> bool {
    SIZE_ORDER.contains(&size)
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "PascalCase")]
pub struct SizeRecap {
    pub size: String,
    pub pallets: i64,
    pub dus: i64,
    pub rows: i64,
    pub share_pallet: f64,
    pub share_dus: f64,
    pub capacity_pallet: f64,
    pub capacity_dus: f64,
    pub row_alloc: f64,
    #[serde(rename = "PalletsPerRow")]
    pub pallets_per_row: i64,
    #[serde(rename = "DusPerPallet")]
    pub dus_per_pallet: i64,
    #[serde(rename = "UsedRows")]
    pub used_rows: f64,
    #[serde(rename = "AllocRows")]
    pub alloc_rows: f64,
    #[serde(rename = "Canonical")]
    pub canonical: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Summary {
    pub rows: i64,
    pub filled: i64,
    pub capacity_pallet: f64,
    pub capacity_dus: f64,
    pub available: f64,
    #[serde(rename = "AvgHP")]
    pub avg_hp: f64,
    pub avg_pickup: f64,
    pub net: f64,
    pub days: f64,
    pub total_rows: i64,
    pub dus_total: i64,
    pub occupancy: f64,
    pub mismatch: i64,
    pub sizes: Vec<SizeRecap>,
    pub other_sizes: i64,
    pub capacity_known: bool,
}

fn size_list(agg: &BTreeMap<String, SizeRecap>) -> Vec<String> {
    let mut out: Vec<String> = SIZE_ORDER.iter().filter(|s| agg.contains_key(**s)).map(|s| s.to_string()).collect();
    let mut extra: Vec<String> = agg
        .keys()
        .filter(|s| !is_canonical_size(s))
        .cloned()
        .collect();
    extra.sort();
    out.extend(extra);
    out
}

pub fn compute_summary(rows: &[RowResult], p: &Params) -> Summary {
    let mut s = Summary {
        capacity_pallet: 0.0,
        capacity_dus: 0.0,
        total_rows: p.total_rows(),
        ..Default::default()
    };
    let mut agg: BTreeMap<String, SizeRecap> = SIZE_ORDER
        .iter()
        .map(|sz| (sz.to_string(), SizeRecap { size: sz.to_string(), canonical: true, ..Default::default() }))
        .collect();
    let matrix_sizes: std::collections::HashSet<&String> = p.cell_size_rows.values().flat_map(|m| m.keys()).collect();
    for size in matrix_sizes {
        if !agg.contains_key(size) && p.alloc_rows(size) > 0.0 {
            agg.insert(size.clone(), SizeRecap { size: size.clone(), canonical: is_canonical_size(size), ..Default::default() });
        }
    }
    for r in rows {
        s.rows += 1;
        s.filled += r.total_p;
        s.dus_total += r.saldo_calc;
        if r.mismatch {
            s.mismatch += 1;
        }
        let a = agg.entry(r.size_key.clone()).or_insert_with(|| SizeRecap { size: r.size_key.clone(), ..Default::default() });
        a.pallets += r.total_p;
        a.dus += r.saldo_calc;
        a.rows += 1;
    }
    let mut hp_dus: BTreeMap<String, f64> = Default::default();
    let mut hp_cnt: BTreeMap<String, i64> = Default::default();
    let mut pick_dus: BTreeMap<String, f64> = Default::default();
    let mut pick_cnt: BTreeMap<String, i64> = Default::default();
    for r in rows {
        *hp_dus.entry(r.size_key.clone()).or_default() += r.input.receipt_hp as f64;
        *hp_cnt.entry(r.size_key.clone()).or_default() += 1;
        *pick_dus.entry(r.size_key.clone()).or_default() += r.input.spb as f64;
        *pick_cnt.entry(r.size_key.clone()).or_default() += 1;
    }
    for size in size_list(&agg) {
        let a = agg.get_mut(&size).unwrap();
        let ppr = p.pallets_per_row.get(&size).copied().unwrap_or(0);
        let isi = p.dus_per_pallet.get(&size).copied().unwrap_or(0);
        a.alloc_rows = p.alloc_rows(&size);
        let tr = p.total_rows();
        a.row_alloc = if tr > 0 { a.alloc_rows / tr as f64 * 100.0 } else { p.row_alloc_pct.get(&size).copied().unwrap_or(0.0) };
        a.pallets_per_row = ppr;
        a.dus_per_pallet = isi;
        a.capacity_pallet = a.alloc_rows * ppr as f64;
        a.capacity_dus = a.capacity_pallet * isi as f64;
        if ppr > 0 {
            a.used_rows = a.pallets as f64 / ppr as f64;
        }
        s.capacity_pallet += a.capacity_pallet;
        s.capacity_dus += a.capacity_dus;
        if isi > 0 && hp_cnt.get(&size).copied().unwrap_or(0) > 0 {
            s.avg_hp += (hp_dus[&size] / hp_cnt[&size] as f64) / isi as f64;
        }
        if isi > 0 && pick_cnt.get(&size).copied().unwrap_or(0) > 0 {
            s.avg_pickup += ((pick_dus[&size] / pick_cnt[&size] as f64).abs() / isi as f64).ceil();
        }
        if !a.canonical && a.rows > 0 {
            s.other_sizes += 1;
        }
    }
    s.capacity_known = s.capacity_pallet > 0.0;
    s.available = s.capacity_pallet - s.filled as f64;
    s.net = s.avg_hp - s.avg_pickup;
    if !s.capacity_known {
        s.available = 0.0;
        s.occupancy = 0.0;
        s.days = 0.0;
    } else {
        if s.avg_hp > 0.0 {
            s.days = s.available / s.avg_hp;
        }
        if s.capacity_dus > 0.0 {
            s.occupancy = s.dus_total as f64 / s.capacity_dus * 100.0;
        }
    }
    for size in size_list(&agg) {
        if s.filled > 0 {
            let a = agg.get_mut(&size).unwrap();
            a.share_pallet = a.pallets as f64 / s.filled as f64 * 100.0;
        }
        if s.dus_total > 0 {
            let a = agg.get_mut(&size).unwrap();
            a.share_dus = a.dus as f64 / s.dus_total as f64 * 100.0;
        }
        s.sizes.push(agg[&size].clone());
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_normalization() {
        assert_eq!(normalize_size("30.00X30.00"), "30X30");
        assert_eq!(normalize_size("40 x 40"), "40X40");
        assert_eq!(normalize_size("25,5×40"), "25X40");
        assert_eq!(size_of("K ALPHA BLACK 30.00X30.00 (B)", ""), "30X30");
        assert_eq!(size_of("ITEM TANPA UKURAN", "20X40"), "20X40");
    }

    #[test]
    fn brand_codes() {
        let r = RowInput { brand: "ASIA TILE".into(), ..Default::default() };
        assert_eq!(normalize_brand(&r), "A");
        let r = RowInput { brand: "PLATINUM".into(), ..Default::default() };
        assert_eq!(normalize_brand(&r), "P");
        let r = RowInput { item_code: "F1A123".into(), ..Default::default() };
        assert_eq!(normalize_brand(&r), "A");
        let r = RowInput { item_code: "F1P9".into(), ..Default::default() };
        assert_eq!(normalize_brand(&r), "P");
    }

    #[test]
    fn balance_and_totalp() {
        let r = RowInput { saldo_awal: 100, receipt_hp: 50, spb: -10, saldo_akhir: 140, ..Default::default() };
        assert_eq!(balance_identity(&r), 140);
        let p = Params { dus_per_pallet: [("30X30".to_string(), 96)].into_iter().collect(), ..Default::default() };
        assert_eq!(total_p(140, "30X30", &p), 2);
        assert_eq!(total_p(96, "30X30", &p), 1);
        assert_eq!(total_p(0, "30X30", &p), 0);
        assert_eq!(total_p(100, "XX", &p), 0);
    }

    #[test]
    fn compute_mismatch() {
        let p = default_params();
        let rows = vec![RowInput {
            source_row: 1,
            cell: "C1".into(),
            item_name: "A 30X30".into(),
            saldo_awal: 10,
            receipt_hp: 5,
            saldo_akhir: 15,
            ..Default::default()
        }];
        let out = compute(&rows, &p);
        assert_eq!(out.len(), 1);
        assert!(!out[0].mismatch);
        assert_eq!(out[0].size_key, "30X30");
        assert_eq!(out[0].saldo_calc, 15);
    }

    #[test]
    fn period_days_inclusive() {
        assert_eq!(period_days("2026-01-01", "2026-01-01").unwrap(), 1);
        assert_eq!(period_days("2026-01-01", "2026-01-31").unwrap(), 31);
        assert!(period_days("2026-02-01", "2026-01-01").is_err());
        assert!(period_days("bad", "2026-01-01").is_err());
    }

    #[test]
    fn rng_mark_destroy() {
        let p = default_params().mark_rng(RNG_DUS_PER_PALLET, "40X40");
        assert_eq!(p.rng_count(), 1);
        assert!(p.is_rng(RNG_DUS_PER_PALLET, "40X40"));
        let (clean, removed) = p.destroy_rng();
        assert_eq!(removed, 1);
        assert_eq!(clean.dus_per_pallet["40X40"], 0);
        assert_eq!(clean.rng_count(), 0);
    }

    #[test]
    fn validate_cell_size_rows_rules() {
        let mut p = Params::default();
        p.cell_size_rows.insert("C1".into(), [("30X30".to_string(), 10)].into_iter().collect());
        assert!(super::validate_cell_size_rows(&p).is_err()); // total kosong
        p.cell_total_rows.insert("C1".into(), 10);
        assert!(super::validate_cell_size_rows(&p).is_ok());
        p.cell_total_rows.insert("C1".into(), 5);
        assert!(super::validate_cell_size_rows(&p).is_err());
    }

    #[test]
    fn summary_basic() {
        let p = default_params();
        let rows = vec![RowInput {
            cell: "C1".into(),
            item_name: "X 30X30".into(),
            saldo_awal: 96,
            saldo_akhir: 96,
            ..Default::default()
        }];
        let out = compute(&rows, &p);
        let s = compute_summary(&out, &p);
        assert_eq!(s.rows, 1);
        assert_eq!(s.filled, 1);
        assert_eq!(s.dus_total, 96);
        assert!(s.capacity_known);
        assert_eq!(s.total_rows, 164);
    }

    #[test]
    fn scope_cells_keeps_matrix() {
        let mut p = Params::default();
        p.cell_size_rows.insert("C1".into(), [("30X30".to_string(), 10)].into_iter().collect());
        p.cell_size_rows.insert("C2".into(), [("40X40".to_string(), 20)].into_iter().collect());
        p.cell_total_rows.insert("C1".into(), 10);
        p.cell_total_rows.insert("C2".into(), 20);
        let scoped = p.scope_cells(&["C1".to_string()]);
        assert_eq!(scoped.matrix_total(), 10);
        assert_eq!(scoped.total_rows(), 10);
    }

    /// ScopeCells: cell terpilih tak cocok dengan matriks → matriks utuh.
    #[test]
    fn scope_cells_keeps_matrix_when_no_name_matches() {
        let mut p = Params::default();
        p.cell_size_rows.insert("PKF-FG21".into(), [("30X30".to_string(), 100)].into_iter().collect());
        p.cell_total_rows.insert("PKF-FG21".into(), 100);
        let scoped = p.scope_cells(&["CARI-ANOMALI".to_string()]);
        assert_eq!(scoped.matrix_total(), 100, "matriks tidak boleh dibuang");
        assert_eq!(scoped.total_rows(), 100);
    }

    /// FlattenCellProfiles: override per cell menimpa map global per ukuran.
    #[test]
    fn flatten_cell_profiles_overrides_global() {
        let mut p = default_params();
        p.dus_per_pallet.insert("30X30".into(), 108);
        p.pallets_per_row.insert("30X30".into(), 35);
        let mut prof = CellProfile::default();
        prof.dus_per_pallet.insert("30X30".into(), 60);
        prof.pallets_per_row.insert("30X30".into(), 20);
        p.cell_profiles.insert("PKF-FG21".into(), prof);
        let flat = p.flatten_cell_profiles();
        assert_eq!(flat.dus_per_pallet["30X30"], 60);
        assert_eq!(flat.pallets_per_row["30X30"], 20);
        // tanpa profil, angka global tetap.
        let no_prof = p.clone();
        assert_eq!(no_prof.dus_per_pallet["30X30"], 108);
        // kapasitas 30X30 memakai override.
        let rows = compute(
            &[RowInput { cell: "PKF-FG21".into(), item_name: "A 30X30".into(), saldo_akhir: 120, saldo_awal: 120, ..Default::default() }],
            &p,
        );
        let s = compute_summary(&rows, &flat);
        let sz = s.sizes.iter().find(|x| x.size == "30X30").unwrap();
        assert_eq!(sz.dus_per_pallet, 60);
        assert_eq!(sz.pallets_per_row, 20);
        assert!(s.capacity_pallet > 0.0);
    }

    /// RNG: ketiga kind (baris cell, dus/pallet, pallet/baris) terisi & bisa
    /// dihapus lewat provenance key format UI `field:cell|size|kind`.
    #[test]
    fn rng_three_kinds_marked_and_destroyed() {
        // Bentuk param ala UI: baris cell×ukuran, total per cell, dan override
        // per cell lewat kunci `cell|ukuran`.
        let mut p = Params::default();
        p.cell_size_rows.insert("PKF-FG21".into(), [("30X30".to_string(), 40)].into_iter().collect());
        p.cell_total_rows.insert("PKF-FG21".into(), 40);
        p.cell_profiles.insert(
            "PKF-FG21".into(),
            CellProfile {
                dus_per_pallet: [("30X30".to_string(), 108)].into_iter().collect(),
                pallets_per_row: [("30X30".to_string(), 35)].into_iter().collect(),
                ..Default::default()
            },
        );
        p.dus_per_pallet.insert("30X30".into(), 108);
        p.pallets_per_row.insert("30X30".into(), 35);
        // provenance RNG dus/pallet pakai kunci `cell|ukuran` di map global.
        p.dus_per_pallet.insert("PKF-FG21|30X30".into(), 90);
        p.pallets_per_row.insert("PKF-FG21|30X30".into(), 20);
        let p = p
            .mark_rng(RNG_CELL_SIZE_ROWS, "PKF-FG21|30X30")
            .mark_rng(RNG_DUS_PER_PALLET, "PKF-FG21|30X30")
            .mark_rng(RNG_PALLETS_PER_ROW, "PKF-FG21|30X30");
        assert_eq!(p.rng_count(), 3, "ketiga kind provenance RNG harus tercatat");
        assert!(p.is_rng(RNG_CELL_SIZE_ROWS, "PKF-FG21|30X30"));
        assert!(p.is_rng(RNG_DUS_PER_PALLET, "PKF-FG21|30X30"));
        assert!(p.is_rng(RNG_PALLETS_PER_ROW, "PKF-FG21|30X30"));
        let (clean, removed) = p.destroy_rng();
        assert_eq!(removed, 3, "ketiga nilai RNG harus terhapus");
        assert_eq!(clean.cell_size_rows["PKF-FG21"]["30X30"], 0);
        assert_eq!(clean.dus_per_pallet["PKF-FG21|30X30"], 0);
        assert_eq!(clean.pallets_per_row["PKF-FG21|30X30"], 0);
        assert_eq!(clean.rng_count(), 0);
        // nilai manual (bukan RNG) tetap.
        assert_eq!(clean.dus_per_pallet["30X30"], 108);
        assert_eq!(clean.cell_total_rows["PKF-FG21"], 40);
    }

    /// Rekap: 5 ukuran kanonik selalu hadir, urut tetap, Σ pallet == Filled.
    #[test]
    fn recap_lists_all_canonical_sizes_in_order() {
        let p = default_params();
        let rows = compute(
            &[
                RowInput { item_name: "A 30X30".into(), saldo_akhir: 108, saldo_awal: 108, ..Default::default() },
                RowInput { item_name: "B 40X40".into(), saldo_akhir: 96, saldo_awal: 96, ..Default::default() },
                RowInput { item_name: "C UKURAN ANEH 60X120".into(), saldo_akhir: 50, saldo_awal: 50, ..Default::default() },
            ],
            &p,
        );
        let s = compute_summary(&rows, &p);
        let sizes: Vec<String> = s.sizes.iter().map(|x| x.size.clone()).collect();
        assert_eq!(sizes[0], "30X30");
        assert_eq!(sizes[1], "25X40");
        assert_eq!(sizes[2], "40X40");
        assert!(sizes.contains(&"60X120".to_string()));
        let filled: i64 = s.sizes.iter().map(|x| x.pallets).sum();
        assert_eq!(filled, s.filled);
        let dus: i64 = s.sizes.iter().map(|x| x.dus).sum();
        assert_eq!(dus, s.dus_total);
        assert!(s.capacity_pallet > 0.0);
        assert!(s.occupancy > 0.0);
        assert_eq!(s.other_sizes, 1);
    }

    /// Periode: hari dihitung server dari rentang arsip (port PeriodDays).
    #[test]
    fn params_days_from_period() {
        assert_eq!(period_days("2026-01-01", "2026-01-17").unwrap(), 17);
    }
}
