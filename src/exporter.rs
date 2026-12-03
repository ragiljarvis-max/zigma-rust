//! exporter.rs — ekspor .xlsx & .csv (port exporter/exporter.go + exporter/report.go).
//! Tulis workbook memakai rust_xlsxwriter; baca balik (importer/test) memakai calamine.

use std::collections::BTreeMap;

use rust_xlsxwriter::{Format, FormatAlign, Workbook};
use serde::{Deserialize, Serialize};

use crate::calc::{self, Params, RowResult, Summary};

// ── model ekspor ────────────────────────────────────────────────────────────

/// Row satu baris sheet AFTER (port exporter.Row).
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub cell: String,
    pub item_name: String,
    pub brand: String,
    pub lot: String,
    pub size_key: String,
    pub saldo_awal: i64,
    pub hasil_prod: i64,
    pub spb: i64,
    pub tac_in: i64,
    pub tac_out: i64,
    pub saldo_akhir: i64,
    pub total_p: i64,
    pub mismatch: bool,
}

/// BeforeRow satu baris sheet BEFORE (layout v1, 32 kolom).
pub type BeforeRow = crate::importer::Row;

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub archive_name: String,
    pub period: String,
    pub mode: String,
    pub version: String,
    pub before: Vec<BeforeRow>,
}

// ── laporan mutasi stock ────────────────────────────────────────────────────

/// ReportRow satu baris data laporan.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReportRow {
    pub cell: String,
    pub item_name: String,
    pub brand: String,
    pub lot: String,
    pub saldo_awal: i64,
    pub hp: i64,
    pub spb: i64,
    pub tac_in: i64,
    pub tac_out: i64,
    pub saldo_akhir: i64,
}

/// ReportKPI label + nilai (nilai sudah diformat, "-" bila kapasitas belum diisi).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct ReportKpi {
    pub label: String,
    pub value: String,
}

/// ReportBlock satu cell: baris, sub total, KPI cell.
#[derive(Clone, Debug, Default)]
pub struct ReportBlock {
    pub cell: String,
    pub rows: Vec<ReportRow>,
    pub sub: [i64; 6],
    pub kpis: Vec<ReportKpi>,
}

/// ReportData seluruh laporan. PerSheet true → satu sheet per cell + sheet TOTAL.
#[derive(Clone, Debug, Default)]
pub struct ReportData {
    pub title: String,
    pub archive: String,
    pub period: String,
    pub version: String,
    pub blocks: Vec<ReportBlock>,
    pub grand_rows: i64,
    pub per_sheet: bool,
}

const REPORT_HEADER: [&str; 10] = [
    "Cell", "Item Name", "M", "Lot", "S.Awal", "HP", "Spb", "T.in", "T.Out", "S.Akhir",
];

/// PlainRow satu baris data apa adanya (13 kolom, sama dengan tabel Eksplorasi Data).
#[derive(Clone, Debug, Default)]
pub struct PlainRow {
    pub src: i64,
    pub cell: String,
    pub item_name: String,
    pub brand: String,
    pub lot: String,
    pub size: String,
    pub saldo_awal: i64,
    pub hp: i64,
    pub spb: i64,
    pub tac_in: i64,
    pub tac_out: i64,
    pub saldo_akhir: i64,
    pub total_p: i64,
}

/// PlainData seluruh baris laporan tanpa blok/KPI. PerSheet → satu sheet per cell.
#[derive(Clone, Debug, Default)]
pub struct PlainData {
    pub archive: String,
    pub period: String,
    pub version: String,
    pub rows: Vec<PlainRow>,
    pub per_sheet: bool,
}

const PLAIN_HEADER: [&str; 13] = [
    "Src", "Cell", "Item Name", "M", "Lot", "Ukuran", "S.Awal", "HP", "Spb", "T.in", "T.Out",
    "S.Akhir", "Total P",
];

// ── helper nama sheet ───────────────────────────────────────────────────────

