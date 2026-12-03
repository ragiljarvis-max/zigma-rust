package exporter

import (
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

func sample() ([]Row, calc.Params, calc.Summary) {
	rows := []Row{
		{Cell: "PKF-FG21", ItemName: "A", Brand: "A", Lot: "B", SizeKey: "30X30", SaldoAwal: 26, SaldoAkhir: 120, TotalP: 2},
		{Cell: "PKF-FG21", ItemName: "B", Brand: "A", Lot: "C", SizeKey: "40X40", SaldoAwal: 30, SaldoAkhir: 130, TotalP: 2},
		{Cell: "PKF-FG22", ItemName: "C", Brand: "P", Lot: "D", SizeKey: "25X40", SaldoAwal: 40, SaldoAkhir: 140, TotalP: 2},
	}
	p := calc.DefaultParams()
	s := calc.ComputeSummary(nil, p)
	return rows, p, s
}

func TestBuildCombined(t *testing.T) {
	rows, p, s := sample()
	f, err := Build(rows, p, s, Options{Mode: "combined"})
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	sheets := f.GetSheetList()
	assertHas(t, sheets, "AFTER")
	assertHas(t, sheets, "PARAMETER")
	assertHas(t, sheets, "RINGKASAN")
	assertHas(t, sheets, "KUALITAS")
	v, _ := f.GetCellValue("AFTER", "B2")
	if v != "A" {
		t.Errorf("AFTER B2 = %q, mau A", v)
	}
	c, _ := f.GetCellValue("AFTER", "A2")
	if c != "PKF-FG21" {
		t.Errorf("AFTER A2 (Nama Cell) = %q, mau PKF-FG21", c)
	}
	h, _ := f.GetCellValue("AFTER", "A1")
	if h != "Nama Cell" {
		t.Errorf("AFTER A1 header = %q, mau 'Nama Cell'", h)
	}
}

func TestBuildPerCell(t *testing.T) {
	rows, p, s := sample()
	f, err := Build(rows, p, s, Options{Mode: "per-cell"})
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	sheets := f.GetSheetList()
	assertHas(t, sheets, "AFTER_PKF-FG21")
	assertHas(t, sheets, "AFTER_PKF-FG22")
	formula, _ := f.GetCellFormula("AFTER_PKF-FG21", "K2")
	if formula == "" {
		t.Error("Total P harus berupa formula di per-cell")
	}
}

func assertHas(t *testing.T, list []string, want string) {
	t.Helper()
	for _, s := range list {
		if s == want {
			return
		}
	}
	t.Errorf("sheet %q tidak ada di %v", want, list)
}

func TestBeforeSheetIncluded(t *testing.T) {
	rows, p, s := sample()
	before := []BeforeRow{
		{IoID: "IO-1", Unit: "U1", Cell: "PKF-FG21", ItemName: "A", Brand: "A", SizeRaw: "30X30", Lot: "B",
			SaldoAwal: 26, HasilProduksi: 94, SaldoAkhir: 120},
		{IoID: "IO-2", Unit: "U1", Cell: "PKF-FG22", ItemName: "C", Brand: "P", SizeRaw: "40X40", Lot: "D",
			SaldoAwal: 40, Spb: 100, SaldoAkhir: 140},
	}
	for _, mode := range []string{"combined", "per-cell"} {
		f, err := Build(rows, p, s, Options{Mode: mode, Before: before})
		if err != nil {
			t.Fatalf("%s: %v", mode, err)
		}
		assertHas(t, f.GetSheetList(), "BEFORE")
		v, _ := f.GetCellValue("BEFORE", "A2")
		if v != "IO-1" {
			t.Errorf("%s: BEFORE A2 = %q, mau IO-1", mode, v)
		}
		cv, _ := f.GetCellValue("BEFORE", "C2")
		if cv != "PKF-FG21" {
			t.Errorf("%s: BEFORE C2 (Nama Cell) = %q, mau PKF-FG21", mode, cv)
		}
		// header 32 kolom → kolom terakhir AF
		last, _ := f.GetCellValue("BEFORE", "AF1")
		if last != "Saldo Akhir" {
			t.Errorf("%s: header AF1 = %q, mau 'Saldo Akhir'", mode, last)
		}
		if err := f.Close(); err != nil {
			t.Fatal(err)
		}
	}
}
