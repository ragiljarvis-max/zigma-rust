package exporter

// report.go — ekspor .xlsx laporan mutasi stock per cell.
// Dua bentuk: sheet LAPORAN berhias (blok per cell → Sub Total → KPI cell →
// Grand Total) dan sheet DATA plain (13 kolom apa adanya). Keduanya bisa
// "semua cell turun" (satu sheet) atau "1 cell = 1 sheet" (PerSheet).

import (
	"strings"

	"github.com/xuri/excelize/v2"
)

// ReportRow satu baris data laporan.
type ReportRow struct {
	Cell, ItemName, Brand, Lot        string
	SaldoAwal, HP, Spb, TacIn, TacOut int
	SaldoAkhir                        int
}

// ReportKPI label + nilai (nilai sudah diformat, "-" bila kapasitas belum diisi).
type ReportKPI struct {
	Label string
	Value string
}

// ReportBlock satu cell: baris, sub total, KPI cell.
type ReportBlock struct {
	Cell string
	Rows []ReportRow
	Sub  [6]int
	KPIs []ReportKPI
}

// ReportData seluruh laporan. PerSheet true → satu sheet per cell + sheet TOTAL.
type ReportData struct {
	Title, Archive, Period, Version string
	Blocks                          []ReportBlock
	GrandRows                       int
	PerSheet                        bool
}

var reportHeader = []string{"Cell", "Item Name", "M", "Lot", "S.Awal", "HP", "Spb", "T.in", "T.Out", "S.Akhir"}

// sheetBanned: karakter yang tidak boleh ada di nama sheet Excel.
var sheetBanned = strings.NewReplacer(":", "", "\\", "", "/", "", "?", "", "*", "", "[", "", "]", "")

// sheetName: nama sheet aman Excel — buang karakter terlarang, cap 31 rune,
// buang apostrof tepi, unik (case-insensitive, pakai `used` untuk mendaftar).
func sheetName(base string, used map[string]bool) string {
	s := strings.TrimSpace(sheetBanned.Replace(base))
	s = strings.Trim(s, "'")
	if s == "" {
		s = "SHEET"
	}
	r := []rune(s)
	if len(r) > 31 {
		r = r[:31]
	}
	name := string(r)
	low := strings.ToLower(name)
	if !used[low] {
		used[low] = true
		return name
	}
	for n := 2; ; n++ {
		suf := "-" + itoa(n)
		keep := 31 - len([]rune(suf))
		if keep > len(r) {
			keep = len(r)
		}
		cand := strings.TrimRight(string(r[:keep]), "'") + suf
		if !used[strings.ToLower(cand)] {
			used[strings.ToLower(cand)] = true
			return cand
		}
	}
}

func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	var b [20]byte
	i := len(b)
	for n > 0 {
		i--
		b[i] = byte('0' + n%10)
		n /= 10
	}
	return string(b[i:])
}

// reportStyles: style yang dipakai blok laporan (dibuat sekali per workbook).
type reportStyles struct {
	bold, center, shade int
}

func newReportStyles(f *excelize.File) reportStyles {
	bold, _ := f.NewStyle(&excelize.Style{Font: &excelize.Font{Bold: true}})
	center, _ := f.NewStyle(&excelize.Style{Alignment: &excelize.Alignment{Horizontal: "center"}})
	shade, _ := f.NewStyle(&excelize.Style{Font: &excelize.Font{Bold: true},
		Fill: excelize.Fill{Type: "pattern", Color: []string{"#EEEEEE"}, Pattern: 1}})
	return reportStyles{bold: bold, center: center, shade: shade}
}