/// sheet_name: nama sheet aman Excel — buang karakter terlarang, cap 31 rune,
/// buang apostrof tepi, unik (case-insensitive, pakai `used` untuk mendaftar).
pub fn sheet_name(base: &str, used: &mut BTreeMap<String, bool>) -> String {
    let banned = [':', '\\', '/', '?', '*', '[', ']'];
    let s: String = base
        .trim()
        .chars()
        .map(|c| if c == ' ' { '_' } else { c })
        .filter(|c| !banned.contains(c))
        .collect();
    let s = s.trim_matches('\'');
    let s = if s.is_empty() { "SHEET" } else { s };
    let r: Vec<char> = s.chars().take(31).collect();
    let name: String = r.iter().collect();
    let low = name.to_lowercase();
    if !used.get(&low).copied().unwrap_or(false) {
        used.insert(low, true);
        return name;
    }
    let mut n = 2;
    loop {
        let suf = format!("-{n}");
        let keep = std::cmp::min(31 - suf.chars().count(), r.len());
        let head: String = r[..keep].iter().collect();
        let cand = format!("{}{}", head.trim_end_matches('\''), suf);
        if !used.contains_key(&cand.to_lowercase()) {
            used.insert(cand.to_lowercase(), true);
            return cand;
        }
        n += 1;
    }
}

// ── format & util penulisan ─────────────────────────────────────────────────

#[derive(Clone)]
struct Styles {
    bold: Format,
    center: Format,
    shade: Format,
    num: Format,
    num_bold: Format,
}

fn new_styles() -> Styles {
    let bold = Format::new().set_bold();
    let center = Format::new().set_bold().set_align(FormatAlign::Center);
    let shade = Format::new().set_bold().set_background_color("#EEEEEE");
    let num = Format::new().set_num_format("#,##0").set_align(FormatAlign::Right);
    let num_bold = Format::new().set_bold().set_num_format("#,##0").set_background_color("#EEEEEE");
    Styles { bold, center, shade, num, num_bold }
}

/// set: tulis satu sel (string/angka) dengan format opsional.
fn set_cell(ws: &mut rust_xlsxwriter::Worksheet, col: u16, row: u32, v: &str, fmt: Option<&Format>) {
    if let Some(f) = fmt {
        let _ = ws.write_string_with_format(row, col, v, f);
    } else {
        let _ = ws.write_string(row, col, v);
    }
}

fn set_num(ws: &mut rust_xlsxwriter::Worksheet, col: u16, row: u32, v: i64, fmt: Option<&Format>) {
    if let Some(f) = fmt {
        let _ = ws.write_number_with_format(row, col, v as f64, f);
    } else {
        let _ = ws.write_number(row, col, v as f64);
    }
}

fn set_widths(ws: &mut rust_xlsxwriter::Worksheet, widths: &[(u16, f64)]) {
    for (col, w) in widths {
        let _ = ws.set_column_width(*col, *w);
    }
}

// ── LAPORAN berhias ─────────────────────────────────────────────────────────

/// write_report_block: satu blok cell (judul + header kolom + baris + Sub Total +
/// KPI) di sheet mulai dari row; kembalikan row berikutnya.
fn write_report_block(ws: &mut rust_xlsxwriter::Worksheet, row: u32, b: &ReportBlock, st: &Styles) -> u32 {
    let mut row = row;
    set_cell(ws, 0, row, &format!("CELL: {}", b.cell), Some(&st.bold));
    row += 1;
    for (i, h) in REPORT_HEADER.iter().enumerate() {
        set_cell(ws, i as u16, row, *h, Some(&st.center));
    }
    row += 1;
    for r in &b.rows {
        set_cell(ws, 0, row, &r.cell, None);
        set_cell(ws, 1, row, &r.item_name, None);
        set_cell(ws, 2, row, &r.brand, None);
        set_cell(ws, 3, row, &r.lot, None);
        set_num(ws, 4, row, r.saldo_awal, None);
        set_num(ws, 5, row, r.hp, None);
        set_num(ws, 6, row, r.spb, None);
        set_num(ws, 7, row, r.tac_in, None);
        set_num(ws, 8, row, r.tac_out, None);
        set_num(ws, 9, row, r.saldo_akhir, None);
        row += 1;
    }
    set_cell(ws, 0, row, "Sub Total", Some(&st.bold));
    for (i, v) in b.sub.iter().enumerate() {
        set_num(ws, 4 + i as u16, row, *v, Some(&st.bold));
    }
    row += 1;
    for k in &b.kpis {
        set_cell(ws, 1, row, &k.label, None);
        set_cell(ws, 4, row, &k.value, None);
        row += 1;
    }
    row + 1 // baris kosong pemisah blok
}

