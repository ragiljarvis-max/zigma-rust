package main

// report.go — renderer "Laporan Mutasi Stock Per Cell" (dot-matrix, teks fixed-width).
// Blok per cell: baris data → Sub Total → blok KPI cell. Grand total = jumlah baris saja.
// Kolom Cell dibuang dari baris data — judul blok "CELL: xxx" yang menggantikan,
// jadi kolom Item Name dapat selebar mungkin (nama item hingga ±42 char).

import (
	"math"
	"sort"
	"strconv"
	"strings"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

const reportLinesPerPage = 60

// reportHeaders: 9 kolom (Cell hanya di judul blok).
var reportHeaders = []string{"Item Name", "M", "Lot", "S.Awal", "HP", "Spb", "T.in", "T.Out", "S.Akhir"}

// reportPapers: kertas → lebar cetak (inci) yang aman; 0,25" per sisi tidak bisa dicetak.
var reportPapers = []struct {
	id, label string
	inch      float64
}{
	{"letter8", "Letter 8×11", 7.5},
	{"letter85", "Letter 8½×11", 8.0},
	{"a4", "A4", 7.77},
}

// reportCPI: pitch (char per inci) yang didukung UI + endpoint.
var reportCPI = []int{10, 12, 13, 15, 17, 18, 20, 24}

type reportLayout struct {
	id          string
	total, numw int
	mW, lotW    int
	two         bool
	extra       int // sisa budget kertas×cpi → dialihkan ke kolom Item Name
}

var reportLayouts = []reportLayout{
	{id: "wide", total: 127, numw: 8, mW: 3, lotW: 7},
	{id: "normal", total: 111, numw: 8, mW: 3, lotW: 7},
	{id: "compact", total: 96, numw: 8, mW: 3, lotW: 7},
	{id: "elite", total: 90, numw: 8, mW: 3, lotW: 7},
	{id: "dua-baris", total: 70, numw: 10, mW: 3, lotW: 6, two: true},
}

// reportRightMargin: sisa ruang di kanan supaya kolom terakhir (S.Akhir) tidak
// terpotong. Preset dihitung pas-pasan (total == budget kertas×cpi), jadi tanpa
// margin karakter terakhir duduk tepat di tepi cetak dan hilang di PDF/printer.
const reportRightMargin = 2

// pickLayout: preset terlebar yang muat di budget kertas×cpi (urut mengecil).
func pickLayout(paper string, cpi int) reportLayout {
	inch := reportPapers[0].inch
	for _, p := range reportPapers {
		if p.id == paper {
			inch = p.inch
			break
		}
	}
	budget := int(inch * float64(cpi))
	for _, l := range reportLayouts {
		if l.total <= budget {
			l.extra = budget - l.total
			return l
		}
	}
	return reportLayouts[len(reportLayouts)-1]
}

// itemW: lebar kolom Item Name. Sisa: 3 (M) + lotW + 6×numw (angka) + 8 pemisah (9 kolom).
// Margin kanan diambil dari sini — Item Name satu-satunya kolom yang punya
// kelonggaran — sehingga preset tetap terpilih dan S.Akhir tidak terpotong.
func (l reportLayout) itemW() int {
	if l.two {
		return l.total + l.extra - l.mW - l.lotW - 2 - reportRightMargin
	}
	return l.total + l.extra - (l.mW + l.lotW + 6*l.numw + 8) - reportRightMargin
}

type reportKPI struct {
	Label string
	Value string
}

type reportBlock struct {
	Cell string
	Rows []calc.RowResult
	Sub  [6]int
	KPIs []reportKPI
}

// buildReportBlocks: kelompokkan baris per cell (urut nama cell) + Sub Total + KPI cell.
func buildReportBlocks(rows []calc.RowResult, params calc.Params) []reportBlock {
	byCell := map[string][]calc.RowResult{}
	for _, r := range rows {
		byCell[r.Cell] = append(byCell[r.Cell], r)
	}
	names := make([]string, 0, len(byCell))
	for c := range byCell {
		names = append(names, c)
	}
	sort.Strings(names)

	var blocks []reportBlock
	for _, cell := range names {
		cr := byCell[cell]
		b := reportBlock{Cell: cell, Rows: cr}
		for _, r := range cr {
			b.Sub[0] += r.SaldoAwal
			b.Sub[1] += r.ReceiptHP
			b.Sub[2] += r.Spb
			b.Sub[3] += r.TacIn
			b.Sub[4] += r.TacOut
			b.Sub[5] += r.SaldoCalc
		}
		s := calc.ComputeSummary(cr, params.ScopeCells([]string{cell}))
		known := s.CapacityKnown
		b.KPIs = []reportKPI{
			{"Total Kapasitas (Pallet)", kpiInt(s.CapacityPallet, known)},
			{"Terisi (Pallet)", kpiInt(float64(s.Filled), true)},
			{"Rata - Rata HP (Pallet)", kpiInt(s.AvgHP, true)},
			{"Rata - Rata Pengambilan (Pallet)", kpiInt(s.AvgPickup, true)},
			{"Kapasitas Tersedia (Pallet)", kpiInt(s.Available, known)},
			{"Estimasi Penuh (Hari)", kpiInt(s.Days, known)},
			{"Pemasukan Bersih (Pallet)", kpiInt(s.Net, known)},
			{"Total Baris", strconv.Itoa(len(cr))},
		}
		blocks = append(blocks, b)
	}
	return blocks
}

// kpiInt: nilai KPI sebagai bilangan bulat; unknown → "-".
func kpiInt(v float64, known bool) string {
	if !known {
		return "-"
	}
	return strconv.Itoa(int(math.Round(v)))
}

func padRight(s string, w int) string {
	r := []rune(s)
	if len(r) > w {
		return string(r[:w]) // potong keras: printer dot-matrix tak punya elipsis
	}
	return s + strings.Repeat(" ", w-len(r))
}

func padLeft(s string, w int) string {
	r := []rune(s)
	if len(r) > w {
		return string(r[max(0, len(r)-w):])
	}
	return strings.Repeat(" ", w-len(r)) + s
}

func max(a, b int) int {
	if a > b {
		return a
	}
	return b
}

// wrapLabel: potong label header ke beberapa baris selebar w.
func wrapLabel(label string, w int) []string {
	words := strings.Fields(label)
	if len(words) == 0 {
		return []string{""}
	}
	var lines []string
	cur := ""
	for _, wd := range words {
		for len([]rune(wd)) > w { // kata terlalu panjang: potong keras
			if cur != "" {
				lines = append(lines, cur)
				cur = ""
			}
			lines = append(lines, string([]rune(wd)[:w]))
			wd = string([]rune(wd)[w:])
		}
		if cur == "" {
			cur = wd
		} else if len([]rune(cur))+1+len([]rune(wd)) <= w {
			cur += " " + wd
		} else {
			lines = append(lines, cur)
			cur = wd
		}
	}
	if cur != "" {
		lines = append(lines, cur)
	}
	return lines
}

// headerBlock: baris header kolom (boleh wrap), selebar total preset.
func (l reportLayout) headerBlock() []string {
	if l.two {
		// Baris 1: Item Name · M · Lot; baris 2: enam angka rata kanan ke kolom total.
		top := padRight(reportHeaders[0], l.itemW()) + " " +
			padRight(reportHeaders[1], l.mW) + " " + padRight(reportHeaders[2], l.lotW)
		return []string{top, l.numsHeader()}
	}
	wraps := make([][]string, len(reportHeaders))
	widths := l.widths()
	n := 1
	for i, h := range reportHeaders {
		wraps[i] = wrapLabel(h, widths[i])
		if len(wraps[i]) > n {
			n = len(wraps[i])
		}
	}
	var out []string
	for line := 0; line < n; line++ {
		parts := make([]string, len(reportHeaders))
		for i := range reportHeaders {
			txt := ""
			if line < len(wraps[i]) {
				txt = wraps[i][line]
			}
			if i >= 3 { // enam kolom angka rata kanan
				parts[i] = padLeft(txt, widths[i])
			} else {
				parts[i] = padRight(txt, widths[i])
			}
		}
		out = append(out, strings.Join(parts, " "))
	}
	return out
}

// numsHeader: header enam kolom angka, rata kanan ke kolom total (mode dua baris).
func (l reportLayout) numsHeader() string {
	var parts []string
	for _, h := range reportHeaders[3:] {
		parts = append(parts, padLeft(h, l.numw))
	}
	return padLeft(strings.Join(parts, " "), l.lineW())
}

// widths: [item, m, lot, lalu 6 kolom angka].
func (l reportLayout) widths() []int {
	w := []int{l.itemW(), l.mW, l.lotW}
	for i := 0; i < 6; i++ {
		w = append(w, l.numw)
	}
	return w
}

// rowLine: satu baris data (mode satu baris). Mode dua baris: hanya item+m+lot.
func (l reportLayout) rowLine(item, brand, lot string, nums [6]int) string {
	if l.two {
		return padRight(item, l.itemW()) + " " + padRight(brand, l.mW) + " " + padRight(lot, l.lotW)
	}
	w := l.widths()
	parts := []string{padRight(item, w[0]), padRight(brand, w[1]), padRight(lot, w[2])}
	for i, n := range nums {
		parts = append(parts, padLeft(strconv.Itoa(n), w[3+i]))
	}
	return strings.Join(parts, " ")
}

// rowLines: baris data dengan Item Name di-wrap (bukan dipotong) ke baris
// lanjutan selebar kolom Item Name. Angka hanya di baris pertama supaya kolom
// angka tetap lurus; baris lanjutan hanya berisi sisa nama item.
func (l reportLayout) rowLines(item, brand, lot string, nums [6]int) []string {
	chunks := wrapText(item, l.itemW())
	out := []string{l.rowLine(chunks[0], brand, lot, nums)}
	for _, c := range chunks[1:] {
		if l.two {
			out = append(out, padRight(c, l.itemW()))
			continue
		}
		parts := []string{padRight(c, l.itemW()), padRight("", l.mW), padRight("", l.lotW)}
		for i := 0; i < 6; i++ {
			parts = append(parts, padRight("", l.numw))
		}
		out = append(out, strings.TrimRight(strings.Join(parts, " "), " "))
	}
	return out
}

// wrapText: pecah teks jadi potongan selebar w, usahakan potong di spasi.
// Kata yang lebih panjang dari w dipotong paksa (dot-matrix tanpa elipsis).
func wrapText(s string, w int) []string {
	if w < 1 {
		w = 1
	}
	r := []rune(strings.TrimSpace(s))
	if len(r) == 0 {
		return []string{""}
	}
	var out []string
	for len(r) > w {
		cut := w
		if i := strings.LastIndexByte(string(r[:w]), ' '); i > 0 {
			cut = i
		}
		out = append(out, strings.TrimRight(string(r[:cut]), " "))
		r = []rune(strings.TrimLeft(string(r[cut:]), " "))
	}
	out = append(out, string(r))
	return out
}

// lineW: lebar baris efektif (total preset dikurangi margin kanan). Semua baris
// memakai lebar ini supaya angka rata kanan konsisten dengan header.
func (l reportLayout) lineW() int {
	w := l.total + l.extra - reportRightMargin
	if w < 1 {
		return l.total + l.extra
	}
	return w
}

// numsLine: enam angka rata kanan ke lebar baris (baris kedua mode dua baris).
func (l reportLayout) numsLine(nums [6]int) string {
	var parts []string
	for _, n := range nums {
		parts = append(parts, padLeft(strconv.Itoa(n), l.numw))
	}
	return padLeft(strings.Join(parts, " "), l.lineW())
}

// subTotalLine: label di kolom Item Name, angka pada kolom yang sama dengan baris data.
func (l reportLayout) subTotalLine(sub [6]int) string {
	if l.two {
		label := "Sub Total"
		return "  " + label + " " + strings.Repeat("-", max(1, l.lineW()-len(label)-3)) + "\n" + l.numsLine(sub)
	}
	return l.rowLine("Sub Total", "", "", sub)
}

func (l reportLayout) kpiLine(label, value string) string {
	lw := 34
	if l.total+l.extra < 60 {
		lw = 28
	}
	if len([]rune(label)) > lw {
		label = string([]rune(label)[:lw])
	}
	return "  " + padRight(label, lw) + ": " + value
}

// renderReport: susun seluruh halaman; header kolom di halaman pertama + diulang
// tiap halaman berikutnya, FF+newline antar halaman.
func renderReport(archiveName, period string, blocks []reportBlock, l reportLayout, lines bool) string {
	var body []string
	total := 0
	for _, b := range blocks {
		if len(body) > 0 {
			body = append(body, "")
		}
		body = append(body, "CELL: "+b.Cell)
		for _, r := range b.Rows {
			var nums [6]int
			nums[0], nums[1], nums[2] = r.SaldoAwal, r.ReceiptHP, r.Spb
			nums[3], nums[4], nums[5] = r.TacIn, r.TacOut, r.SaldoCalc
			body = append(body, l.rowLines(r.ItemName, r.BrandCode, r.Lot, nums)...)
			total++
		}
		body = append(body, l.subTotalLine(b.Sub))
		if lines {
			body = append(body, "  "+strings.Repeat("-", max(10, l.lineW()-2)))
		}
		body = append(body, "")
		for _, k := range b.KPIs {
			body = append(body, l.kpiLine(k.Label, k.Value))
		}
		if lines {
			body = append(body, "  "+strings.Repeat("-", max(10, l.lineW()-2)))
		}
	}
	body = append(body, "")
	body = append(body, "GRAND TOTAL")
	body = append(body, l.kpiLine("Total Baris", strconv.Itoa(total)))

	// Judul dokumen (halaman pertama) + header kolom wajib tampil di halaman pertama.
	title := []string{
		center("LAPORAN MUTASI STOCK PER CELL", l.total),
		center("Arsip: "+archiveName+"    Periode: "+period, l.total),
		"",
	}
	hdr := l.headerBlock()

	var pages []string
	var cur []string
	cur = append(cur, title...)
	cur = append(cur, hdr...)
	for _, ln := range body {
		if len(cur) >= reportLinesPerPage {
			pages = append(pages, strings.Join(cur, "\n"))
			cur = append([]string{}, hdr...)
		}
		cur = append(cur, ln)
	}
	if len(cur) > 0 {
		pages = append(pages, strings.Join(cur, "\n"))
	}
	return strings.Join(pages, "\f\n") + "\f"
}

func center(s string, w int) string {
	r := []rune(s)
	if len(r) >= w {
		return string(r[:w])
	}
	pad := (w - len(r)) / 2
	return strings.Repeat(" ", pad) + s
}

// reportTitlePeriod: label periode dari arsip (bisa di-override dari date picker UI).
func reportTitlePeriod(start, end string) string {
	s := strings.TrimSpace(start)
	e := strings.TrimSpace(end)
	switch {
	case s == "" && e == "":
		return "-"
	case e == "":
		return s
	case s == "":
		return e
	default:
		return s + " s/d " + e
	}
}

// buildTestBlocks: halaman uji cetak — 2 baris sintetis + Sub Total + KPI + Grand Total.
// Tak butuh arsip: cukup memastikan printer dapat kertas & pitch (cpi) benar.
func buildTestBlocks() []reportBlock {
	const cell = "UJI-CELL"
	p := calc.DefaultParams()
	p.CellRows = map[string]int{cell: 20}
	p.CellSizeRows = map[string]map[string]int{cell: {"30X30": 20}}
	rows := []calc.RowResult{
		{RowInput: calc.RowInput{SourceRow: 1, Cell: cell, ItemName: "BARIS UJI CETAK 1",
			Brand: "M", Lot: "L-001", SaldoAwal: 100, ReceiptHP: 50, Spb: 10, TacIn: 20, TacOut: 30, SaldoAkhir: 130}},
		{RowInput: calc.RowInput{SourceRow: 2, Cell: cell, ItemName: "BARIS UJI CETAK 2",
			Brand: "M", Lot: "L-002", SaldoAwal: 200, ReceiptHP: 25, Spb: 5, TacIn: 10, TacOut: 15, SaldoAkhir: 215}},
	}
	for i := range rows {
		rows[i].BrandCode = rows[i].Brand
		rows[i].SaldoCalc = rows[i].SaldoAkhir
		rows[i].SizeKey = "30X30"
	}
	return buildReportBlocks(rows, p)
}
