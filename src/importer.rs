//! importer.rs — pembaca file Excel/CSV + normalisasi ke LayoutV1
//! (port importer/layout.go, importer.go, xlsx.go, csv.go).
//!
//! Semantik dijaga persis Go: deteksi header otomatis (baris non-kosong
//! pertama), wajib sheet `BEFORE` (atau sheet ber-header layout v1), larang
//! kolom kaku (header wajib memuat 32 kolom layout), toleran karakter sampah
//! (spasi/whitespace dibersihkan, angka dengan pemisah ribuan diparse), dan
//! baris kosong / baris `Total` dibuang.

use crate::calc::RowInput;
use calamine::Reader;
use serde::{Deserialize, Serialize};

/// Layout: nama + daftar kolom berurutan (header wajib sama persis).
pub struct Layout {
    pub name: &'static str,
    pub columns: &'static [&'static str],
}

/// LayoutV1: 32 kolom, urutan wajib (port importer.LayoutV1).
pub const LAYOUT_V1: Layout = Layout {
    name: "v1",
    columns: &[
        "Io Id",
        "Nama Unit",
        "Nama Cell",
        "Io Value",
        "Sub Io Id",
        "At Id",
        "Item Code",
        "Item Name",
        "Tag No",
        "M",
        "T",
        "Ukuran",
        "Lot Number",
        "Saldo Awal",
        "Receipt Hasil Produksi",
        "Inter Org In",
        "Inter Org Out",
        "Issuing",
        "Hasil Produksi",
        "Koreksi Hasil Produksi",
        "Pemakaian Produksi",
        "Koreksi Pemakaian Produksi",
        "Transfer Hasil Produksi",
        "Bpb",
        "Bpr",
        "Adjustment",
        "Spb",
        "Tac In",
        "Tac Out",
        "Ship Confirm",
        "Other",
        "Saldo Akhir",
    ],
};

/// Row: satu baris hasil baca file (port importer.Row).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Row {
    #[serde(rename = "SourceRow")]
    pub source_row: i64,
    #[serde(rename = "IoID")]
    pub io_id: String,
    #[serde(rename = "Unit")]
    pub unit: String,
    #[serde(rename = "Cell")]
    pub cell: String,
    #[serde(rename = "IoValue")]
    pub io_value: String,
    #[serde(rename = "SubIoID")]
    pub sub_io_id: String,
    #[serde(rename = "AtID")]
    pub at_id: String,
    #[serde(rename = "ItemCode")]
    pub item_code: String,
    #[serde(rename = "ItemName")]
    pub item_name: String,
    #[serde(rename = "TagNo")]
    pub tag_no: String,
    #[serde(rename = "Brand")]
    pub brand: String,
    #[serde(rename = "TileType")]
    pub tile_type: String,
    #[serde(rename = "SizeRaw")]
    pub size_raw: String,
    #[serde(rename = "Lot")]
    pub lot: String,
    #[serde(rename = "SaldoAwal")]
    pub saldo_awal: i64,
    #[serde(rename = "ReceiptHP")]
    pub receipt_hp: i64,
    #[serde(rename = "InterOrgIn")]
    pub inter_org_in: i64,
    #[serde(rename = "InterOrgOut")]
    pub inter_org_out: i64,
    #[serde(rename = "Issuing")]
    pub issuing: i64,
    #[serde(rename = "HasilProduksi")]
    pub hasil_produksi: i64,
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
    #[serde(rename = "Bpr")]
    pub bpr: i64,
    #[serde(rename = "Adjustment")]
    pub adjustment: i64,
    #[serde(rename = "Spb")]
    pub spb: i64,
    #[serde(rename = "TacIn")]
    pub tac_in: i64,
    #[serde(rename = "TacOut")]
    pub tac_out: i64,
    #[serde(rename = "ShipConfirm")]
    pub ship_confirm: i64,
    #[serde(rename = "Other")]
    pub other: i64,
    #[serde(rename = "SaldoAkhirFile")]
    pub saldo_akhir_file: i64,
}