fn report_widths(ws: &mut rust_xlsxwriter::Worksheet) {
    set_widths(ws, &[(0, 12.0), (1, 38.0), (2, 6.0), (3, 14.0), (4, 11.0), (5, 11.0), (6, 11.0), (7, 11.0), (8, 11.0), (9, 11.0)]);
    ws.set_portrait();
    ws.set_print_fit_to_pages(1, 0);
    ws.set_screen_gridlines(false);
}

/// build_report: workbook LAPORAN. PerSheet → satu sheet per cell + sheet TOTAL.
pub fn build_report(d: &ReportData) -> anyhow::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let st = new_styles();

    if d.per_sheet && !d.blocks.is_empty() {
        let mut used = BTreeMap::new();
        for b in &d.blocks {
            let name = sheet_name(&b.cell, &mut used);
            let ws = wb.add_worksheet().set_name(&name)?;
            write_report_block(ws, 0, b, &st);
            report_widths(ws);
        }
        let total = sheet_name("TOTAL", &mut used);
        let ws = wb.add_worksheet().set_name(&total)?;
        let mut row = 0u32;
        set_cell(ws, 0, row, "GRAND TOTAL", Some(&st.bold));
        row += 1;
        set_cell(ws, 0, row, &format!("Arsip: {}    Periode: {}", d.archive, d.period), None);
        row += 1;
        set_cell(ws, 0, row, "Total Baris", Some(&st.bold));
        set_num(ws, 4, row, d.grand_rows, Some(&st.shade));
        report_widths(ws);
        return Ok(wb.save_to_buffer()?);
    }

    let ws = wb.add_worksheet().set_name("LAPORAN")?;
    let mut row = 0u32;
    let title = if d.title.is_empty() { "LAPORAN MUTASI STOCK PER CELL" } else { &d.title };
    set_cell(ws, 0, row, title, Some(&st.bold));
    row += 1;
    set_cell(ws, 0, row, &format!("Arsip: {}    Periode: {}", d.archive, d.period), None);
    row += 1;
    if !d.version.is_empty() {
        set_cell(ws, 0, row, &format!("ZIGMA-go v{}", d.version), None);
        row += 1;
    }
    row += 1;
    for b in &d.blocks {
        row = write_report_block(ws, row, b, &st);
    }
    set_cell(ws, 0, row, "GRAND TOTAL", Some(&st.bold));
    set_cell(ws, 1, row, "Total Baris", Some(&st.bold));
    set_num(ws, 4, row, d.grand_rows, Some(&st.shade));
    report_widths(ws);
    let _ = ws.set_freeze_panes(1, 0);
    Ok(wb.save_to_buffer()?)
}

/// write_plain_rows: 13 kolom + header bold + freeze + autofilter di sheet.
fn write_plain_rows(ws: &mut rust_xlsxwriter::Worksheet, rows: &[PlainRow], st: &Styles) {
    for (i, h) in PLAIN_HEADER.iter().enumerate() {
        let _ = ws.write_string_with_format(0, i as u16, *h, &st.bold);
    }
    for (r, row) in rows.iter().enumerate() {
        let rr = r as u32 + 1;
        let _ = ws.write_number(rr, 0, row.src as f64);
        set_cell(ws, 1, rr, &row.cell, None);
        set_cell(ws, 2, rr, &row.item_name, None);
        set_cell(ws, 3, rr, &row.brand, None);
        set_cell(ws, 4, rr, &row.lot, None);
        set_cell(ws, 5, rr, &row.size, None);
        set_num(ws, 6, rr, row.saldo_awal, Some(&st.num));
        set_num(ws, 7, rr, row.hp, Some(&st.num));
        set_num(ws, 8, rr, row.spb, Some(&st.num));
        set_num(ws, 9, rr, row.tac_in, Some(&st.num));
        set_num(ws, 10, rr, row.tac_out, Some(&st.num));
        set_num(ws, 11, rr, row.saldo_akhir, Some(&st.num));
        set_num(ws, 12, rr, row.total_p, Some(&st.num));
    }
    let last_col = (PLAIN_HEADER.len() - 1) as u16;
    let last_row = rows.len() as u32; // baris terakhir data (header = 0)
    if last_row >= 1 {
        let _ = ws.autofilter(0, 0, last_row, last_col);
    }
    let _ = ws.set_freeze_panes(1, 0);
    set_widths(ws, &[(0, 12.0), (1, 12.0), (2, 38.0), (3, 12.0), (4, 12.0), (5, 12.0)]);
    ws.set_landscape();
    ws.set_print_fit_to_pages(1, 0);
}

