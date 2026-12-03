package exporter

import (
	"fmt"
	"sort"
	"strings"

	"github.com/xuri/excelize/v2"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

type Row struct {
	Cell       string
	ItemName   string
	Brand      string
	Lot        string
	SizeKey    string
	SaldoAwal  int
	HasilProd  int
	Spb        int
	TacIn      int
	TacOut     int
	SaldoAkhir int
	TotalP     int
	Mismatch   bool
}

// BeforeRow adalah satu baris sheet BEFORE (layout v1, 32 kolom).
type BeforeRow struct {
	IoID, Unit, Cell, IoValue, SubIoID, AtID      string
	ItemCode, ItemName, TagNo, Brand, TileType    string
	SizeRaw, Lot                                  string
	SaldoAwal, ReceiptHP, InterOrgIn, InterOrgOut int
	Issuing, HasilProduksi, KoreksiHP, Pemakaian  int
	KoreksiPemakaian, TransferHP                  int
	Bpb, Bpr, Adjustment, Spb, TacIn, TacOut      int
	ShipConfirm, Other, SaldoAkhir                int
}

type Options struct {
	ArchiveName string
	Period      string
	Mode        string
	Version     string
	Before      []BeforeRow
}

func Build(rows []Row, p calc.Params, s calc.Summary, opt Options) (*excelize.File, error) {
	f := excelize.NewFile()

	if strings.EqualFold(opt.Mode, "per-cell") {
		groups, order := groupByCell(rows)
		for i, cell := range order {
			name := sheetNameForCell(cell)
			if i == 0 {
				f.SetSheetName("Sheet1", name)
			} else {
				if _, err := f.NewSheet(name); err != nil {
					return nil, err
				}
			}
			if err := writeAfterSheet(f, name, groups[cell], p); err != nil {
				return nil, err
			}
		}
	} else {
		f.SetSheetName("Sheet1", "AFTER")
		if err := writeAfterSheet(f, "AFTER", rows, p); err != nil {
			return nil, err
		}
	}

	if len(opt.Before) > 0 {
		if strings.EqualFold(opt.Mode, "per-cell") {
			// Sheet BEFORE tunggal (kolom cell tetap ada) agar tidak meledak.
			if _, err := f.NewSheet("BEFORE"); err != nil {
				return nil, err
			}
			writeBeforeSheet(f, "BEFORE", opt.Before)
		} else if _, err := f.NewSheet("BEFORE"); err != nil {
			return nil, err
		} else {
			writeBeforeSheet(f, "BEFORE", opt.Before)
		}
	}

	if _, err := f.NewSheet("PARAMETER"); err != nil {
		return nil, err
	}
	writeParameter(f, p)
	if _, err := f.NewSheet("RINGKASAN"); err != nil {
		return nil, err
	}
	writeSummary(f, s)
	if _, err := f.NewSheet("KUALITAS"); err != nil {
		return nil, err
	}
	writeQuality(f, rows)

	if err := f.SetCalcProps(&excelize.CalcPropsOptions{FullCalcOnLoad: boolPtr(true)}); err != nil {
		return nil, err
	}
	return f, nil
}

func groupByCell(rows []Row) (map[string][]Row, []string) {
	groups := map[string][]Row{}
	var order []string
	for _, r := range rows {
		if _, ok := groups[r.Cell]; !ok {
			order = append(order, r.Cell)
		}
		groups[r.Cell] = append(groups[r.Cell], r)
	}
	sort.Strings(order)
	return groups, order
}

func sheetNameForCell(cell string) string {
	name := "AFTER_" + strings.ReplaceAll(cell, " ", "_")
	if len([]rune(name)) > 31 {
		name = string([]rune(name)[:31])
	}
	return name
}

// beforeHeader adalah 32 kolom layout v1.
var beforeHeader = []string{
	"Io Id", "Nama Unit", "Nama Cell", "Io Value", "Sub Io Id", "At Id",
	"Item Code", "Item Name", "Tag No", "M", "T", "Ukuran", "Lot Number",
	"Saldo Awal", "Receipt Hasil Produksi", "Inter Org In", "Inter Org Out", "Issuing",
	"Hasil Produksi", "Koreksi Hasil Produksi", "Pemakaian Produksi",
	"Koreksi Pemakaian Produksi", "Transfer Hasil Produksi", "Bpb", "Bpr", "Adjustment",
	"Spb", "Tac In", "Tac Out", "Ship Confirm", "Other", "Saldo Akhir",
}

func writeBeforeSheet(f *excelize.File, sheet string, rows []BeforeRow) {
	for i, h := range beforeHeader {
		cell, _ := excelize.CoordinatesToCellName(i+1, 1)
		f.SetCellValue(sheet, cell, h)
	}
	for i, r := range rows {
		n := i + 2
		vals := []any{
			r.IoID, r.Unit, r.Cell, r.IoValue, r.SubIoID, r.AtID,
			r.ItemCode, r.ItemName, r.TagNo, r.Brand, r.TileType, r.SizeRaw, r.Lot,
			r.SaldoAwal, r.ReceiptHP, r.InterOrgIn, r.InterOrgOut, r.Issuing,
			r.HasilProduksi, r.KoreksiHP, r.Pemakaian, r.KoreksiPemakaian, r.TransferHP,
			r.Bpb, r.Bpr, r.Adjustment, r.Spb, r.TacIn, r.TacOut, r.ShipConfirm, r.Other, r.SaldoAkhir,
		}
		for j, v := range vals {
			cell, _ := excelize.CoordinatesToCellName(j+1, n)
			f.SetCellValue(sheet, cell, v)
		}
	}
	if len(rows) > 0 {
		_ = styleSheet(f, sheet, len(rows)+1)
	}
}

func writeAfterSheet(f *excelize.File, sheet string, rows []Row, p calc.Params) error {
	// Kolom "Nama Cell" ditaruh paling kiri (A) agar identitas cell tidak hilang
	// di mode combined; kolom lain bergeser +1, Total P pindah ke K.
	header := []string{"Nama Cell", "Item Name", "M", "Lot", "Saldo Awal", "Hasil Produksi", "Spb", "Tac In", "Tac Out", "Saldo Akhir", "Total P"}
	for i, h := range header {
		cell, _ := excelize.CoordinatesToCellName(i+1, 1)
		f.SetCellValue(sheet, cell, h)
	}
	lastRow := 1
	for i, r := range rows {
		rr := i + 2
		lastRow = rr
		f.SetCellValue(sheet, fmt.Sprintf("A%d", rr), r.Cell)
		f.SetCellValue(sheet, fmt.Sprintf("B%d", rr), r.ItemName)
		f.SetCellValue(sheet, fmt.Sprintf("C%d", rr), r.Brand)
		f.SetCellValue(sheet, fmt.Sprintf("D%d", rr), r.Lot)
		f.SetCellValue(sheet, fmt.Sprintf("E%d", rr), r.SaldoAwal)
		f.SetCellValue(sheet, fmt.Sprintf("F%d", rr), r.HasilProd)
		f.SetCellValue(sheet, fmt.Sprintf("G%d", rr), r.Spb)
		f.SetCellValue(sheet, fmt.Sprintf("H%d", rr), r.TacIn)
		f.SetCellValue(sheet, fmt.Sprintf("I%d", rr), r.TacOut)
		f.SetCellValue(sheet, fmt.Sprintf("J%d", rr), r.SaldoAkhir)
		isi := p.DusPerPallet[r.SizeKey]
		if isi <= 0 {
			isi = 1
		}
		f.SetCellFormula(sheet, fmt.Sprintf("K%d", rr), fmt.Sprintf("ROUNDUP(J%d/%d,0)", rr, isi))
	}
	totalRow := lastRow + 1
	f.SetCellValue(sheet, fmt.Sprintf("A%d", totalRow), "TOTAL")
	for _, col := range []string{"E", "F", "G", "H", "I", "J", "K"} {
		f.SetCellFormula(sheet, fmt.Sprintf("%s%d", col, totalRow), fmt.Sprintf("SUM(%s2:%s%d)", col, col, lastRow))
	}
	if err := styleSheet(f, sheet, lastRow); err != nil {
		return err
	}
	_ = f.SetColWidth(sheet, "A", "A", 22)
	_ = f.SetColWidth(sheet, "B", "B", 34)
	_ = f.SetColWidth(sheet, "C", "D", 8)
	_ = f.SetColWidth(sheet, "E", "K", 14)
	return nil
}

func boolPtr(b bool) *bool { return &b }

func writeParameter(f *excelize.File, p calc.Params) {
	sh := "PARAMETER"
	header := []string{"Ukuran", "Dus/Pallet", "Pallet/Baris", "Alokasi %", "Total Baris"}
	for i, h := range header {
		cell, _ := excelize.CoordinatesToCellName(i+1, 1)
		f.SetCellValue(sh, cell, h)
	}
	row := 2
	total := float64(p.TotalRows())
	for _, size := range []string{"30X30", "25X40", "40X40", "20X40", "30X60"} {
		alloc := p.RowAllocPct[size]
		if total > 0 {
			alloc = p.AllocRows(size) / total * 100
		}
		f.SetCellValue(sh, fmt.Sprintf("A%d", row), size)
		f.SetCellValue(sh, fmt.Sprintf("B%d", row), p.DusPerPallet[size])
		f.SetCellValue(sh, fmt.Sprintf("C%d", row), p.PalletsPerRow[size])
		f.SetCellValue(sh, fmt.Sprintf("D%d", row), alloc)
		row++
	}
	f.SetCellValue(sh, fmt.Sprintf("E2"), p.TotalRows())
	f.SetCellValue(sh, "A8", "CATATAN")
	f.SetCellValue(sh, "B8", "Ubah nilai di blok ini; Total P di sheet AFTER ikut berubah setelah recalc.")
}

func writeSummary(f *excelize.File, s calc.Summary) {
	sh := "RINGKASAN"
	kpis := [][2]any{
		{"Total Kapasitas (Pallet)", s.CapacityPallet},
		{"Terisi (Pallet)", s.Filled},
		{"Rata - Rata HP (Pallet)", s.AvgHP},
		{"Rata - Rata Pengambilan (P)", s.AvgPickup},
		{"Kapasitas Tersedia (P)", s.Available},
		{"Estimasi Penuh (Hari)", s.Days},
		{"Pemasukan Bersih (P)", s.Net},
		{"Total Baris", s.TotalRows},
	}
	for i, k := range kpis {
		f.SetCellValue(sh, fmt.Sprintf("A%d", i+2), k[0])
		f.SetCellValue(sh, fmt.Sprintf("B%d", i+2), k[1])
	}
	f.SetCellValue(sh, "D1", "Ukuran")
	f.SetCellValue(sh, "E1", "Pallet")
	f.SetCellValue(sh, "F1", "Dus")
	f.SetCellValue(sh, "G1", "Share Pallet %")
	f.SetCellValue(sh, "H1", "Kapasitas Pallet")
	for i, sr := range s.Sizes {
		r := i + 2
		f.SetCellValue(sh, fmt.Sprintf("D%d", r), sr.Size)
		f.SetCellValue(sh, fmt.Sprintf("E%d", r), sr.Pallets)
		f.SetCellValue(sh, fmt.Sprintf("F%d", r), sr.Dus)
		f.SetCellValue(sh, fmt.Sprintf("G%d", r), sr.SharePallet)
		f.SetCellValue(sh, fmt.Sprintf("H%d", r), sr.CapacityPallet)
	}
}

func writeQuality(f *excelize.File, rows []Row) {
	sh := "KUALITAS"
	f.SetCellValue(sh, "A1", "Cell")
	f.SetCellValue(sh, "B1", "Item Name")
	f.SetCellValue(sh, "C1", "Lot")
	f.SetCellValue(sh, "D1", "Saldo Akhir (file/hitungan)")
	r := 2
	for _, row := range rows {
		if !row.Mismatch {
			continue
		}
		f.SetCellValue(sh, fmt.Sprintf("A%d", r), row.Cell)
		f.SetCellValue(sh, fmt.Sprintf("B%d", r), row.ItemName)
		f.SetCellValue(sh, fmt.Sprintf("C%d", r), row.Lot)
		f.SetCellValue(sh, fmt.Sprintf("D%d", r), row.SaldoAkhir)
		r++
	}
	if r == 2 {
		f.SetCellValue(sh, "A2", "Tidak ada baris bermasalah.")
	}
}

func styleSheet(f *excelize.File, sheet string, lastRow int) error {
	headerStyle, err := f.NewStyle(&excelize.Style{
		Font:      &excelize.Font{Bold: true, Color: "FFFFFF"},
		Fill:      excelize.Fill{Type: "pattern", Pattern: 1, Color: []string{"B4552D"}},
		Alignment: &excelize.Alignment{Horizontal: "center", Vertical: "center"},
		Border:    thinBorder(),
	})
	if err != nil {
		return err
	}
	numStyle, err := f.NewStyle(&excelize.Style{NumFmt: 3, Border: thinBorder()})
	if err != nil {
		return err
	}
	bodyStyle, err := f.NewStyle(&excelize.Style{Border: thinBorder()})
	if err != nil {
		return err
	}
	_ = f.SetCellStyle(sheet, "A1", "K1", headerStyle)
	_ = f.SetCellStyle(sheet, "A2", fmt.Sprintf("K%d", lastRow), bodyStyle)
	_ = f.SetCellStyle(sheet, "E2", fmt.Sprintf("K%d", lastRow), numStyle)
	totalStyle, err := f.NewStyle(&excelize.Style{
		Font:   &excelize.Font{Bold: true},
		Fill:   excelize.Fill{Type: "pattern", Pattern: 1, Color: []string{"F3E9D8"}},
		Border: thinBorder(),
	})
	if err != nil {
		return err
	}
	tr := lastRow + 1
	_ = f.SetCellStyle(sheet, fmt.Sprintf("A%d", tr), fmt.Sprintf("K%d", tr), totalStyle)
	_ = f.SetPanes(sheet, &excelize.Panes{Freeze: true, Split: false, XSplit: 2, YSplit: 1, TopLeftCell: "C2", ActivePane: "bottomRight"})
	_ = f.AutoFilter(sheet, fmt.Sprintf("A1:K%d", lastRow), nil)
	return nil
}

func thinBorder() []excelize.Border {
	return []excelize.Border{
		{Type: "left", Color: "D8CFC0", Style: 1},
		{Type: "right", Color: "D8CFC0", Style: 1},
		{Type: "top", Color: "D8CFC0", Style: 1},
		{Type: "bottom", Color: "D8CFC0", Style: 1},
	}
}

func CSV(rows []Row) string {
	var b strings.Builder
	b.WriteString("Cell,Item Name,M,Lot,Saldo Awal,Hasil Produksi,Spb,Tac In,Tac Out,Saldo Akhir,Total P\n")
	for _, r := range rows {
		fmt.Fprintf(&b, "%s,%s,%s,%s,%d,%d,%d,%d,%d,%d,%d\n",
			csvSafe(r.Cell), csvSafe(r.ItemName), csvSafe(r.Brand), csvSafe(r.Lot),
			r.SaldoAwal, r.HasilProd, r.Spb, r.TacIn, r.TacOut, r.SaldoAkhir, r.TotalP)
	}
	return b.String()
}

func csvSafe(s string) string {
	if s == "" {
		return s
	}
	switch s[0] {
	case '=', '+', '-', '@':
		return "'" + s
	}
	if strings.ContainsAny(s, ",\"\n") {
		return `"` + strings.ReplaceAll(s, `"`, `""`) + `"`
	}
	return s
}