/// Workbook: hasil pembacaan satu file (port importer.Workbook).
#[derive(Clone, Debug, Default)]
pub struct Workbook {
    pub file: String,
    pub format: String,
    pub sheet: String,
    pub layout: String,
    pub header: Vec<String>,
    pub rows: Vec<Row>,
    pub discarded: i64,
    pub sheets: Vec<String>,
    pub delimiter: String,
}

/// SheetData: nama sheet + baris sel teks (port importer.sheetData).
#[derive(Clone, Debug, Default)]
pub struct SheetData {
    pub name: String,
    pub rows: Vec<Vec<String>>,
}

/// normalize: kecilkan huruf + rapikan spasi (port importer.normalize).
pub fn normalize(s: &str) -> String {
    s.split_whitespace()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ")
}

/// headerMatches: header sama persis (peka urutan, tak peka huruf besar).
pub fn header_matches(header: &[String], layout: &Layout) -> bool {
    if header.len() != layout.columns.len() {
        return false;
    }
    for (i, col) in layout.columns.iter().enumerate() {
        if normalize(&header[i]) != normalize(col) {
            return false;
        }
    }
    true
}

/// headerDiff: kolom hilang + ekstra + apakah urutannya benar.
pub fn header_diff(header: &[String], layout: &Layout) -> (Vec<String>, Vec<String>, bool) {
    let set: std::collections::HashSet<String> = layout.columns.iter().map(|c| normalize(c)).collect();
    let got: std::collections::HashSet<String> = header.iter().map(|c| normalize(c)).collect();
    let missing: Vec<String> = layout
        .columns
        .iter()
        .filter(|c| !got.contains(&normalize(c)))
        .map(|c| c.to_string())
        .collect();
    let extra: Vec<String> = header
        .iter()
        .filter(|c| !set.contains(&normalize(c)))
        .cloned()
        .collect();
    if missing.is_empty() && extra.is_empty() && header.len() == layout.columns.len() {
        for (i, col) in layout.columns.iter().enumerate() {
            if normalize(&header[i]) != normalize(col) {
                return (missing, extra, false);
            }
        }
        return (missing, extra, true);
    }
    (missing, extra, false)
}

/// to_inputs: ubah baris importer jadi masukan kalkulasi (port toInputs).
pub fn to_inputs(rows: &[Row]) -> Vec<RowInput> {
    rows.iter()
        .map(|r| RowInput {
            source_row: r.source_row,
            cell: r.cell.clone(),
            item_code: r.item_code.clone(),
            item_name: r.item_name.clone(),
            brand: r.brand.clone(),
            size_raw: r.size_raw.clone(),
            lot: r.lot.clone(),
            io_id: r.io_id.clone(),
            io_value: r.io_value.clone(),
            sub_io_id: r.sub_io_id.clone(),
            at_id: r.at_id.clone(),
            tag_no: r.tag_no.clone(),
            saldo_awal: r.saldo_awal,
            receipt_hp: r.receipt_hp,
            hasil_prod: r.hasil_produksi,
            spb: r.spb,
            tac_in: r.tac_in,
            tac_out: r.tac_out,
            adjustment: r.adjustment,
            bpr: r.bpr,
            saldo_akhir: r.saldo_akhir_file,
            inter_org_in: r.inter_org_in,
            inter_org_out: r.inter_org_out,
            issuing: r.issuing,
            koreksi_hp: r.koreksi_hp,
            pemakaian: r.pemakaian,
            koreksi_pemakaian: r.koreksi_pemakaian,
            transfer_hp: r.transfer_hp,
            bpb: r.bpb,
            ship_confirm: r.ship_confirm,
            other: r.other,
        })
        .collect()
}

// ── deteksi format (port detectFormat / looksLikeCSV) ─────────────────────