/// build_report_plain: workbook plain — satu sheet DATA, atau satu sheet per cell.
pub fn build_report_plain(d: &PlainData) -> anyhow::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let bold = Format::new().set_bold();
    let num = Format::new().set_num_format("#,##0").set_align(FormatAlign::Right);
    let st = Styles { num, ..new_styles() };
    let _ = bold;

    if d.per_sheet && !d.rows.is_empty() {
        let mut by_cell: BTreeMap<String, Vec<PlainRow>> = BTreeMap::new();
        let mut order: Vec<String> = Vec::new();
        for r in &d.rows {
            if !by_cell.contains_key(&r.cell) {
                order.push(r.cell.clone());
            }
            by_cell.entry(r.cell.clone()).or_default().push(r.clone());
        }
        let mut used = BTreeMap::new();
        for cell in &order {
            let name = sheet_name(cell, &mut used);
            let ws = wb.add_worksheet().set_name(&name)?;
            write_plain_rows(ws, &by_cell[cell], &st);
        }
        return Ok(wb.save_to_buffer()?);
    }

    let ws = wb.add_worksheet().set_name("DATA")?;
    write_plain_rows(ws, &d.rows, &st);
    Ok(wb.save_to_buffer()?)
}

// ── ekspor BEFORE/AFTER ─────────────────────────────────────────────────────

const BEFORE_HEADER: [&str; 32] = [
    "Io Id", "Nama Unit", "Nama Cell", "Io Value", "Sub Io Id", "At Id",
    "Item Code", "Item Name", "Tag No", "M", "T", "Ukuran", "Lot Number",
    "Saldo Awal", "Receipt Hasil Produksi", "Inter Org In", "Inter Org Out", "Issuing",
    "Hasil Produksi", "Koreksi Hasil Produksi", "Pemakaian Produksi",
    "Koreksi Pemakaian Produksi", "Transfer Hasil Produksi", "Bpb", "Bpr", "Adjustment",
    "Spb", "Tac In", "Tac Out", "Ship Confirm", "Other", "Saldo Akhir",
];

fn group_by_cell(rows: &[Row]) -> BTreeMap<String, Vec<Row>> {
    let mut groups: BTreeMap<String, Vec<Row>> = BTreeMap::new();
    for r in rows {
        groups.entry(r.cell.clone()).or_default().push(r.clone());
    }
    groups
}

/// write_after_sheet: sheet hasil perhitungan (kolom Nama Cell paling kiri).
fn write_after_sheet(ws: &mut rust_xlsxwriter::Worksheet, rows: &[Row], p: &Params) {
    let header = [
        "Nama Cell", "Item Name", "M", "Lot", "Saldo Awal", "Hasil Produksi", "Spb",
        "Tac In", "Tac Out", "Saldo Akhir", "Total P",
    ];
    for (i, h) in header.iter().enumerate() {
        let _ = ws.write_string(0, i as u16, *h);
    }
    let mut last_row = 1u32;
    for (i, r) in rows.iter().enumerate() {
        let rr = i as u32 + 1;
        last_row = rr;
        set_cell(ws, 0, rr, &r.cell, None);
        set_cell(ws, 1, rr, &r.item_name, None);
        set_cell(ws, 2, rr, &r.brand, None);
        set_cell(ws, 3, rr, &r.lot, None);
        set_num(ws, 4, rr, r.saldo_awal, None);
        set_num(ws, 5, rr, r.hasil_prod, None);
        set_num(ws, 6, rr, r.spb, None);
        set_num(ws, 7, rr, r.tac_in, None);
        set_num(ws, 8, rr, r.tac_out, None);
        set_num(ws, 9, rr, r.saldo_akhir, None);
        let mut isi = p.dus_per_pallet.get(&r.size_key).copied().unwrap_or(0);
        if isi <= 0 {
            isi = 1;
        }
        let _ = ws.write_formula(rr, 10, format!("ROUNDUP(J{}/{},0)", rr + 1, isi).as_str());
    }
    let total_row = last_row + 1;
    set_cell(ws, 0, total_row, "TOTAL", None);
    for (k, col) in ["E", "F", "G", "H", "I", "J", "K"].iter().enumerate() {
        let _ = ws.write_formula(total_row, (4 + k) as u16, format!("SUM({col}2:{col}{})", last_row + 1).as_str());
    }
    set_widths(ws, &[(0, 22.0), (1, 34.0), (2, 8.0), (3, 8.0)]);
    set_widths(ws, &[(4, 14.0), (5, 14.0), (6, 14.0), (7, 14.0), (8, 14.0), (9, 14.0), (10, 14.0)]);
    let _ = ws.autofilter(0, 0, last_row, 10);
    let _ = ws.set_freeze_panes(1, 2);
}

