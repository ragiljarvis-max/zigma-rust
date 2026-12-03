//! report.rs — renderer "Laporan Mutasi Stock Per Cell" (port report.go).
//! Blok per cell: baris data → Sub Total → blok KPI cell. Grand total = jumlah baris saja.
//! Kolom Cell dibuang dari baris data — judul blok "CELL: xxx" yang menggantikan.

use std::collections::BTreeMap;

use crate::calc::{self, Params, RowResult};

pub const REPORT_LINES_PER_PAGE: usize = 60;

/// reportHeaders: 9 kolom (Cell hanya di judul blok).
pub const REPORT_HEADERS: [&str; 9] = [
    "Item Name", "M", "Lot", "S.Awal", "HP", "Spb", "T.in", "T.Out", "S.Akhir",
];

/// reportPapers: kertas → lebar cetak (inci) yang aman.
pub const REPORT_PAPERS: [(&str, &str, f64); 3] = [
    ("letter8", "Letter 8×11", 7.5),
    ("letter85", "Letter 8½×11", 8.0),
    ("a4", "A4", 7.77),
];

/// reportCPI: pitch (char per inci) yang didukung UI + endpoint.
pub const REPORT_CPI: [i64; 8] = [10, 12, 13, 15, 17, 18, 20, 24];

pub const REPORT_RIGHT_MARGIN: usize = 2;

#[derive(Clone, Copy, Debug)]
pub struct ReportLayout {
    pub id: &'static str,
    pub total: usize,
    pub numw: usize,
    pub m_w: usize,
    pub lot_w: usize,
    pub two: bool,
    pub extra: usize, // sisa budget kertas×cpi → dialihkan ke kolom Item Name
}

pub const REPORT_LAYOUTS: [ReportLayout; 5] = [
    ReportLayout { id: "wide", total: 127, numw: 8, m_w: 3, lot_w: 7, two: false, extra: 0 },
    ReportLayout { id: "normal", total: 111, numw: 8, m_w: 3, lot_w: 7, two: false, extra: 0 },
    ReportLayout { id: "compact", total: 96, numw: 8, m_w: 3, lot_w: 7, two: false, extra: 0 },
    ReportLayout { id: "elite", total: 90, numw: 8, m_w: 3, lot_w: 7, two: false, extra: 0 },
    ReportLayout { id: "dua-baris", total: 70, numw: 10, m_w: 3, lot_w: 6, two: true, extra: 0 },
];

/// paper_inch: kertas → lebar cetak; default Letter 8×11.
pub fn paper_inch(paper: &str) -> f64 {
    REPORT_PAPERS
        .iter()
        .find(|(id, _, _)| *id == paper)
        .map(|(_, _, inch)| *inch)
        .unwrap_or(REPORT_PAPERS[0].2)
}

/// pick_layout: preset terlebar yang muat di budget kertas×cpi (urut mengecil).
pub fn pick_layout(paper: &str, cpi: i64) -> ReportLayout {
    let budget = (paper_inch(paper) * cpi as f64) as usize;
    for (i, l) in REPORT_LAYOUTS.iter().enumerate() {
        if l.total <= budget {
            let mut out = *l;
            out.extra = budget - l.total;
            let _ = i;
            return out;
        }
    }
    REPORT_LAYOUTS[REPORT_LAYOUTS.len() - 1]
}

impl ReportLayout {
    /// item_w: lebar kolom Item Name. Sisa: 3 (M) + lotW + 6×numw (angka) + 8 pemisah.
    pub fn item_w(&self) -> usize {
        if self.two {
            (self.total + self.extra).saturating_sub(self.m_w + self.lot_w + 2 + REPORT_RIGHT_MARGIN)
        } else {
            (self.total + self.extra)
                .saturating_sub(self.m_w + self.lot_w + 6 * self.numw + 8 + REPORT_RIGHT_MARGIN)
        }
    }

