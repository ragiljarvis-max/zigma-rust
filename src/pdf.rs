//! pdf.rs — writer PDF minimal tanpa dependensi berat (port report_pdf.go).
//! Laporan dot-matrix sudah fixed-width; PDF cukup menaruh teks monospaced per
//! halaman. Font otomatis: lebar cetak / (0,6 em × jumlah kolom) = fontSize.

pub const PDF_MARGIN_MIN: f64 = 0.05; // inci per sisi
pub const PDF_MARGIN_MAX: f64 = 1.5;
pub const PDF_FONT_MIN: f64 = 4.0; // pt
pub const PDF_FONT_MAX: f64 = 24.0;
pub const COURIER_EM: f64 = 0.6; // lebar rata-rata glyph Courier = 0,6 em

/// pdfOpts: opsi tampilan PDF dari UI (query string).
#[derive(Clone, Debug, Default)]
pub struct PdfOpts {
    pub paper: String,  // letter8 | letter85 | a4
    pub margin: f64,    // inci per sisi
    pub font: f64,      // pt; 0 = otomatis
    pub orient: String, // portrait | landscape
}

/// pdf_page_size: kertas → ukuran halaman (pt).
pub fn pdf_page_size(paper: &str) -> (f64, f64) {
    match paper {
        "letter85" => (612.0, 792.0),
        "a4" => (595.3, 841.9),
        _ => (576.0, 792.0), // Letter 8×11"
    }
}

/// pdfPlan: geometri halaman + font (opsi sudah divalidasi).
#[derive(Clone, Copy, Debug)]
pub struct PdfPlan {
    pub w: f64,
    pub h: f64,
    pub margin: f64,
    pub font: f64,
}

impl PdfPlan {
    pub fn lines_per_page(&self) -> usize {
        let lh = self.font * 1.2;
        let avail = self.h - 2.0 * self.margin - lh * 2.0; // sisakan ruang footer
        let n = (avail / lh).floor() as usize;
        if n < 1 {
            1
        } else {
            n
        }
    }

    fn content_stream(&self, page: &[String], page_no: usize, pages: usize) -> String {
        let mut b = String::new();
        let lh = self.font * 1.2;
        let mut y = self.h - self.margin - self.font;
        for ln in page {
            b.push_str(&format!(
                "BT /F1 {} Tf {} {} Td ({}) Tj ET\n",
                pdf_num(self.font),
                pdf_num(self.margin),
                pdf_num(y),
                pdf_esc(ln)
            ));
            y -= lh;
        }
        let foot = format!("Halaman {page_no} / {pages}");
        let fx = self.w / 2.0 - foot.len() as f64 * self.font * COURIER_EM / 2.0;
        b.push_str(&format!(
            "BT /F1 {} Tf {} {} Td ({}) Tj ET\n",
            pdf_num(self.font * 0.8),
            pdf_num(fx),
            pdf_num(self.margin),
            pdf_esc(&foot)
        ));
        b
    }
}

/// pdf_plan_for: validasi opsi; font 0 → otomatis dari lebar kolom laporan.
pub fn pdf_plan_for(o: &PdfOpts, layout_total: usize) -> PdfPlan {
    let (mut w, mut h) = pdf_page_size(&o.paper);
    if o.orient == "landscape" {
        std::mem::swap(&mut w, &mut h);
    }
    let m = o.margin.clamp(PDF_MARGIN_MIN, PDF_MARGIN_MAX) * 72.0;
    let mut font = o.font;
    if font <= 0.0 {
        font = (w - 2.0 * m) / (COURIER_EM * std::cmp::max(1, layout_total) as f64);
    }
    font = font.clamp(PDF_FONT_MIN, PDF_FONT_MAX);
    PdfPlan { w, h, margin: m, font }
}

/// pdf_pages: potong teks laporan (halaman dipisah \f) menjadi halaman PDF.
pub fn pdf_pages(text: &str, p: &PdfPlan) -> Vec<Vec<String>> {
    let lpp = p.lines_per_page();
    let mut out: Vec<Vec<String>> = Vec::new();
    for chunk in text.split('\u{c}') {
        let trimmed = chunk.trim_end_matches('\n').trim_start_matches('\n');
        let mut lines: Vec<&str> = trimmed.split('\n').collect();
        while !lines.is_empty() {
            let k = std::cmp::min(lpp, lines.len());
            out.push(lines[..k].iter().map(|s| s.to_string()).collect());
            lines.drain(..k);
        }
    }
    if out.is_empty() {
        out.push(vec![String::new()]);
    }
    out
}