/// detect_format: xls (OLE2), xlsx (ZIP), csv (teks ber-header), atau kosong.
pub fn detect_format(b: &[u8]) -> &'static str {
    if b.len() >= 8 && b[..8] == [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1] {
        return "xls";
    }
    if b.len() >= 4 && b[0] == b'P' && b[1] == b'K' && b[2] == 3 && b[3] == 4 {
        return "xlsx";
    }
    if looks_like_csv(b) {
        return "csv";
    }
    ""
}

fn looks_like_csv(b: &[u8]) -> bool {
    if b.is_empty() || b.contains(&0) {
        return false;
    }
    let Ok(s) = std::str::from_utf8(b) else {
        return false;
    };
    let line = s.split(['\r', '\n']).next().unwrap_or("");
    let lower = line.to_lowercase();
    if lower.contains("nama cell") || lower.contains("item name") {
        return true;
    }
    count_fields(line, ',') >= 3 || count_fields(line, ';') >= 3 || count_fields(line, '\t') >= 3
}

fn count_fields(line: &str, delim: char) -> usize {
    let mut n = 1;
    let mut in_quote = false;
    for r in line.chars() {
        match r {
            '"' => in_quote = !in_quote,
            c if c == delim && !in_quote => n += 1,
            _ => {}
        }
    }
    n
}

fn delimiter_name(d: char) -> &'static str {
    match d {
        ';' => "titik-koma (;)",
        '\t' => "tab",
        _ => "koma (,)",
    }
}

// ── pembacaan file ────────────────────────────────────────────────────────

/// Import: baca file (xlsx/xls/csv) lalu normalisasi ke LayoutV1.
pub fn import(path: &std::path::Path) -> anyhow::Result<Workbook> {
    let head = read_head(path, 4096)?;
    match detect_format(&head) {
        "xlsx" => {
            let sheets = read_xlsx(path)?;
            build(path.to_string_lossy().as_ref(), "xlsx", sheets)
        }
        "xls" => {
            // OLE2 (.xls) lama: butuh parser biner tersendiri, belum diport
            // pada FASE 2 — minta konversi ke .xlsx.
            anyhow::bail!("BAD_FORMAT: .xls OLE2 belum didukung, simpan ulang sebagai .xlsx")
        }
        "csv" => {
            let (sheets, delim) = read_csv(path)?;
            let mut wb = build(path.to_string_lossy().as_ref(), "csv", sheets)
                .map_err(|e| anyhow::anyhow!("{e} (delimiter terdeteksi: {})", delimiter_name(delim)))?;
            wb.delimiter = delimiter_name(delim).into();
            Ok(wb)
        }
        _ => anyhow::bail!("BAD_FORMAT: file bukan .xls OLE2 maupun .xlsx ZIP"),
    }
}

/// import_bytes: sama dengan import() tapi dari memori (dipakai handler upload).
/// Nama file hanya untuk metadata; format dideteksi dari isi.
pub fn import_bytes(file_name: &str, data: &[u8]) -> anyhow::Result<Workbook> {
    let head_len = data.len().min(4096);
    match detect_format(&data[..head_len]) {
        "xlsx" => {
            let cursor = std::io::Cursor::new(data);
            let mut book = calamine::Xlsx::new(cursor)
                .map_err(|e| anyhow::anyhow!("gagal membuka workbook: {e}"))?;
            let mut sheets = Vec::new();
            for name in book.sheet_names() {
                let Ok(range) = book.worksheet_range(&name) else { continue };
                let rows = range.rows().map(|row| row.iter().map(cell_to_string).collect()).collect();
                sheets.push(SheetData { name, rows });
            }
            build(file_name, "xlsx", sheets)
        }
        "xls" => anyhow::bail!("BAD_FORMAT: .xls OLE2 belum didukung, simpan ulang sebagai .xlsx"),
        "csv" => {
            let raw = strip_bom(data);
            let s = std::str::from_utf8(&raw).map_err(|_| anyhow::anyhow!("CSV bukan UTF-8"))?;
            let delim = detect_delimiter(s);
            let mut rdr = csv::ReaderBuilder::new()
                .delimiter(delim as u8)
                .has_headers(false)
                .flexible(true)
                .trim(csv::Trim::All)
                .from_reader(raw.as_slice());
            let mut rows = Vec::new();
            for rec in rdr.records() {
                let rec = rec.map_err(|e| anyhow::anyhow!("CSV tidak valid: {e}"))?;
                rows.push(rec.iter().map(|c| c.trim().to_string()).collect());
            }
            if rows.is_empty() {
                anyhow::bail!("CSV kosong");
            }
            let mut wb = build(file_name, "csv", vec![SheetData { name: "BEFORE".into(), rows }])
                .map_err(|e| anyhow::anyhow!("{e} (delimiter terdeteksi: {})", delimiter_name(delim)))?;
            wb.delimiter = delimiter_name(delim).into();
            Ok(wb)
        }
        _ => anyhow::bail!("BAD_FORMAT: file bukan .xls OLE2 maupun .xlsx ZIP"),
    }
}