fn write_before_sheet(ws: &mut rust_xlsxwriter::Worksheet, rows: &[BeforeRow]) {
    for (i, h) in BEFORE_HEADER.iter().enumerate() {
        let _ = ws.write_string(0, i as u16, *h);
    }
    for (i, r) in rows.iter().enumerate() {
        let rr = i as u32 + 1;
        let strs = [
            (0, &r.io_id), (1, &r.unit), (2, &r.cell), (3, &r.io_value), (4, &r.sub_io_id),
            (5, &r.at_id), (6, &r.item_code), (7, &r.item_name), (8, &r.tag_no), (9, &r.brand),
            (10, &r.tile_type), (11, &r.size_raw), (12, &r.lot),
        ];
        for (c, v) in strs {
            set_cell(ws, c, rr, v, None);
        }
        let nums = [
            (13, r.saldo_awal), (14, r.receipt_hp), (15, r.inter_org_in), (16, r.inter_org_out),
            (17, r.issuing), (18, r.hasil_produksi), (19, r.koreksi_hp), (20, r.pemakaian),
            (21, r.koreksi_pemakaian), (22, r.transfer_hp), (23, r.bpb), (24, r.bpr),
            (25, r.adjustment), (26, r.spb), (27, r.tac_in), (28, r.tac_out),
            (29, r.ship_confirm), (30, r.other), (31, r.saldo_akhir_file),
        ];
        for (c, v) in nums {
            set_num(ws, c, rr, v, None);
        }
    }
}

fn write_parameter(ws: &mut rust_xlsxwriter::Worksheet, p: &Params) {
    let header = ["Ukuran", "Dus/Pallet", "Pallet/Baris", "Alokasi %", "Total Baris"];
    for (i, h) in header.iter().enumerate() {
        let _ = ws.write_string(0, i as u16, *h);
    }
    let total = p.total_rows() as f64;
    for (row, size) in calc::SIZE_ORDER.iter().enumerate() {
        let rr = row as u32 + 1;
        let mut alloc = p.row_alloc_pct.get(*size).copied().unwrap_or(0.0);
        if total > 0.0 {
            alloc = p.alloc_rows(size) / total * 100.0;
        }
        set_cell(ws, 0, rr, *size, None);
        set_num(ws, 1, rr, p.dus_per_pallet.get(*size).copied().unwrap_or(0), None);
        set_num(ws, 2, rr, p.pallets_per_row.get(*size).copied().unwrap_or(0), None);
        let _ = ws.write_number(rr, 3, alloc);
    }
    set_num(ws, 4, 1, p.total_rows(), None);
    set_cell(ws, 0, 7, "CATATAN", None);
    set_cell(ws, 1, 7, "Ubah nilai di blok ini; Total P di sheet AFTER ikut berubah setelah recalc.", None);
}

fn write_summary(ws: &mut rust_xlsxwriter::Worksheet, s: &Summary) {
    let kpis: [(&str, f64); 8] = [
        ("Total Kapasitas (Pallet)", s.capacity_pallet),
        ("Terisi (Pallet)", s.filled as f64),
        ("Rata - Rata HP (Pallet)", s.avg_hp),
        ("Rata - Rata Pengambilan (P)", s.avg_pickup),
        ("Kapasitas Tersedia (P)", s.available),
        ("Estimasi Penuh (Hari)", s.days),
        ("Pemasukan Bersih (P)", s.net),
        ("Total Baris", s.total_rows as f64),
    ];
    for (i, (label, val)) in kpis.iter().enumerate() {
        let rr = i as u32 + 1;
        let _ = ws.write_string(rr, 0, *label);
        let _ = ws.write_number(rr, 1, *val);
    }
    let heads = ["Ukuran", "Pallet", "Dus", "Share Pallet %", "Kapasitas Pallet"];
    for (i, h) in heads.iter().enumerate() {
        let _ = ws.write_string(0, (3 + i) as u16, *h);
    }
    for (i, sr) in s.sizes.iter().enumerate() {
        let rr = i as u32 + 1;
        set_cell(ws, 3, rr, &sr.size, None);
        set_num(ws, 4, rr, sr.pallets, None);
        set_num(ws, 5, rr, sr.dus, None);
        let _ = ws.write_number(rr, 6, sr.share_pallet);
        set_num(ws, 7, rr, sr.capacity_pallet as i64, None);
    }
}

