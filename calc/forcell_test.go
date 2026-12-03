package calc

import "testing"

func TestForCellOverridesGlobalPerSize(t *testing.T) {
	p := Params{
		DusPerPallet:  map[string]int{"30X30": 100},
		PalletsPerRow: map[string]int{"30X30": 10},
		CellProfiles: map[string]CellProfile{
			"PKF-FG21": {DusPerPallet: map[string]int{"30X30": 108}, PalletsPerRow: map[string]int{"30X30": 40}},
		},
	}
	a := p.ForCell("PKF-FG21")
	if a.DusPerPallet["30X30"] != 108 || a.PalletsPerRow["30X30"] != 40 {
		t.Fatalf("cell override tidak dipakai: %+v", a)
	}
	b := p.ForCell("PKF-FG99")
	if b.DusPerPallet["30X30"] != 100 || b.PalletsPerRow["30X30"] != 10 {
		t.Fatalf("cell tanpa override harus pakai global: %+v", b)
	}
	if p.DusPerPallet["30X30"] != 100 {
		t.Fatal("param asal tidak boleh berubah")
	}
}
