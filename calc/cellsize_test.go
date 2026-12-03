package calc_test

import (
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

func matrixParams() calc.Params {
	p := calc.EmptyParams()
	p.DusPerPallet = map[string]int{"30X30": 108, "40X40": 96}
	p.PalletsPerRow = map[string]int{"30X30": 35, "40X40": 15}
	p.CellSizeRows = map[string]map[string]int{
		"PKF-FG21": {"30X30": 10, "40X40": 4},
		"PKF-FG22": {"40X40": 6},
	}
	return p
}

func TestCellSizeRowsMatrix(t *testing.T) {
	p := matrixParams()
	if got := p.TotalRows(); got != 20 {
		t.Fatalf("TotalRows=%d mau 20", got)
	}
	if got := p.AllocRows("30X30"); got != 10 {
		t.Errorf("AllocRows 30X30=%v mau 10", got)
	}
	if got := p.AllocRows("40X40"); got != 10 {
		t.Errorf("AllocRows 40X40=%v mau 10", got)
	}
	if got := p.CellRowsTotal("PKF-FG21"); got != 14 {
		t.Errorf("CellRowsTotal FG21=%d mau 14", got)
	}
	s := calc.ComputeSummary(nil, p)
	if !s.CapacityKnown {
		t.Error("CapacityKnown harus true untuk matriks terisi")
	}
	if s.CapacityPallet != 500 {
		t.Errorf("CapacityPallet=%v mau 500", s.CapacityPallet)
	}
	if s.CapacityDus != 10*35*108+10*15*96 {
		t.Errorf("CapacityDus=%v mau %v", s.CapacityDus, float64(10*35*108+10*15*96))
	}
	for _, r := range s.Sizes {
		if r.Size == "30X30" || r.Size == "40X40" {
			if r.RowAlloc != 50 {
				t.Errorf("RowAlloc %s=%v mau 50 (turunan)", r.Size, r.RowAlloc)
			}
		}
	}
}

func TestScopeCellsExact(t *testing.T) {
	p := matrixParams()
	scoped := p.ScopeCells([]string{"PKF-FG21"})
	if got := scoped.TotalRows(); got != 14 {
		t.Fatalf("scope TotalRows=%d mau 14", got)
	}
	s := calc.ComputeSummary(nil, scoped)
	if s.CapacityPallet != 10*35+4*15 {
		t.Errorf("scope CapacityPallet=%v mau %v", s.CapacityPallet, float64(10*35+4*15))
	}
}

func TestCapacityUnknown(t *testing.T) {
	p := calc.EmptyParams()
	s := calc.ComputeSummary(nil, p)
	if s.CapacityKnown {
		t.Error("CapacityKnown harus false saat parameter kosong")
	}
	if s.Available != 0 || s.Occupancy != 0 || s.Days != 0 {
		t.Errorf("nilai kapasitas tak diketahui harus 0: %+v", s)
	}
}

func TestLegacyFallbackUnchanged(t *testing.T) {
	p := calc.DefaultParams()
	if got := p.AllocRows("30X30"); !approx(got, 5.0/100*164, 1e-9) {
		t.Errorf("AllocRows legacy 30X30=%v mau %v", got, 5.0/100*164)
	}
	if got := p.TotalRows(); got != 164 {
		t.Errorf("TotalRows legacy=%d mau 164", got)
	}
	s := calc.ComputeSummary(nil, p)
	if !s.CapacityKnown {
		t.Error("CapacityKnown harus true untuk DefaultParams legacy")
	}
	if s.CapacityPallet != 4341.08 {
		t.Errorf("CapacityPallet legacy=%v mau 4341.08", s.CapacityPallet)
	}
}