fn write_quality(ws: &mut rust_xlsxwriter::Worksheet, rows: &[Row]) {
    let heads = ["Cell", "Item Name", "Lot", "Saldo Akhir (file/hitungan)"];
    for (i, h) in heads.iter().enumerate() {
        let _ = ws.write_string(0, i as u16, *h);
    }
    let mut r = 1u32;
    for row in rows {
        if !row.mismatch {
            continue;
        }
        set_cell(ws, 0, r, &row.cell, None);
        set_cell(ws, 1, r, &row.item_name, None);
        set_cell(ws, 2, r, &row.lot, None);
        set_num(ws, 3, r, row.saldo_akhir, None);
        r += 1;
    }
    if r == 1 {
        set_cell(ws, 0, 1, "Tidak ada baris bermasalah.", None);
    }
}

/// build: workbook BEFORE/AFTER + PARAMETER + RINGKASAN + KUALITAS.
pub fn build(rows: &[Row], p: &Params, s: &Summary, opt: &Options) -> anyhow::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let per_cell = opt.mode.eq_ignore_ascii_case("per-cell");

    if per_cell {
        // Urutan sheet AFTER_* mengikuti urutan cell; buat dulu semua sheet,
        // lalu isi satu per satu (batasan borrow: satu &mut Worksheet aktif).
        let groups = group_by_cell(rows);
        let mut names: Vec<(String, Vec<Row>)> = Vec::new();
        for (cell, grows) in &groups {
            let name = sheet_name(&format!("AFTER_{}", cell.replace(' ', "_")), &mut BTreeMap::new());
            names.push((name, grows.clone()));
        }
        for (name, _) in &names {
            wb.add_worksheet().set_name(name)?;
        }
        for (name, grows) in &names {
            write_after_sheet(wb.worksheet_from_name(name)?, grows, p);
        }
    } else {
        let ws = wb.add_worksheet().set_name("AFTER")?;
        write_after_sheet(ws, rows, p);
    }

    if !opt.before.is_empty() {
        let ws = wb.add_worksheet().set_name("BEFORE")?;
        write_before_sheet(ws, &opt.before);
    }

    write_parameter(wb.add_worksheet().set_name("PARAMETER")?, p);
    write_summary(wb.add_worksheet().set_name("RINGKASAN")?, s);
    write_quality(wb.add_worksheet().set_name("KUALITAS")?, rows);

    Ok(wb.save_to_buffer()?)
}

// ── CSV ─────────────────────────────────────────────────────────────────────

/// csv: baris AFTER dalam format CSV (port exporter.CSV).
pub fn csv(rows: &[Row]) -> String {
    let mut b = String::new();
    b.push_str("Cell,Item Name,M,Lot,Saldo Awal,Hasil Produksi,Spb,Tac In,Tac Out,Saldo Akhir,Total P\n");
    for r in rows {
        b.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{}\n",
            csv_safe(&r.cell),
            csv_safe(&r.item_name),
            csv_safe(&r.brand),
            csv_safe(&r.lot),
            r.saldo_awal,
            r.hasil_prod,
            r.spb,
            r.tac_in,
            r.tac_out,
            r.saldo_akhir,
            r.total_p
        ));
    }
    b
}

fn csv_safe(s: &str) -> String {
    if s.is_empty() {
        return s.to_string();
    }
    let first = s.as_bytes()[0];
    if matches!(first, b'=' | b'+' | b'-' | b'@') {
        return format!("'{s}");
    }
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        return format!("\"{}\"", s.replace('"', "\"\""));
    }
    s.to_string()
}

/// group_key: kunci pengelompokan baris untuk sheet grafik.
pub fn group_key(c: &RowResult, group: &str) -> String {
    match group {
        "size" => c.size_key.clone(),
        "brand" => {
            if c.brand_code.is_empty() {
                "(?)".into()
            } else {
                c.brand_code.clone()
            }
        }
        _ => c.input.cell.clone(),
    }
}