/// build_pdf: halaman teks → dokumen PDF (Courier, footer nomor halaman).
pub fn build_pdf(pages: &[Vec<String>], p: &PdfPlan) -> Vec<u8> {
    let mut b: Vec<u8> = Vec::new();
    let write = |b: &mut Vec<u8>, s: &str| b.extend_from_slice(s.as_bytes());
    write(&mut b, "%PDF-1.4\n");
    let mut off: Vec<usize> = Vec::with_capacity(2 * pages.len() + 3);
    let obj = |b: &mut Vec<u8>, off: &mut Vec<usize>, body: &str| {
        off.push(b.len());
        let n = off.len();
        write(b, &format!("{n} 0 obj\n{body}\nendobj\n"));
    };
    let n = pages.len();
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 5 + 2 * i)).collect();
    obj(&mut b, &mut off, "<< /Type /Catalog /Pages 2 0 R >>");
    obj(
        &mut b,
        &mut off,
        &format!("<< /Type /Pages /Kids [{}] /Count {} >>", kids.join(" "), n),
    );
    obj(
        &mut b,
        &mut off,
        "<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>",
    );
    for (i, pg) in pages.iter().enumerate() {
        let cs = p.content_stream(pg, i + 1, n);
        obj(
            &mut b,
            &mut off,
            &format!("<< /Length {} >>\nstream\n{cs}endstream", cs.len()),
        );
        obj(
            &mut b,
            &mut off,
            &format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 3 0 R >> >> /Contents {} 0 R >>",
                pdf_num(p.w),
                pdf_num(p.h),
                4 + 2 * i
            ),
        );
    }
    let xref = b.len();
    let total = 3 + 2 * n;
    write(&mut b, &format!("xref\n0 {}\n0000000000 65535 f \n", total + 1));
    for o in &off {
        write(&mut b, &format!("{o:010} 00000 n \n"));
    }
    write(
        &mut b,
        &format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", total + 1),
    );
    b
}

/// pdf_num: angka PDF — 2 desimal, hindari notasi ilmiah.
pub fn pdf_num(v: f64) -> String {
    format!("{v:.2}")
}

/// pdf_esc: escape literal PDF; karakter di luar Latin-1 → '?' (Courier base-14).
pub fn pdf_esc(s: &str) -> String {
    let mut b = String::new();
    for r in s.chars() {
        match r {
            '\\' | '(' | ')' => {
                b.push('\\');
                b.push(r);
            }
            c if (c as u32) < 32 => b.push(' '),
            c if (c as u32) > 255 => b.push('?'),
            c => b.push(c),
        }
    }
    b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pdf_document_is_valid_envelope() {
        let plan = pdf_plan_for(&PdfOpts { paper: "letter8".into(), ..Default::default() }, 127);
        let pages = pdf_pages("HALO\nDUNIA\n\u{c}HALAMAN DUA", &plan);
        assert_eq!(pages.len(), 2);
        let bytes = build_pdf(&pages, &plan);
        let s = std::str::from_utf8(&bytes).unwrap();
        assert!(s.starts_with("%PDF-1.4"));
        assert!(s.contains("/Type /Catalog"));
        assert!(s.contains("/Count 2"));
        assert!(s.contains("/BaseFont /Courier"));
        assert!(s.contains("(HALO) Tj"));
        assert!(s.contains("Halaman 1 / 2"));
        assert!(s.trim_end().ends_with("%%EOF"));
        // startxref (baris perintah, bukan kunci di trailer) menunjuk tabel xref.
        let marker = b"startxref\n";
        let idx = bytes.windows(marker.len()).position(|w| w == marker).unwrap();
        let tail = std::str::from_utf8(&bytes[idx + marker.len()..]).unwrap();
        let xref_off: usize = tail.lines().next().unwrap().trim().parse().unwrap();
        assert_eq!(&s[xref_off..xref_off + 4], "xref");
    }

    #[test]
    fn pdf_escapes_and_clamps() {
        assert_eq!(pdf_esc("a(b)c\\d"), "a\\(b\\)c\\\\d");
        assert_eq!(pdf_esc("é\u{2603}"), "é?");
        let plan = pdf_plan_for(&PdfOpts { margin: 99.0, font: 999.0, orient: "landscape".into(), paper: "a4".into() }, 10);
        assert_eq!(plan.margin, PDF_MARGIN_MAX * 72.0);
        assert_eq!(plan.font, PDF_FONT_MAX);
        // landscape menukar sisi: a4 → 841.9 x 595.3
        assert_eq!(plan.w, 841.9);
    }
}