fn read_head(path: &std::path::Path, n: usize) -> anyhow::Result<Vec<u8>> {
    use std::io::Read;
    let mut f = std::fs::File::open(path).map_err(|e| anyhow::anyhow!("gagal membaca file: {e}"))?;
    let mut buf = vec![0u8; n];
    let mut filled = 0;
    loop {
        let got = f.read(&mut buf[filled..])?;
        if got == 0 {
            break;
        }
        filled += got;
        if filled == n {
            break;
        }
    }
    buf.truncate(filled);
    Ok(buf)
}

/// read_xlsx: baca semua sheet workbook memakai calamine.
fn read_xlsx(path: &std::path::Path) -> anyhow::Result<Vec<SheetData>> {
    let mut book = calamine::open_workbook::<calamine::Xlsx<_>, _>(path)
        .map_err(|e| anyhow::anyhow!("gagal membuka workbook: {e}"))?;
    let names = book.sheet_names();
    let mut sheets = Vec::new();
    for name in names {
        let Ok(range) = book.worksheet_range(&name) else {
            continue;
        };
        let rows = range
            .rows()
            .map(|row| row.iter().map(cell_to_string).collect())
            .collect();
        sheets.push(SheetData { name, rows });
    }
    Ok(sheets)
}

/// cell_to_string: ubah satu sel calamine jadi teks bersih.
fn cell_to_string(c: &calamine::Data) -> String {
    match c {
        calamine::Data::Empty => String::new(),
        calamine::Data::String(s) => s.trim().to_string(),
        calamine::Data::Int(i) => i.to_string(),
        calamine::Data::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                format!("{f}")
            }
        }
        calamine::Data::Bool(b) => (if *b { "TRUE" } else { "FALSE" }).into(),
        calamine::Data::DateTime(dt) => match dt.as_datetime() {
            Some(v) => v.format("%Y-%m-%d").to_string(),
            None => String::new(),
        },
        _ => String::new(),
    }
}

/// read_csv: deteksi delimiter otomatis, buang BOM, toleran kutip.
fn read_csv(path: &std::path::Path) -> anyhow::Result<(Vec<SheetData>, char)> {
    let raw = std::fs::read(path).map_err(|e| anyhow::anyhow!("gagal membaca CSV: {e}"))?;
    let raw = strip_bom(&raw);
    let s = std::str::from_utf8(&raw).map_err(|_| anyhow::anyhow!("CSV bukan UTF-8"))?;
    let delim = detect_delimiter(s);
    let mut rdr = csv::ReaderBuilder::new()
        .delimiter(delim as u8)
        .has_headers(false)
        .flexible(true)
        .trim(csv::Trim::All)
        .from_reader(raw.as_slice());
    let mut rows = Vec::new();
    for rec in rdr.records() {
        let rec = rec.map_err(|e| anyhow::anyhow!("CSV tidak valid: {e}"))?;
        rows.push(rec.iter().map(|c| c.trim().to_string()).collect());
    }
    if rows.is_empty() {
        anyhow::bail!("CSV kosong");
    }
    Ok((vec![SheetData { name: "BEFORE".into(), rows }], delim))
}

