package calc_test

import (
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
	"github.com/ragiljarvis-max/zigma-go/importer"
)

func TestMultiCellFixture(t *testing.T) {
	wb, err := importer.Import("../testdata/multicell.xlsx")
	if err != nil {
		t.Fatalf("import multicell: %v", err)
	}
	if len(wb.Rows) != 9 {
		t.Fatalf("rows = %d, mau 9", len(wb.Rows))
	}
	p := calc.DefaultParams()

	byCell := map[string]int{}
	var inputs []calc.RowInput
	for _, r := range wb.Rows {
		inputs = append(inputs, calc.RowInput{
			SourceRow: r.SourceRow, Cell: r.Cell, ItemCode: r.ItemCode, ItemName: r.ItemName,
			Brand: r.Brand, SizeRaw: r.SizeRaw, Lot: r.Lot,
			SaldoAwal: r.SaldoAwal, ReceiptHP: r.ReceiptHP, Spb: r.Spb,
			TacIn: r.TacIn, TacOut: r.TacOut, Adjustment: r.Adjustment, Bpr: r.Bpr, SaldoAkhir: r.SaldoAkhirFile,
			InterOrgIn: r.InterOrgIn, InterOrgOut: r.InterOrgOut, Issuing: r.Issuing,
			KoreksiHP: r.KoreksiHP, Pemakaian: r.Pemakaian, KoreksiPemakaian: r.KoreksiPemakaian,
			TransferHP: r.TransferHP, Bpb: r.Bpb, ShipConfirm: r.ShipConfirm, Other: r.Other,
		})
	}
	computed := calc.Compute(inputs, p)
	for _, c := range computed {
		byCell[c.Cell] += c.SaldoCalc
	}
	want := map[string]int{"PKF-FG21": 375, "PKF-FG22": 405, "PKF-FG23": 435}
	for cell, v := range want {
		if byCell[cell] != v {
			t.Errorf("cell %s dus = %d, mau %d", cell, byCell[cell], v)
		}
	}
	total := 0
	for _, v := range byCell {
		total += v
	}
	if total != 1215 {
		t.Errorf("grand total dus = %d, mau 1215", total)
	}

	s := calc.ComputeSummary(computed, p)
	if s.DusTotal != 1215 {
		t.Errorf("summary dus = %d, mau 1215", s.DusTotal)
	}
	if s.Rows != 9 {
		t.Errorf("summary rows = %d, mau 9", s.Rows)
	}
	if s.Mismatch != 0 {
		t.Errorf("mismatch = %d, mau 0", s.Mismatch)
	}
}
