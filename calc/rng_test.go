package calc

import "testing"

func TestValidateCellSizeRowsRequiresTotalAndEnforcesLimit(t *testing.T) {
	p := Params{
		CellSizeRows:  map[string]map[string]int{"A": {"30X30": 4, "40X40": 3}},
		CellTotalRows: map[string]int{},
	}
	if err := ValidateCellSizeRows(p); err == nil {
		t.Fatal("total cell kosong harus ditolak")
	}
	p.CellTotalRows["A"] = 0
	if err := ValidateCellSizeRows(p); err == nil {
		t.Fatal("total cell 0 harus ditolak")
	}
	p.CellTotalRows["A"] = 6
	if err := ValidateCellSizeRows(p); err == nil {
		t.Fatal("jumlah ukuran melebihi total harus ditolak")
	}
	p.CellTotalRows["A"] = 7
	if err := ValidateCellSizeRows(p); err != nil {
		t.Fatalf("total sama dengan jumlah ukuran harus diterima: %v", err)
	}
}

func TestMarkRNGAndDestroyRNG(t *testing.T) {
	p := Params{
		DusPerPallet:  map[string]int{"30X30": 10, "40X40": 12},
		PalletsPerRow: map[string]int{"30X30": 5},
	}
	p = p.MarkRNG(RNGDusPerPallet, "30X30")
	if !p.IsRNG(RNGDusPerPallet, "30X30") || p.RNGCount() != 1 {
		t.Fatalf("provenance RNG tidak tercatat: %#v", p.RNGFields)
	}
	p, removed := p.DestroyRNG()
	if removed != 1 || p.DusPerPallet["30X30"] != 0 || p.DusPerPallet["40X40"] != 12 || len(p.RNGFields) != 0 {
		t.Fatalf("hasil hapus RNG salah: removed=%d params=%+v", removed, p)
	}
}

func TestValidateCellProfilesRejectsNegatives(t *testing.T) {
	p := Params{CellProfiles: map[string]CellProfile{
		"PKF-FG21": {DusPerPallet: map[string]int{"30X30": -1}},
	}}
	if err := ValidateCellProfiles(p); err == nil {
		t.Fatal("dus/pallet negatif harus ditolak")
	}
	p.CellProfiles = map[string]CellProfile{"": {PalletsPerRow: map[string]int{"30X30": 4}}}
	if err := ValidateCellProfiles(p); err == nil {
		t.Fatal("cell tanpa nama harus ditolak")
	}
	p.CellProfiles = map[string]CellProfile{"PKF-FG21": {DusPerPallet: map[string]int{"30X30": 108}}}
	if err := ValidateCellProfiles(p); err != nil {
		t.Fatalf("override wajar harus diterima: %v", err)
	}
}

func TestComputeUsesCellProfileForSizeParameters(t *testing.T) {
	p := Params{
		DusPerPallet:  map[string]int{"30X30": 10},
		PalletsPerRow: map[string]int{"30X30": 5},
		CellProfiles:  map[string]CellProfile{"A": {DusPerPallet: map[string]int{"30X30": 5}}},
	}
	rows := []RowInput{
		{Cell: "A", ItemName: "30X30 test", SaldoAwal: 11},
		{Cell: "B", ItemName: "30X30 test", SaldoAwal: 11},
	}
	got := Compute(rows, p)
	if got[0].TotalP != 3 {
		t.Errorf("profil A mengatur isi dus=5, TotalP=%d mau 3", got[0].TotalP)
	}
	if got[1].TotalP != 2 {
		t.Errorf("cell B harus pakai isi dus global=10, TotalP=%d mau 2", got[1].TotalP)
	}
}

// Total baris per cell yang kosong harus diturunkan dari Σ baris ukuran,
// bukan menolak simpan. Inilah bug "total baris per cell kosong/0" saat import.
func TestNormalizeCellTotalsDerivesFromSizeRows(t *testing.T) {
	p := Params{
		CellSizeRows: map[string]map[string]int{
			"PKF-FG21": {"20X40": 120, "30X30": 141},
			"PKF-FG22": {"20X40": 40},
		},
	}
	NormalizeCellTotals(&p)
	if got := p.CellTotalRows["PKF-FG21"]; got != 261 {
		t.Fatalf("total PKF-FG21 = %d, mau 261", got)
	}
	if got := p.CellTotalRows["PKF-FG22"]; got != 40 {
		t.Fatalf("total PKF-FG22 = %d, mau 40", got)
	}
	if err := ValidateCellSizeRows(p); err != nil {
		t.Fatalf("setelah normalisasi harus valid: %v", err)
	}
}

// Total yang sudah lebih besar dari Σ tidak boleh diturunkan diam-diam —
// operator mungkin sengaja menyisakan ruang kosong.
func TestNormalizeCellTotalsKeepsLargerTotal(t *testing.T) {
	p := Params{
		CellSizeRows:  map[string]map[string]int{"A": {"20X40": 10}},
		CellTotalRows: map[string]int{"A": 25},
	}
	NormalizeCellTotals(&p)
	if p.CellTotalRows["A"] != 25 {
		t.Fatalf("total besar ditimpa jadi %d", p.CellTotalRows["A"])
	}
}