fn strip_bom(raw: &[u8]) -> Vec<u8> {
    if raw.starts_with(&[0xEF, 0xBB, 0xBF]) {
        raw[3..].to_vec()
    } else {
        raw.to_vec()
    }
}

fn detect_delimiter(s: &str) -> char {
    let line = s.split(['\r', '\n']).next().unwrap_or("");
    let mut best = ',';
    let mut best_n = 0;
    for cand in [',', ';', '\t'] {
        let n = count_fields(line, cand);
        if n > best_n {
            best_n = n;
            best = cand;
        }
    }
    best
}

// ── normalisasi ke LayoutV1 (port build + helper Go) ──────────────────────

/// build: pilih sheet, validasi header, lalu parse tiap baris data.
fn build(path: &str, format: &str, sheets: Vec<SheetData>) -> anyhow::Result<Workbook> {
    let mut wb = Workbook { file: path.into(), format: format.into(), layout: LAYOUT_V1.name.into(), ..Default::default() };
    for s in &sheets {
        wb.sheets.push(s.name.clone());
    }

    // 1) sheet bernama BEFORE (peka huruf besar/kecil).
    let mut chosen_idx: Option<usize> = None;
    for (i, s) in sheets.iter().enumerate() {
        if s.name.trim().eq_ignore_ascii_case("BEFORE") {
            chosen_idx = Some(i);
            break;
        }
    }
    // 2) fallback: sheet pertama yang header-nya cocok layout v1.
    if chosen_idx.is_none() {
        for (i, s) in sheets.iter().enumerate() {
            if let Some(h) = header_row(&s.rows) {
                if header_matches(&h, &LAYOUT_V1) {
                    chosen_idx = Some(i);
                    break;
                }
            }
        }
    }
    let idx = chosen_idx.ok_or_else(|| {
        anyhow::anyhow!("NO_BEFORE: sheet `BEFORE` tidak ditemukan. Sheet tersedia: {}", wb.sheets.join(", "))
    })?;
    let chosen = &sheets[idx];
    wb.sheet = chosen.name.clone();

    let header = header_row(&chosen.rows).ok_or_else(|| anyhow::anyhow!("UNKNOWN_LAYOUT: sheet kosong"))?;
    if !header_matches(&header, &LAYOUT_V1) {
        let (missing, extra, order_ok) = header_diff(&header, &LAYOUT_V1);
        let mut b = String::from("UNKNOWN_LAYOUT: struktur tidak cocok dengan layout v1");
        if !missing.is_empty() {
            b.push_str(&format!("; kolom hilang: {}", missing.join(", ")));
        }
        if !extra.is_empty() {
            b.push_str(&format!("; kolom ekstra: {}", extra.join(", ")));
        }
        if !order_ok && missing.is_empty() && extra.is_empty() {
            b.push_str("; urutan kolom berbeda");
        }
        b.push_str(&format!("; sheet: {}", chosen.name));
        anyhow::bail!("{b}");
    }
    wb.header = header;

    let start = header_index(&chosen.rows);
    for i in start..chosen.rows.len() {
        let rec = &chosen.rows[i];
        if is_empty(rec) {
            wb.discarded += 1;
            continue;
        }
        if is_total(rec) {
            wb.discarded += 1;
            continue;
        }
        wb.rows.push(parse_row(rec, i as i64 + 1));
    }
    Ok(wb)
}

/// headerRow: baris non-kosong pertama (di-pad ke 32 kolom + trim).
fn header_row(rows: &[Vec<String>]) -> Option<Vec<String>> {
    for r in rows {
        if !is_empty(r) {
            return Some(pad(r));
        }
    }
    None
}