    /// line_w: lebar baris efektif (total preset dikurangi margin kanan).
    pub fn line_w(&self) -> usize {
        let w = (self.total + self.extra).saturating_sub(REPORT_RIGHT_MARGIN);
        if w < 1 {
            self.total + self.extra
        } else {
            w
        }
    }

    /// widths: [item, m, lot, lalu 6 kolom angka].
    pub fn widths(&self) -> Vec<usize> {
        let mut w = vec![self.item_w(), self.m_w, self.lot_w];
        for _ in 0..6 {
            w.push(self.numw);
        }
        w
    }

    /// header_block: baris header kolom (boleh wrap), selebar total preset.
    pub fn header_block(&self) -> Vec<String> {
        if self.two {
            let top = format!(
                "{} {} {}",
                pad_right(REPORT_HEADERS[0], self.item_w()),
                pad_right(REPORT_HEADERS[1], self.m_w),
                pad_right(REPORT_HEADERS[2], self.lot_w)
            );
            return vec![top, self.nums_header()];
        }
        let widths = self.widths();
        let wraps: Vec<Vec<String>> = REPORT_HEADERS
            .iter()
            .enumerate()
            .map(|(i, h)| wrap_label(h, widths[i]))
            .collect();
        let n = wraps.iter().map(|w| w.len()).max().unwrap_or(1);
        let mut out = Vec::new();
        for line in 0..n {
            let parts: Vec<String> = REPORT_HEADERS
                .iter()
                .enumerate()
                .map(|(i, _)| {
                    let txt = wraps[i].get(line).cloned().unwrap_or_default();
                    if i >= 3 {
                        pad_left(&txt, widths[i])
                    } else {
                        pad_right(&txt, widths[i])
                    }
                })
                .collect();
            out.push(parts.join(" "));
        }
        out
    }

    /// nums_header: header enam kolom angka, rata kanan ke kolom total (mode dua baris).
    pub fn nums_header(&self) -> String {
        let parts: Vec<String> = REPORT_HEADERS[3..]
            .iter()
            .map(|h| pad_left(h, self.numw))
            .collect();
        pad_left(&parts.join(" "), self.line_w())
    }

    /// row_line: satu baris data (mode satu baris). Mode dua baris: hanya item+m+lot.
    pub fn row_line(&self, item: &str, brand: &str, lot: &str, nums: [i64; 6]) -> String {
        if self.two {
            return format!(
                "{} {} {}",
                pad_right(item, self.item_w()),
                pad_right(brand, self.m_w),
                pad_right(lot, self.lot_w)
            );
        }
        let w = self.widths();
        let mut parts = vec![pad_right(item, w[0]), pad_right(brand, w[1]), pad_right(lot, w[2])];
        for (i, n) in nums.iter().enumerate() {
            parts.push(pad_left(&n.to_string(), w[3 + i]));
        }
        parts.join(" ")
    }

    /// row_lines: baris data dengan Item Name di-wrap (bukan dipotong).
    pub fn row_lines(&self, item: &str, brand: &str, lot: &str, nums: [i64; 6]) -> Vec<String> {
        let chunks = wrap_text(item, self.item_w());
        let mut out = vec![self.row_line(&chunks[0], brand, lot, nums)];
        for c in &chunks[1..] {
            if self.two {
                out.push(pad_right(c, self.item_w()));
                continue;
            }
            let mut parts = vec![pad_right(c, self.item_w()), pad_right("", self.m_w), pad_right("", self.lot_w)];
            for _ in 0..6 {
                parts.push(pad_right("", self.numw));
            }
            out.push(parts.join(" ").trim_end().to_string());
        }
        out
    }

    /// nums_line: enam angka rata kanan ke lebar baris.
    pub fn nums_line(&self, nums: [i64; 6]) -> String {
        let parts: Vec<String> = nums.iter().map(|n| pad_left(&n.to_string(), self.numw)).collect();
        pad_left(&parts.join(" "), self.line_w())
    }