// writeReportBlock: satu blok cell (judul + header kolom + baris + Sub Total +
// KPI) di sheet mulai dari row; kembalikan row berikutnya.
func writeReportBlock(f *excelize.File, sheet string, row int, b ReportBlock, st reportStyles) int {
	set := func(col int, v any, style ...int) {
		cell, _ := excelize.CoordinatesToCellName(col, row)
		_ = f.SetCellValue(sheet, cell, v)
		for _, s := range style {
			_ = f.SetCellStyle(sheet, cell, cell, s)
		}
	}
	set(1, "CELL: "+b.Cell, st.bold)
	row++
	for i, h := range reportHeader {
		set(i+1, h, st.bold, st.center)
	}
	row++
	for _, r := range b.Rows {
		set(1, r.Cell)
		set(2, r.ItemName)
		set(3, r.Brand)
		set(4, r.Lot)
		set(5, r.SaldoAwal)
		set(6, r.HP)
		set(7, r.Spb)
		set(8, r.TacIn)
		set(9, r.TacOut)
		set(10, r.SaldoAkhir)
		row++
	}
	set(1, "Sub Total", st.bold)
	for i, v := range b.Sub {
		set(5+i, v, st.bold)
	}
	row++
	for _, k := range b.KPIs {
		set(2, k.Label)
		set(5, k.Value)
		row++
	}
	return row + 1 // baris kosong pemisah blok
}

func reportWidths(f *excelize.File, sheet string) {
	widths := map[string]float64{"A": 12, "B": 38, "C": 6, "D": 14, "E": 11, "F": 11, "G": 11, "H": 11, "I": 11, "J": 11}
	for col, w := range widths {
		_ = f.SetColWidth(sheet, col, col, w)
	}
	_ = f.SetPageLayout(sheet, &excelize.PageLayoutOptions{Orientation: strPtr("portrait"), FitToWidth: intPtr(1)})
	_ = f.SetSheetProps(sheet, &excelize.SheetPropsOptions{FitToPage: boolPtr(true)})
	_ = f.SetSheetView(sheet, 0, &excelize.ViewOptions{ShowGridLines: boolPtr(false)})
}

// BuildReport: workbook LAPORAN. PerSheet → satu sheet per cell + sheet TOTAL.
func BuildReport(d ReportData) (*excelize.File, error) {
	f := excelize.NewFile()
	st := newReportStyles(f)

	if d.PerSheet && len(d.Blocks) > 0 {
		used := map[string]bool{"sheet1": true} // Sheet1 bawaan excelize, dihapus di akhir
		for _, b := range d.Blocks {
			name := sheetName(b.Cell, used)
			if _, err := f.NewSheet(name); err != nil {
				return nil, err
			}
			writeReportBlock(f, name, 1, b, st)
			reportWidths(f, name)
		}
		total := sheetName("TOTAL", used)
		if _, err := f.NewSheet(total); err != nil {
			return nil, err
		}
		row := 1
		set := func(col int, v any, style ...int) {
			cell, _ := excelize.CoordinatesToCellName(col, row)
			_ = f.SetCellValue(total, cell, v)
			for _, s := range style {
				_ = f.SetCellStyle(total, cell, cell, s)
			}
		}
		set(1, "GRAND TOTAL", st.bold)
		row++
		set(1, "Arsip: "+d.Archive+"    Periode: "+d.Period)
		row++
		set(1, "Total Baris", st.bold)
		set(5, d.GrandRows, st.bold, st.shade)
		reportWidths(f, total)
		_ = f.DeleteSheet("Sheet1")
		return f, nil
	}

	const sheet = "LAPORAN"
	_ = f.SetSheetName("Sheet1", sheet)

	row := 1
	set := func(col int, v any, style ...int) {
		cell, _ := excelize.CoordinatesToCellName(col, row)
		_ = f.SetCellValue(sheet, cell, v)
		for _, s := range style {
			_ = f.SetCellStyle(sheet, cell, cell, s)
		}
	}

	title := d.Title
	if title == "" {
		title = "LAPORAN MUTASI STOCK PER CELL"
	}
	set(1, title, st.bold)
	row++
	set(1, "Arsip: "+d.Archive+"    Periode: "+d.Period)
	row++
	if d.Version != "" {
		set(1, "ZIGMA-go v"+d.Version)
		row++
	}
	row++

	for _, b := range d.Blocks {
		row = writeReportBlock(f, sheet, row, b, st)
	}

	set(1, "GRAND TOTAL", st.bold)
	set(2, "Total Baris", st.bold)
	set(5, d.GrandRows, st.bold, st.shade)

	reportWidths(f, sheet)
	_ = f.SetPanes(sheet, &excelize.Panes{Freeze: true, YSplit: 1})
	return f, nil
}