/// headerIndex: indeks baris setelah header.
fn header_index(rows: &[Vec<String>]) -> usize {
    for (i, r) in rows.iter().enumerate() {
        if !is_empty(r) {
            return i + 1;
        }
    }
    rows.len()
}

/// pad: potong/pambah ke 32 kolom, bersihkan spasi tiap sel.
fn pad(rec: &[String]) -> Vec<String> {
    let mut out: Vec<String> = rec.iter().map(|c| c.trim().to_string()).collect();
    out.resize(LAYOUT_V1.columns.len(), String::new());
    out
}

/// isEmpty: semua sel kosong.
fn is_empty(rec: &[String]) -> bool {
    rec.iter().all(|c| c.trim().is_empty())
}

/// isTotal: salah satu sel bernilai "Total" (baris rekap dibuang).
fn is_total(rec: &[String]) -> bool {
    rec.iter().any(|c| c.trim().eq_ignore_ascii_case("Total"))
}

/// parseRow: ubah satu baris 32 kolom jadi Row (port parseRow + num).
fn parse_row(rec: &[String], source_row: i64) -> Row {
    let r = pad(rec);
    Row {
        source_row,
        io_id: r[0].clone(),
        unit: r[1].clone(),
        cell: r[2].clone(),
        io_value: r[3].clone(),
        sub_io_id: r[4].clone(),
        at_id: r[5].clone(),
        item_code: r[6].clone(),
        item_name: r[7].clone(),
        tag_no: r[8].clone(),
        brand: r[9].clone(),
        tile_type: r[10].clone(),
        size_raw: r[11].clone(),
        lot: r[12].clone(),
        saldo_awal: num(&r[13]),
        receipt_hp: num(&r[14]),
        inter_org_in: num(&r[15]),
        inter_org_out: num(&r[16]),
        issuing: num(&r[17]),
        hasil_produksi: num(&r[18]),
        koreksi_hp: num(&r[19]),
        pemakaian: num(&r[20]),
        koreksi_pemakaian: num(&r[21]),
        transfer_hp: num(&r[22]),
        bpb: num(&r[23]),
        bpr: num(&r[24]),
        adjustment: num(&r[25]),
        spb: num(&r[26]),
        tac_in: num(&r[27]),
        tac_out: num(&r[28]),
        ship_confirm: num(&r[29]),
        other: num(&r[30]),
        saldo_akhir_file: num(&r[31]),
    }
}

/// num: parse angka toleran, semantik persis Go (importer.num):
/// bila mengandung koma → koma jadi desimal (dan titik dibuang bila ada);
/// selain itu parse langsung. Karakter sampah selain digit/,/. dibuang.
fn num(s: &str) -> i64 {
    let s = s.trim();
    if s.is_empty() {
        return 0;
    }
    let mut cleaned = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '0'..='9' | '.' | ',' => cleaned.push(c),
            _ => {} // buang karakter sampah (spasi, simbol, dsb.)
        }
    }
    if cleaned.contains(',') {
        if cleaned.contains('.') {
            cleaned = cleaned.replace('.', "");
        }
        cleaned = cleaned.replace(',', ".");
    }
    cleaned
        .parse::<f64>()
        .map(|f| f as i64)
        .unwrap_or(0)
}

// ── inspeksi file (port inspectFile di handlers.go, level fungsi) ─────────

/// SizeInfo: agregasi satu ukuran untuk hasil inspeksi.
#[derive(Serialize, Clone, Debug)]
pub struct SizeInfo {
    pub size: String,
    pub rows: i64,
    pub items: usize,
    pub standard: bool,
}

/// InspectInfo: ringkasan file sebelum import (tanpa menulis DB).
#[derive(Serialize, Clone, Debug)]
pub struct InspectInfo {
    pub file: String,
    pub format: String,
    pub sheet: String,
    pub layout: String,
    pub layout_ok: bool,
    pub columns: usize,
    pub row_count: i64,
    pub cells: Vec<String>,
    pub sizes: Vec<SizeInfo>,
    pub unknown_sizes: Vec<String>,
    pub delimiter: String,
}