/// metric_value: nilai metrik (pallet/dus/rows).
pub fn metric_value(metric: &str, pallet: i64, dus: i64, rows: i64) -> f64 {
    match metric {
        "dus" => dus as f64,
        "rows" => rows as f64,
        _ => pallet as f64,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::RowInput;

    fn sample_rows() -> Vec<Row> {
        vec![
            Row { cell: "C1".into(), item_name: "Item A".into(), brand: "A".into(), lot: "L1".into(), size_key: "30X30".into(), saldo_awal: 10, hasil_prod: 5, spb: 1, tac_in: 2, tac_out: 3, saldo_akhir: 13, total_p: 1, mismatch: false },
            Row { cell: "C2".into(), item_name: "=Item;B\"".into(), brand: "P".into(), lot: "L2".into(), size_key: "40X40".into(), saldo_awal: 0, hasil_prod: 0, spb: 0, tac_in: 0, tac_out: 0, saldo_akhir: 96, total_p: 1, mismatch: true },
        ]
    }

    #[test]
    fn csv_format_and_injection_guard() {
        let out = csv(&sample_rows());
        let mut lines = out.lines();
        assert_eq!(lines.next().unwrap(), "Cell,Item Name,M,Lot,Saldo Awal,Hasil Produksi,Spb,Tac In,Tac Out,Saldo Akhir,Total P");
        assert_eq!(lines.next().unwrap(), "C1,Item A,A,L1,10,5,1,2,3,13,1");
        // sel berawalan '=' di-prefix apostrof (koma di dalam kutip tidak di-escape).
        assert_eq!(lines.next().unwrap(), "C2,'=Item;B\",P,L2,0,0,0,0,0,96,1");
        assert_eq!(lines.next(), None);
    }

    #[test]
    fn csv_safe_rules() {
        assert_eq!(csv_safe("+cmd"), "'+cmd");
        assert_eq!(csv_safe("a,b"), "\"a,b\"");
        assert_eq!(csv_safe("plain"), "plain");
    }

    #[test]
    fn build_export_workbook_has_expected_sheets() {
        let rows = sample_rows();
        let p = calc::default_params();
        let s = calc::compute_summary(&[RowResult { input: RowInput { source_row: 1, cell: "C1".into(), item_name: "Item A".into(), ..Default::default() }, size_key: "30X30".into(), saldo_calc: 13, total_p: 1, ..Default::default() }], &p);
        let before = vec![BeforeRow { source_row: 1, cell: "C1".into(), item_name: "Item A".into(), saldo_akhir_file: 13, ..Default::default() }];
        let bytes = build(&rows, &p, &s, &Options { archive_name: "Uji".into(), mode: "combined".into(), version: "2.0.0".into(), before, ..Default::default() }).unwrap();
        let sheets = read_sheet_names(&bytes);
        for want in ["AFTER", "BEFORE", "PARAMETER", "RINGKASAN", "KUALITAS"] {
            assert!(sheets.contains(&want.to_string()), "sheet {want} hilang: {sheets:?}");
        }
        // AFTER: header + 2 baris + TOTAL.
        let grid = read_sheet(&bytes, "AFTER");
        assert_eq!(grid[0][0], "Nama Cell");
        assert_eq!(grid[1][0], "C1");
        assert_eq!(grid[2][9], "96");
        assert_eq!(grid[3][0], "TOTAL");
        // KUALITAS memuat baris mismatch.
        let q = read_sheet(&bytes, "KUALITAS");
        assert_eq!(q[1][0], "C2");
    }

    #[test]
    fn build_report_workbook_blocks_and_grand_total() {
        let d = ReportData {
            title: "LAPORAN MUTASI STOCK PER CELL".into(),
            archive: "Uji".into(),
            period: "2026-01-01 s/d 2026-01-17".into(),
            version: "2.0.0".into(),
            blocks: vec![ReportBlock {
                cell: "C1".into(),
                rows: vec![ReportRow { cell: "C1".into(), item_name: "Item A".into(), brand: "A".into(), lot: "L1".into(), saldo_awal: 10, hp: 5, spb: 1, tac_in: 2, tac_out: 3, saldo_akhir: 13 }],
                sub: [10, 5, 1, 2, 3, 13],
                kpis: vec![ReportKpi { label: "Total Baris".into(), value: "1".into() }],
            }],
            grand_rows: 1,
            per_sheet: false,
        };
        let bytes = build_report(&d).unwrap();
        let names = read_sheet_names(&bytes);
        assert_eq!(names, vec!["LAPORAN".to_string()]);
        let grid = read_sheet(&bytes, "LAPORAN");
        assert_eq!(grid[0][0], "LAPORAN MUTASI STOCK PER CELL");
        let flat: Vec<String> = grid.iter().flatten().cloned().collect();
        assert!(flat.iter().any(|c| c == "CELL: C1"));
        assert!(flat.iter().any(|c| c == "Sub Total"));
        assert!(flat.iter().any(|c| c == "GRAND TOTAL"));
        assert!(flat.iter().any(|c| c == "13"));
    }

    #[test]
    fn build_report_per_sheet_creates_sheet_per_cell() {
        let d = ReportData {
            archive: "Uji".into(),
            blocks: vec![
                ReportBlock { cell: "C1".into(), rows: vec![ReportRow { cell: "C1".into(), item_name: "A".into(), saldo_akhir: 13, ..Default::default() }], ..Default::default() },
                ReportBlock { cell: "C 2".into(), rows: vec![ReportRow { cell: "C 2".into(), item_name: "B".into(), saldo_akhir: 7, ..Default::default() }], ..Default::default() },
            ],
            grand_rows: 2,
            per_sheet: true,
            ..Default::default()
        };
        let bytes = build_report(&d).unwrap();
        let names = read_sheet_names(&bytes);
        assert!(names.contains(&"C1".to_string()) && names.contains(&"C_2".to_string()) && names.contains(&"TOTAL".to_string()));
    }

    #[test]
    fn build_report_plain_roundtrip_13_columns() {
        let d = PlainData {
            archive: "Uji".into(),
            rows: vec![PlainRow { src: 3, cell: "C1".into(), item_name: "Item A".into(), brand: "A".into(), lot: "L1".into(), size: "30X30".into(), saldo_awal: 10, hp: 5, spb: 1, tac_in: 2, tac_out: 3, saldo_akhir: 13, total_p: 1 }],
            ..Default::default()
        };
        let bytes = build_report_plain(&d).unwrap();
        assert_eq!(read_sheet_names(&bytes), vec!["DATA".to_string()]);
        let grid = read_sheet(&bytes, "DATA");
        assert_eq!(grid[0].len(), 13);
        assert_eq!(grid[0][2], "Item Name");
        assert_eq!(grid[1][0], "3");
        assert_eq!(grid[1][2], "Item A");
        assert_eq!(grid[1][12], "1");
    }

    #[test]
    fn sheet_name_bans_and_dedupes() {
        let mut used = BTreeMap::new();
        assert_eq!(sheet_name("A/B:C*D?E[F]", &mut used), "ABCDEF");
        let mut used2 = BTreeMap::new();
        assert_eq!(sheet_name("a\\b c", &mut used2), "ab_c");
        assert_eq!(sheet_name("", &mut used), "SHEET");
        assert_eq!(sheet_name("same", &mut used), "same");
        assert_eq!(sheet_name("SAME", &mut used), "SAME-2");
        let long = "x".repeat(40);
        assert_eq!(sheet_name(&long, &mut used).chars().count(), 31);
    }

    // ── helper baca balik pakai calamine (roundtrip) ──
    fn open_book(bytes: &[u8]) -> calamine::Xlsx<std::io::Cursor<&[u8]>> {
        calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(std::io::Cursor::new(bytes)).unwrap()
    }

    fn read_sheet_names(bytes: &[u8]) -> Vec<String> {
        let mut book = open_book(bytes);
        calamine::Reader::sheet_names(&book)
    }

    pub(crate) fn read_sheet(bytes: &[u8], name: &str) -> Vec<Vec<String>> {
        let mut book = open_book(bytes);
        let range = calamine::Reader::worksheet_range(&mut book, name).unwrap();
        range
            .rows()
            .map(|row| {
                row.iter()
                    .map(|c| match c {
                        calamine::Data::Empty => String::new(),
                        calamine::Data::String(s) => s.clone(),
                        calamine::Data::Int(i) => i.to_string(),
                        calamine::Data::Float(f) => {
                            let f = *f;
                            if f.fract() == 0.0 {
                                format!("{}", f as i64)
                            } else {
                                format!("{f}")
                            }
                        }
                        calamine::Data::Bool(b) => b.to_string(),
                        _ => String::new(),
                    })
                    .collect()
            })
            .collect()
    }
}