func intPtr(i int) *int       { return &i }
func strPtr(s string) *string { return &s }

// PlainRow satu baris data apa adanya (13 kolom, sama dengan tabel Eksplorasi Data).
type PlainRow struct {
	Src                                                   int
	Cell, ItemName, Brand, Lot, Size                      string
	SaldoAwal, HP, Spb, TacIn, TacOut, SaldoAkhir, TotalP int
}

// PlainData seluruh baris laporan tanpa blok/KPI. PerSheet → satu sheet per cell.
type PlainData struct {
	Archive, Period, Version string
	Rows                     []PlainRow
	PerSheet                 bool
}

var plainHeader = []string{"Src", "Cell", "Item Name", "M", "Lot", "Ukuran",
	"S.Awal", "HP", "Spb", "T.in", "T.Out", "S.Akhir", "Total P"}

// writePlainRows: 13 kolom + header bold + freeze + autofilter di sheet.
func writePlainRows(f *excelize.File, sheet string, rows []PlainRow, bold, num int) {
	for i, h := range plainHeader {
		cell, _ := excelize.CoordinatesToCellName(i+1, 1)
		_ = f.SetCellValue(sheet, cell, h)
		_ = f.SetCellStyle(sheet, cell, cell, bold)
	}
	for r, row := range rows {
		vals := []any{row.Src, row.Cell, row.ItemName, row.Brand, row.Lot, row.Size,
			row.SaldoAwal, row.HP, row.Spb, row.TacIn, row.TacOut, row.SaldoAkhir, row.TotalP}
		for c, v := range vals {
			cell, _ := excelize.CoordinatesToCellName(c+1, r+2)
			_ = f.SetCellValue(sheet, cell, v)
			if c >= 6 {
				_ = f.SetCellStyle(sheet, cell, cell, num)
			}
		}
	}
	last, _ := excelize.CoordinatesToCellName(len(plainHeader), len(rows)+1)
	_ = f.AutoFilter(sheet, "A1:"+last, []excelize.AutoFilterOptions{})
	_ = f.SetPanes(sheet, &excelize.Panes{Freeze: true, YSplit: 1})
	_ = f.SetColWidth(sheet, "A", "F", 12)
	_ = f.SetColWidth(sheet, "C", "C", 38)
	_ = f.SetPageLayout(sheet, &excelize.PageLayoutOptions{Orientation: strPtr("landscape"), FitToWidth: intPtr(1)})
	_ = f.SetSheetProps(sheet, &excelize.SheetPropsOptions{FitToPage: boolPtr(true)})
}

// BuildReportPlain: workbook plain — satu sheet DATA, atau satu sheet per cell.
func BuildReportPlain(d PlainData) (*excelize.File, error) {
	f := excelize.NewFile()
	bold, _ := f.NewStyle(&excelize.Style{Font: &excelize.Font{Bold: true}})
	num, _ := f.NewStyle(&excelize.Style{Alignment: &excelize.Alignment{Horizontal: "right"}})

	if d.PerSheet && len(d.Rows) > 0 {
		// Kelompokkan per cell, urut kemunculan pertama.
		var order []string
		byCell := map[string][]PlainRow{}
		for _, r := range d.Rows {
			if _, ok := byCell[r.Cell]; !ok {
				order = append(order, r.Cell)
			}
			byCell[r.Cell] = append(byCell[r.Cell], r)
		}
		used := map[string]bool{"sheet1": true} // Sheet1 bawaan excelize, dihapus di akhir
		for _, cell := range order {
			name := sheetName(cell, used)
			if _, err := f.NewSheet(name); err != nil {
				return nil, err
			}
			writePlainRows(f, name, byCell[cell], bold, num)
		}
		_ = f.DeleteSheet("Sheet1")
		return f, nil
	}

	const sheet = "DATA"
	_ = f.SetSheetName("Sheet1", sheet)
	writePlainRows(f, sheet, d.Rows, bold, num)
	return f, nil
}