/// inspect: hitung ukuran + cell yang benar-benar ada di file.
pub fn inspect(wb: &Workbook) -> InspectInfo {
    let mut agg: std::collections::BTreeMap<String, (i64, std::collections::HashSet<String>, bool)> = Default::default();
    let mut cells: std::collections::BTreeSet<String> = Default::default();
    let mut unknown: Vec<String> = Vec::new();
    for row in &wb.rows {
        let size = crate::calc::size_of(&row.item_name, &row.size_raw);
        let standard = crate::calc::is_canonical_size(&size);
        let entry = agg.entry(size.clone()).or_insert_with(|| {
            if !standard {
                unknown.push(size.clone());
            }
            (0, std::collections::HashSet::new(), standard)
        });
        entry.0 += 1;
        entry.1.insert(row.item_name.clone());
        if !row.cell.is_empty() {
            cells.insert(row.cell.clone());
        }
    }
    let sizes = agg
        .into_iter()
        .map(|(size, (rows, items, standard))| SizeInfo { size, rows, items: items.len(), standard })
        .collect();
    unknown.sort();
    unknown.dedup();
    InspectInfo {
        file: std::path::Path::new(&wb.file)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| wb.file.clone()),
        format: wb.format.clone(),
        sheet: wb.sheet.clone(),
        layout: wb.layout.clone(),
        layout_ok: true,
        columns: wb.header.len(),
        row_count: wb.rows.len() as i64,
        cells: cells.into_iter().collect(),
        sizes,
        unknown_sizes: unknown,
        delimiter: wb.delimiter.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// write_layout_xlsx: buat workbook .xlsx berisi sheet BEFORE ber-header
    /// layout v1 + beberapa baris data (memakai rust_xlsxwriter).
    fn write_layout_xlsx(path: &std::path::Path, data: &[Vec<&str>]) {
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet().set_name("BEFORE").unwrap();
        for (i, col) in LAYOUT_V1.columns.iter().enumerate() {
            ws.write_string(0, i as u16, *col).unwrap();
        }
        for (r, row) in data.iter().enumerate() {
            for (c, v) in row.iter().enumerate() {
                ws.write_string(r as u32 + 1, c as u16, *v).unwrap();
            }
        }
        wb.save(path).unwrap();
    }

    fn sample_rows() -> Vec<Vec<&'static str>> {
        vec![
            vec!["IO1", "Unit A", "C1", "10", "S1", "AT1", "F1A", "Keramik 30X30 Merah", "T1", "", "", "30x30", "L1", "100", "50", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "20", "0", "0", "0", "0", "130"],
            vec!["IO2", "Unit A", "C2", "5", "S2", "AT2", "F2B", "Keramik 40x40 Putih", "T2", "", "", "40X40", "L2", "10", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "3", "0", "0", "0", "0", "7"],
            vec!["Total", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", ""],
        ]
    }

    #[test]
    fn layout_v1_has_32_columns() {
        assert_eq!(LAYOUT_V1.columns.len(), 32);
        assert_eq!(LAYOUT_V1.name, "v1");
        assert_eq!(LAYOUT_V1.columns[0], "Io Id");
        assert_eq!(LAYOUT_V1.columns[31], "Saldo Akhir");
    }

    #[test]
    fn normalize_collapses_whitespace() {
        assert_eq!(normalize("  Item   Name "), "item name");
    }

    #[test]
    fn header_matches_case_insensitive() {
        let h: Vec<String> = vec!["io id", "NAMA UNIT", "nama cell", "io value", "sub io id", "at id", "item code", "item name", "tag no", "m", "t", "ukuran", "lot number", "saldo awal", "receipt hasil produksi", "inter org in", "inter org out", "issuing", "hasil produksi", "koreksi hasil produksi", "pemakaian produksi", "koreksi pemakaian produksi", "transfer hasil produksi", "bpb", "bpr", "adjustment", "spb", "tac in", "tac out", "ship confirm", "other", "saldo akhir"]
            .into_iter()
            .map(String::from)
            .collect();
        assert!(header_matches(&h, &LAYOUT_V1));
    }

    #[test]
    fn num_parses_dirty_numbers() {
        // semantik persis Go importer.num.
        assert_eq!(num("1.234,56"), 1234);
        assert_eq!(num(" 1,5 "), 1);
        assert_eq!(num("12abc"), 12);
        assert_eq!(num(""), 0);
        assert_eq!(num("1.000"), 1);
        // banyak titik tanpa koma → setelah titik dibuang sisa ".567" tak terparse → 0.
        assert_eq!(num("1.234.567"), 0);
        assert_eq!(num("1000"), 1000);
    }

    #[test]
    fn import_xlsx_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.xlsx");
        write_layout_xlsx(&path, &sample_rows());
        let wb = import(&path).unwrap();
        assert_eq!(wb.sheet, "BEFORE");
        assert_eq!(wb.format, "xlsx");
        assert_eq!(wb.layout, "v1");
        // baris Total dibuang → tinggal 2.
        assert_eq!(wb.rows.len(), 2);
        assert_eq!(wb.discarded, 1);
        assert_eq!(wb.rows[0].cell, "C1");
        assert_eq!(wb.rows[0].size_raw, "30x30");
        assert_eq!(wb.rows[0].saldo_awal, 100);
        assert_eq!(wb.rows[0].spb, 20);
        assert_eq!(wb.rows[0].saldo_akhir_file, 130);
        assert_eq!(wb.rows[1].item_code, "F2B");
    }

    #[test]
    fn import_rejects_wrong_layout() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.xlsx");
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = wb.add_worksheet().set_name("BEFORE").unwrap();
        ws.write_string(0, 0, "Kolom A").unwrap();
        ws.write_string(1, 0, "x").unwrap();
        wb.save(&path).unwrap();
        let err = import(&path).unwrap_err().to_string();
        assert!(err.starts_with("UNKNOWN_LAYOUT"), "{err}");
    }

    #[test]
    fn inspect_reports_sizes_and_cells() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sample.xlsx");
        write_layout_xlsx(&path, &sample_rows());
        let wb = import(&path).unwrap();
        let info = inspect(&wb);
        assert!(info.layout_ok);
        assert_eq!(info.columns, 32);
        assert_eq!(info.row_count, 2);
        assert_eq!(info.unknown_sizes.len(), 0);
        let mut names: Vec<&str> = info.sizes.iter().map(|s| s.size.as_str()).collect();
        names.sort();
        assert_eq!(names, vec!["30X30", "40X40"]);
        assert!(info.cells.contains(&"C1".to_string()));
    }

    /// Smoke test helper (ignored): tulis contoh .xlsx ke /tmp/zigma-smoke.xlsx.
    /// Jalankan: cargo test write_smoke_xlsx -- --ignored --nocapture
    #[test]
    #[ignore]
    fn write_smoke_xlsx() {
        let path = std::path::Path::new("/tmp/zigma-smoke.xlsx");
        let data: Vec<Vec<&str>> = vec![
            vec!["IO-1", "Unit A", "C1", "1", "S1", "AT1", "F1A", "Keramik 30X30 Merah", "T-1", "ASIA", "30X30", "30x30", "L-1", "100", "50", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "20", "0", "0", "0", "0", "130"],
            vec!["IO-2", "Unit A", "C2", "2", "S2", "AT2", "F2B", "Keramik 40X40 Putih", "T-2", "PLATINUM", "40X40", "40X40", "L-2", "10", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "3", "0", "0", "0", "0", "7"],
            vec!["Total", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", "", ""],
        ];
        write_layout_xlsx(path, &data);
        println!("wrote {}", path.display());
    }
}



