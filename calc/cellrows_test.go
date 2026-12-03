package calc_test

import (
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

// Total baris kini = Σ CellRows bila terisi; GridTotalRows jadi fallback.
func TestCellRowsOverride(t *testing.T) {
	p := calc.DefaultParams()
	if p.TotalRows() != 164 {
		t.Fatalf("fallback TotalRows=%d mau 164", p.TotalRows())
	}
	p.CellRows = map[string]int{"PKF-FG21": 80, "PKF-FG22": 84}
	if got := p.TotalRows(); got != 164 {
		t.Fatalf("TotalRows=%d mau 164 (80+84)", got)
	}
	// kapasitas ikut total baru
	s := calc.ComputeSummary(nil, p)
	want := 0.0
	for _, v := range p.RowAllocPct {
		want += v
	}
	_ = want
	if s.TotalRows != 164 {
		t.Errorf("summary.TotalRows=%d mau 164", s.TotalRows)
	}
	var capSum float64
	for _, sz := range []string{"30X30", "25X40", "40X40", "20X40", "30X60"} {
		capSum += p.RowAllocPct[sz] / 100 * 164 * float64(p.PalletsPerRow[sz])
	}
	if !approx(s.CapacityPallet, capSum, 1e-6) {
		t.Errorf("capacity=%.4f mau %.4f", s.CapacityPallet, capSum)
	}
	// ubah total → kapasitas berubah proporsional
	p.CellRows = map[string]int{"PKF-FG21": 100, "PKF-FG22": 64}
	s2 := calc.ComputeSummary(nil, p)
	if !approx(s2.CapacityPallet, capSum, 1e-6) {
		t.Errorf("capacity=%v mau %v (total tetap 164)", s2.CapacityPallet, capSum)
	}
	p.CellRows = map[string]int{"PKF-FG21": 200}
	s3 := calc.ComputeSummary(nil, p)
	if !approx(s3.CapacityPallet, capSum*200.0/164.0, 1e-6) {
		t.Errorf("capacity=%v mau %v (total 200)", s3.CapacityPallet, capSum*200.0/164.0)
	}
}