    /// sub_total_line: label di kolom Item Name, angka pada kolom yang sama.
    pub fn sub_total_line(&self, sub: [i64; 6]) -> String {
        if self.two {
            let label = "Sub Total";
            let dashes = std::cmp::max(1, self.line_w().saturating_sub(label.len() + 3));
            return format!("  {label} {} \n{}", "-".repeat(dashes), self.nums_line(sub));
        }
        self.row_line("Sub Total", "", "", sub)
    }

    pub fn kpi_line(&self, label: &str, value: &str) -> String {
        let lw = if self.total + self.extra < 60 { 28 } else { 34 };
        let label: String = label.chars().take(lw).collect();
        format!("  {}: {value}", pad_right(&label, lw))
    }
}

/// kpi_int: nilai KPI sebagai bilangan bulat; unknown → "-".
pub fn kpi_int(v: f64, known: bool) -> String {
    if !known {
        return "-".into();
    }
    (v.round() as i64).to_string()
}

pub fn pad_right(s: &str, w: usize) -> String {
    let r: Vec<char> = s.chars().collect();
    if r.len() > w {
        return r[..w].iter().collect();
    }
    format!("{s}{}", " ".repeat(w - r.len()))
}

pub fn pad_left(s: &str, w: usize) -> String {
    let r: Vec<char> = s.chars().collect();
    if r.len() > w {
        return r[r.len() - w..].iter().collect();
    }
    format!("{}{s}", " ".repeat(w - r.len()))
}

