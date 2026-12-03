package main

// report_pdf.go — writer PDF minimal tanpa dependensi (font base-14 Courier).
// Laporan dot-matrix sudah fixed-width; PDF cukup menaruh teks monospaced per
// halaman. Font otomatis: lebar cetak / (0,6 em × jumlah kolom) = fontSize.

import (
	"bytes"
	"fmt"
	"math"
	"strconv"
	"strings"
)

const (
	pdfMarginMin = 0.05 // inci per sisi
	pdfMarginMax = 1.5
	pdfFontMin   = 4.0 // pt
	pdfFontMax   = 24.0
	courierEm    = 0.6 // lebar rata-rata glyph Courier = 0,6 em
)

// pdfOpts: opsi tampilan PDF dari UI (query string).
type pdfOpts struct {
	Paper  string  // letter8 | letter85 | a4
	Margin float64 // inci per sisi
	Font   float64 // pt; 0 = otomatis
	Orient string  // portrait | landscape
}

// pdfPageSize: kertas → ukuran halaman (pt).
func pdfPageSize(paper string) (float64, float64) {
	switch paper {
	case "letter85":
		return 612, 792
	case "a4":
		return 595.3, 841.9
	default:
		return 576, 792 // Letter 8×11"
	}
}

// pdfPlan: geometri halaman + font (opsi sudah divalidasi).
type pdfPlan struct {
	w, h, margin, font float64
}

func (p pdfPlan) linesPerPage() int {
	lh := p.font * 1.2
	avail := p.h - 2*p.margin - lh*2 // sisakan ruang footer
	n := int(math.Floor(avail / lh))
	if n < 1 {
		n = 1
	}
	return n
}

func (p pdfPlan) contentStream(page []string, pageNo, pages int) string {
	var b strings.Builder
	lh := p.font * 1.2
	x, y := p.margin, p.h-p.margin-p.font
	for _, ln := range page {
		fmt.Fprintf(&b, "BT /F1 %s Tf %s %s Td (%s) Tj ET\n", pdfNum(p.font), pdfNum(x), pdfNum(y), pdfEsc(ln))
		y -= lh
	}
	foot := fmt.Sprintf("Halaman %d / %d", pageNo, pages)
	fx := p.w/2 - float64(len(foot))*p.font*courierEm/2
	fmt.Fprintf(&b, "BT /F1 %s Tf %s %s Td (%s) Tj ET\n", pdfNum(p.font*0.8), pdfNum(fx), pdfNum(p.margin), pdfEsc(foot))
	return b.String()
}

// pdfPlanFor: validasi opsi; font 0 → otomatis dari lebar kolom laporan.
func pdfPlanFor(o pdfOpts, layoutTotal int) pdfPlan {
	w, h := pdfPageSize(o.Paper)
	if o.Orient == "landscape" {
		w, h = h, w
	}
	m := math.Min(math.Max(o.Margin, pdfMarginMin), pdfMarginMax) * 72
	font := o.Font
	if font <= 0 {
		font = (w - 2*m) / (courierEm * float64(max(1, layoutTotal)))
	}
	font = math.Min(math.Max(font, pdfFontMin), pdfFontMax)
	return pdfPlan{w: w, h: h, margin: m, font: font}
}

// pdfPages: potong teks laporan (halaman dipisah \f) menjadi halaman PDF.
func pdfPages(text string, p pdfPlan) [][]string {
	lpp := p.linesPerPage()
	var out [][]string
	for _, chunk := range strings.Split(text, "\f") {
		lines := strings.Split(strings.TrimPrefix(strings.TrimRight(chunk, "\n"), "\n"), "\n")
		for len(lines) > 0 {
			k := min(lpp, len(lines))
			out = append(out, lines[:k])
			lines = lines[k:]
		}
	}
	if len(out) == 0 {
		out = [][]string{{""}}
	}
	return out
}

// buildPDF: halaman teks → dokumen PDF (Courier, footer nomor halaman).
func buildPDF(pages [][]string, p pdfPlan) []byte {
	var b bytes.Buffer
	b.WriteString("%PDF-1.4\n")
	off := make([]int, 0, 2*len(pages)+3)
	obj := func(body string) {
		off = append(off, b.Len())
		fmt.Fprintf(&b, "%d 0 obj\n%s\nendobj\n", len(off), body)
	}
	n := len(pages)
	kids := make([]string, n)
	for i := range kids {
		kids[i] = strconv.Itoa(5+2*i) + " 0 R"
	}
	obj("<< /Type /Catalog /Pages 2 0 R >>")
	obj("<< /Type /Pages /Kids [" + strings.Join(kids, " ") + "] /Count " + strconv.Itoa(n) + " >>")
	obj("<< /Type /Font /Subtype /Type1 /BaseFont /Courier /Encoding /WinAnsiEncoding >>")
	for i, pg := range pages {
		cs := p.contentStream(pg, i+1, n)
		obj("<< /Length " + strconv.Itoa(len(cs)) + " >>\nstream\n" + cs + "endstream")
		obj("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 " + pdfNum(p.w) + " " + pdfNum(p.h) +
			"] /Resources << /Font << /F1 3 0 R >> >> /Contents " + strconv.Itoa(4+2*i) + " 0 R >>")
	}
	xref := b.Len()
	total := 3 + 2*n
	fmt.Fprintf(&b, "xref\n0 %d\n0000000000 65535 f \n", total+1)
	for _, o := range off {
		fmt.Fprintf(&b, "%010d 00000 n \n", o)
	}
	fmt.Fprintf(&b, "trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n", total+1, xref)
	return b.Bytes()
}

// pdfNum: angka PDF — 2 desimal, hindari notasi ilmiah.
func pdfNum(v float64) string { return strconv.FormatFloat(v, 'f', 2, 64) }

// pdfEsc: escape literal PDF; karakter di luar Latin-1 → '?' (Courier base-14).
func pdfEsc(s string) string {
	var b strings.Builder
	for _, r := range s {
		switch {
		case r == '\\' || r == '(' || r == ')':
			b.WriteByte('\\')
			b.WriteRune(r)
		case r < 32:
			b.WriteByte(' ')
		case r > 255:
			b.WriteByte('?')
		default:
			b.WriteRune(r)
		}
	}
	return b.String()
}
