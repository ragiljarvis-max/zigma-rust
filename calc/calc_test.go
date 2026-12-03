package calc_test

import (
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
	"github.com/ragiljarvis-max/zigma-go/importer"
)

func fg21Rows(t *testing.T) []calc.RowInput {
	t.Helper()
	wb, err := importer.Import("../excel/mutasi.xls")
	if err != nil {
		t.Fatal(err)
	}
	var out []calc.RowInput
	for _, r := range wb.Rows {
		if r.Cell != "PKF-FG21" {
			continue
		}
		out = append(out, calc.RowInput{
			Cell: r.Cell, ItemCode: r.ItemCode, ItemName: r.ItemName, Brand: r.Brand, SizeRaw: r.SizeRaw, Lot: r.Lot,
			SaldoAwal: r.SaldoAwal, ReceiptHP: r.ReceiptHP, HasilProd: r.HasilProduksi, Spb: r.Spb,
			TacIn: r.TacIn, TacOut: r.TacOut, Adjustment: r.Adjustment, Bpr: r.Bpr, SaldoAkhir: r.SaldoAkhirFile,
			InterOrgIn: r.InterOrgIn, InterOrgOut: r.InterOrgOut, Issuing: r.Issuing,
			KoreksiHP: r.KoreksiHP, Pemakaian: r.Pemakaian, KoreksiPemakaian: r.KoreksiPemakaian,
			TransferHP: r.TransferHP, Bpb: r.Bpb, ShipConfirm: r.ShipConfirm, Other: r.Other,
		})
	}
	return out
}

func TestFG21Summary(t *testing.T) {
	rows := fg21Rows(t)
	p := calc.DefaultParams()
	computed := calc.Compute(rows, p)
	s := calc.ComputeSummary(computed, p)

	t.Logf("rows=%d filled=%d capacity=%.2f dus=%d occ=%.4f", s.Rows, s.Filled, s.CapacityPallet, s.DusTotal, s.Occupancy)
	t.Logf("avgHP=%.6f avgPickup=%.6f net=%.6f days=%.6f available=%.2f capDus=%.2f", s.AvgHP, s.AvgPickup, s.Net, s.Days, s.Available, s.CapacityDus)
	t.Logf("mismatch=%d", s.Mismatch)

	if s.Rows != 150 {
		t.Errorf("rows=%d mau 150", s.Rows)
	}
	if s.DusTotal != 269453 {
		t.Errorf("dus=%d mau 269453", s.DusTotal)
	}
	if s.Filled != 2279 {
		t.Errorf("filled=%d mau 2279", s.Filled)
	}
	if s.CapacityPallet != 4341.08 {
		t.Errorf("capacity=%.2f mau 4341.08", s.CapacityPallet)
	}
	if s.Mismatch != 1 {
		t.Errorf("mismatch=%d mau 1", s.Mismatch)
	}
	if !approx(s.AvgHP, 54.258898, 1e-4) {
		t.Errorf("avgHP=%.6f mau 54.258898", s.AvgHP)
	}
	if s.AvgPickup != 41 {
		t.Errorf("avgPickup=%.0f mau 41", s.AvgPickup)
	}
	if !approx(s.Net, 13.258898, 1e-4) {
		t.Errorf("net=%.6f mau 13.258898", s.Net)
	}
	if !approx(s.Days, 38.004458, 1e-4) {
		t.Errorf("days=%.6f mau 38.004458 (hitung penuh, bukan konstanta 54)", s.Days)
	}
	if s.Available != 2062.08 {
		t.Errorf("available=%.2f mau 2062.08", s.Available)
	}
	if s.CapacityDus != 535355.04 {
		t.Errorf("capDus=%.2f mau 535355.04", s.CapacityDus)
	}
	if !approx(s.Occupancy, 50.3316, 1e-3) {
		t.Errorf("occupancy=%.4f mau 50.3316", s.Occupancy)
	}
}

func approx(a, b, tol float64) bool {
	d := a - b
	if d < 0 {
		d = -d
	}
	return d <= tol
}