/// wrap_label: potong label header ke beberapa baris selebar w.
pub fn wrap_label(label: &str, w: usize) -> Vec<String> {
    let words: Vec<&str> = label.split_whitespace().collect();
    if words.is_empty() {
        return vec![String::new()];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for wd in words {
        let mut wd = wd.to_string();
        while wd.chars().count() > w {
            if !cur.is_empty() {
                lines.push(cur);
                cur = String::new();
            }
            let head: String = wd.chars().take(w).collect();
            lines.push(head);
            wd = wd.chars().skip(w).collect();
        }
        if cur.is_empty() {
            cur = wd;
        } else if cur.chars().count() + 1 + wd.chars().count() <= w {
            cur.push(' ');
            cur.push_str(&wd);
        } else {
            lines.push(cur);
            cur = wd;
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

/// wrap_text: pecah teks jadi potongan selebar w, usahakan potong di spasi.
pub fn wrap_text(s: &str, w: usize) -> Vec<String> {
    let w = if w < 1 { 1 } else { w };
    let r: Vec<char> = s.trim().chars().collect();
    if r.is_empty() {
        return vec![String::new()];
    }
    let mut out: Vec<String> = Vec::new();
    let mut r = r;
    while r.len() > w {
        // cari spasi terakhir di jendela selebar w (port LastIndexByte pada window).
        let window: String = r[..w].iter().collect();
        let mut cut = w;
        if let Some(i) = window.char_indices().rev().find(|(_, c)| *c == ' ').map(|(i, _)| i) {
            if i > 0 {
                cut = i;
            }
        }
        out.push(r[..cut].iter().collect::<String>().trim_end().to_string());
        // sisa: setara Go r[cut:] + TrimLeft(" ") — lewati satu spasi pemisah.
        let rest = if r[cut..].first() == Some(&' ') { cut + 1 } else { cut };
        let tail: Vec<char> = r[rest..].to_vec();
        r = tail;
    }
    out.push(r.iter().collect());
    out
}

pub fn center(s: &str, w: usize) -> String {
    let r: Vec<char> = s.chars().collect();
    if r.len() >= w {
        return r[..w].iter().collect();
    }
    let pad = (w - r.len()) / 2;
    format!("{}{s}", " ".repeat(pad))
}

#[derive(Clone, Debug)]
pub struct ReportKpi {
    pub label: String,
    pub value: String,
}

#[derive(Clone, Debug, Default)]
pub struct ReportBlock {
    pub cell: String,
    pub rows: Vec<RowResult>,
    pub sub: [i64; 6],
    pub kpis: Vec<ReportKpi>,
}

/// build_report_blocks: kelompokkan baris per cell (urut nama cell) + Sub Total + KPI cell.
pub fn build_report_blocks(rows: &[RowResult], params: &Params) -> Vec<ReportBlock> {
    let mut by_cell: BTreeMap<String, Vec<RowResult>> = BTreeMap::new();
    for r in rows {
        by_cell.entry(r.input.cell.clone()).or_default().push(r.clone());
    }
    let mut blocks = Vec::new();
    for (cell, cr) in &by_cell {
        let mut sub = [0i64; 6];
        for r in cr {
            sub[0] += r.input.saldo_awal;
            sub[1] += r.input.receipt_hp;
            sub[2] += r.input.spb;
            sub[3] += r.input.tac_in;
            sub[4] += r.input.tac_out;
            sub[5] += r.saldo_calc;
        }
        let scoped = params.scope_cells(&[cell.clone()]);
        let s = calc::compute_summary(cr, &scoped);
        let known = s.capacity_known;
        let kpis = vec![
            ReportKpi { label: "Total Kapasitas (Pallet)".into(), value: kpi_int(s.capacity_pallet, known) },
            ReportKpi { label: "Terisi (Pallet)".into(), value: kpi_int(s.filled as f64, true) },
            ReportKpi { label: "Rata - Rata HP (Pallet)".into(), value: kpi_int(s.avg_hp, true) },
            ReportKpi { label: "Rata - Rata Pengambilan (Pallet)".into(), value: kpi_int(s.avg_pickup, true) },
            ReportKpi { label: "Kapasitas Tersedia (Pallet)".into(), value: kpi_int(s.available, known) },
            ReportKpi { label: "Estimasi Penuh (Hari)".into(), value: kpi_int(s.days, known) },
            ReportKpi { label: "Pemasukan Bersih (Pallet)".into(), value: kpi_int(s.net, known) },
            ReportKpi { label: "Total Baris".into(), value: cr.len().to_string() },
        ];
        blocks.push(ReportBlock { cell: cell.clone(), rows: cr.clone(), sub, kpis });
    }
    blocks
}

/// render_report: susun seluruh halaman; header kolom di halaman pertama + diulang
/// tiap halaman berikutnya, FF+newline antar halaman.
pub fn render_report(archive_name: &str, period: &str, blocks: &[ReportBlock], l: ReportLayout, lines: bool) -> String {
    let mut body: Vec<String> = Vec::new();
    let mut total = 0usize;
    for b in blocks {
        if !body.is_empty() {
            body.push(String::new());
        }
        body.push(format!("CELL: {}", b.cell));
        for r in &b.rows {
            let nums = [
                r.input.saldo_awal,
                r.input.receipt_hp,
                r.input.spb,
                r.input.tac_in,
                r.input.tac_out,
                r.saldo_calc,
            ];
            body.extend(l.row_lines(&r.input.item_name, &r.brand_code, &r.input.lot, nums));
            total += 1;
        }
        body.push(l.sub_total_line(b.sub));
        if lines {
            body.push(format!("  {}", "-".repeat(std::cmp::max(10, l.line_w().saturating_sub(2)))));
        }
        body.push(String::new());
        for k in &b.kpis {
            body.push(l.kpi_line(&k.label, &k.value));
        }
        if lines {
            body.push(format!("  {}", "-".repeat(std::cmp::max(10, l.line_w().saturating_sub(2)))));
        }
    }
    body.push(String::new());
    body.push("GRAND TOTAL".into());
    body.push(l.kpi_line("Total Baris", &total.to_string()));

    let title = vec![
        center("LAPORAN MUTASI STOCK PER CELL", l.total),
        center(&format!("Arsip: {archive_name}    Periode: {period}"), l.total),
        String::new(),
    ];
    let hdr = l.header_block();

    let mut pages: Vec<String> = Vec::new();
    let mut cur: Vec<String> = Vec::new();
    cur.extend(title);
    cur.extend(hdr.clone());
    for ln in body {
        if cur.len() >= REPORT_LINES_PER_PAGE {
            pages.push(cur.join("\n"));
            cur = hdr.clone();
        }
        cur.push(ln);
    }
    if !cur.is_empty() {
        pages.push(cur.join("\n"));
    }
    format!("{}\n\u{c}", pages.join("\n\u{c}\n"))
}

/// report_title_period: label periode dari arsip (bisa di-override dari date picker UI).
pub fn report_title_period(start: &str, end: &str) -> String {
    let s = start.trim();
    let e = end.trim();
    match (s.is_empty(), e.is_empty()) {
        (true, true) => "-".into(),
        (false, true) => s.into(),
        (true, false) => e.into(),
        (false, false) => format!("{s} s/d {e}"),
    }
}

/// build_test_blocks: halaman uji cetak — 2 baris sintetis + Sub Total + KPI + Grand Total.
pub fn build_test_blocks() -> Vec<ReportBlock> {
    const CELL: &str = "UJI-CELL";
    let mut p = calc::default_params();
    p.cell_rows.insert(CELL.into(), 20);
    let mut by_size = BTreeMap::new();
    by_size.insert("30X30".to_string(), 20i64);
    p.cell_size_rows.insert(CELL.into(), by_size);
    let mut rows: Vec<RowResult> = vec![
        RowResult { input: crate::calc::RowInput { source_row: 1, cell: CELL.into(), item_name: "BARIS UJI CETAK 1".into(), brand: "M".into(), lot: "L-001".into(), saldo_awal: 100, receipt_hp: 50, spb: 10, tac_in: 20, tac_out: 30, saldo_akhir: 130, ..Default::default() }, ..Default::default() },
        RowResult { input: crate::calc::RowInput { source_row: 2, cell: CELL.into(), item_name: "BARIS UJI CETAK 2".into(), brand: "M".into(), lot: "L-002".into(), saldo_awal: 200, receipt_hp: 25, spb: 5, tac_in: 10, tac_out: 15, saldo_akhir: 215, ..Default::default() }, ..Default::default() },
    ];
    for r in rows.iter_mut() {
        r.brand_code = r.input.brand.clone();
        r.saldo_calc = r.input.saldo_akhir;
        r.size_key = "30X30".into();
    }
    build_report_blocks(&rows, &p)
}

/// valid_cpi: pitch yang didukung; selain itu default 17.
pub fn valid_cpi(cpi: i64) -> i64 {
    if REPORT_CPI.contains(&cpi) {
        cpi
    } else {
        17
    }
}

/// valid_paper: kertas yang didukung; selain itu default Letter 8×11.
pub fn valid_paper(paper: &str) -> &'static str {
    for (id, _, _) in REPORT_PAPERS {
        if id == paper {
            return id;
        }
    }
    REPORT_PAPERS[0].0
}

/// sanitize: aman dipakai sebagai nama file (port sanitize di handlers.go).
pub fn sanitize(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().chars() {
        match c {
            ' ' => out.push('_'),
            '/' | '\\' => out.push('-'),
            ':' | '*' | '?' | '"' | '<' | '>' | '|' => {}
            _ => out.push(c),
        }
    }
    out.chars().take(48).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::{RowInput, RowResult};

    fn fixture() -> Vec<RowResult> {
        let mk = |src: i64, cell: &str, item: &str, lot: &str, sa: i64, hp: i64, spb: i64, tin: i64, tout: i64, akhir: i64| RowResult {
            input: RowInput {
                source_row: src,
                cell: cell.into(),
                item_name: item.into(),
                lot: lot.into(),
                saldo_awal: sa,
                receipt_hp: hp,
                spb: spb,
                tac_in: tin,
                tac_out: tout,
                saldo_akhir: akhir,
                ..Default::default()
            },
            brand_code: "X".into(),
            size_key: "30X30".into(),
            saldo_calc: akhir,
            ..Default::default()
        };
        vec![
            mk(1, "A01", "MARMO ARTIGIANO BIANCO", "L1", 10, 5, 1, 2, 3, 13),
            mk(2, "A02", "GRANITI NERO ASSOLUTO", "", 0, 0, 0, 0, 0, 0),
            mk(3, "A01", "KRISTAL WHITE POLOS", "L3", 20, 5, 0, 0, 0, 25),
        ]
    }

    #[test]
    fn pick_layout_matches_go_table() {
        let cases = [
            ("letter8", 17, "wide"),
            ("letter8", 20, "wide"),
            ("letter85", 17, "wide"),
            ("a4", 17, "wide"),
            ("letter8", 15, "normal"),
            ("letter8", 13, "compact"),
            ("letter8", 12, "elite"),
            ("letter85", 12, "compact"),
            ("a4", 12, "elite"),
            ("letter8", 10, "dua-baris"),
            ("a4", 10, "dua-baris"),
            ("", 17, "wide"),
            ("ngawur", 17, "wide"),
        ];
        for (paper, cpi, want) in cases {
            assert_eq!(pick_layout(paper, cpi).id, want, "pickLayout({paper},{cpi})");
        }
    }

    #[test]
    fn layout_uses_budget_leftover() {
        let l = pick_layout("letter8", 20);
        assert_eq!(l.total + l.extra, 150);
        assert!(l.item_w() > 59);
        assert_eq!(l.line_w(), l.total + l.extra - REPORT_RIGHT_MARGIN);
        assert!(pick_layout("letter8", 24).item_w() > pick_layout("letter8", 20).item_w());
    }

    #[test]
    fn item_width_matches_go_preset() {
        let want = [("wide", 61 - REPORT_RIGHT_MARGIN), ("normal", 45 - REPORT_RIGHT_MARGIN), ("compact", 30 - REPORT_RIGHT_MARGIN), ("elite", 24 - REPORT_RIGHT_MARGIN)];
        for l in REPORT_LAYOUTS {
            if l.two {
                assert_eq!(l.item_w(), 59 - REPORT_RIGHT_MARGIN, "{}", l.id);
                continue;
            }
            let w = want.iter().find(|(id, _)| *id == l.id).unwrap().1;
            assert_eq!(l.item_w(), w, "{}", l.id);
        }
    }

    #[test]
    fn report_text_contains_data_and_totals() {
        let blocks = build_report_blocks(&fixture(), &calc::default_params());
        let text = render_report("UJI", "2026-01-01 s/d 2026-01-17", &blocks, pick_layout("letter8", 17), true);
        assert!(text.contains("LAPORAN MUTASI STOCK PER CELL"));
        assert!(text.contains("Arsip: UJI"));
        assert!(text.contains("CELL: A01") && text.contains("CELL: A02"));
        assert!(text.contains("MARMO ARTIGIANO BIANCO"));
        assert!(text.contains("Sub Total"));
        assert!(text.contains("GRAND TOTAL"));
        assert!(text.contains("Total Baris"));
        // angka baris pertama tampil.
        assert!(text.contains("13"));
    }

    #[test]
    fn wrap_and_pad_helpers() {
        assert_eq!(wrap_text("aa bb cc dd", 5), vec!["aa", "bb", "cc dd"]);
        assert_eq!(wrap_text("ABCDEFGHIJ", 4), vec!["ABCD", "EFGH", "IJ"]);
        assert_eq!(pad_left("12", 5), "   12");
        assert_eq!(pad_right("ab", 4), "ab  ");
        assert_eq!(pad_right("abcdef", 3), "abc");
        assert_eq!(kpi_int(1.4, false), "-");
        assert_eq!(kpi_int(1.6, true), "2");
    }

    #[test]
    fn test_page_renders_without_archive() {
        let text = render_report("HALAMAN UJI CETAK", "zigma-rust v2.0.0", &build_test_blocks(), pick_layout("letter8", 17), true);
        assert!(text.contains("BARIS UJI CETAK 1"));
        assert!(text.contains("UJI-CELL"));
    }
}
