package exporter

// report_test.go — uji opsi sheet XLSX: "semua cell turun" vs "1 cell = 1 sheet".

import (
	"strings"
	"testing"
)

func TestSheetName(t *testing.T) {
	used := map[string]bool{}
	cases := []struct{ in, want string }{
		{"PKF-FG21", "PKF-FG21"},
		{"A/B", "AB"},
		{`A:B\C?D*E[F]`, "ABCDEF"},
		{"  A B  ", "A B"},
		{"'quoted'", "quoted"},
	}
	for _, c := range cases {
		if got := sheetName(c.in, used); got != c.want {
			t.Errorf("sheetName(%q) = %q, mau %q", c.in, got, c.want)
		}
	}
	// basis kosong → SHEET (map baru: nama sebelumnya sudah terpakai).
	for _, in := range []string{"", "///", "'", "   "} {
		if got := sheetName(in, map[string]bool{}); got != "SHEET" {
			t.Errorf("sheetName(%q) = %q, mau SHEET", in, got)
		}
	}
	// cap 31 rune.
	long := strings.Repeat("x", 40)
	if got := sheetName(long, map[string]bool{}); len([]rune(got)) != 31 {
		t.Errorf("panjang = %d, mau 31", len([]rune(got)))
	}
	// dedupe: sanitasi sama → sufiks; case-insensitive.
	u := map[string]bool{}
	a := sheetName("A:B", u) // → AB
	b := sheetName("A/B", u) // → AB (tabrakan)
	c := sheetName("ab", u)  // → AB-2
	d := sheetName("A B", u) // beda (spasi dipertahankan)
	if a != "AB" || b != "AB-2" || c != "ab-3" || d != "A B" {
		t.Errorf("dedupe gagal: %q %q %q %q", a, b, c, d)
	}
	// nama panjang yang tabrakan tetap ≤ 31.
	u2 := map[string]bool{}
	l1 := sheetName(strings.Repeat("y", 40), u2)
	l2 := sheetName(strings.Repeat("y", 40)+"Z", u2)
	if len([]rune(l2)) != 31 {
		t.Errorf("panjang dedupe panjang = %d, mau 31", len([]rune(l2)))
	}
	if l1 == l2 {
		t.Error("nama panjang tabrakan harus beda")
	}
}

func plainFixture() PlainData {
	rows := []PlainRow{
		{Src: 1, Cell: "A01", ItemName: "ITEM SATU", SaldoAkhir: 10, TotalP: 1},
		{Src: 2, Cell: "B02", ItemName: "ITEM DUA", SaldoAkhir: 20, TotalP: 2},
		{Src: 3, Cell: "A01", ItemName: "ITEM TIGA", SaldoAkhir: 30, TotalP: 3},
	}
	return PlainData{Archive: "uji", Period: "2026", Rows: rows}
}

func TestBuildReportPlainAll(t *testing.T) {
	f, err := BuildReportPlain(plainFixture())
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if f.SheetCount != 1 {
		t.Fatalf("sheet count = %d, mau 1", f.SheetCount)
	}
	rows, err := f.GetRows("DATA")
	if err != nil || len(rows) != 4 {
		t.Fatalf("baris DATA = %d (%v), mau 4", len(rows), err)
	}
}

func TestBuildReportPlainPerSheet(t *testing.T) {
	d := plainFixture()
	d.PerSheet = true
	f, err := BuildReportPlain(d)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if f.SheetCount != 2 {
		t.Fatalf("sheet count = %d, mau 2 (A01 + B02)", f.SheetCount)
	}
	for _, name := range []string{"A01", "B02"} {
		rows, err := f.GetRows(name)
		if err != nil {
			t.Fatalf("sheet %s: %v", name, err)
		}
		want := 3 // header + 2 baris untuk A01; header + 1 baris untuk B02
		if name == "B02" {
			want = 2
		}
		if len(rows) != want {
			t.Errorf("sheet %s = %d baris, mau %d", name, len(rows), want)
		}
		if got := strings.Join(rows[0], ","); got != strings.Join(plainHeader, ",") {
			t.Errorf("sheet %s header = %q", name, got)
		}
	}
	// tanpa baris → tetap satu sheet DATA (bukan workbook kosong).
	empty, err := BuildReportPlain(PlainData{PerSheet: true})
	if err != nil {
		t.Fatal(err)
	}
	defer empty.Close()
	if empty.SheetCount != 1 {
		t.Errorf("kosong: sheet count = %d, mau 1", empty.SheetCount)
	}
}

func reportFixture() ReportData {
	return ReportData{
		Archive: "uji", Period: "2026", Version: "0.14.2", GrandRows: 3,
		Blocks: []ReportBlock{
			{Cell: "A01", Rows: []ReportRow{{Cell: "A01", ItemName: "ITEM SATU", SaldoAkhir: 10}},
				Sub: [6]int{1, 2, 3, 4, 5, 6}, KPIs: []ReportKPI{{Label: "Total Baris", Value: "1"}}},
			{Cell: "B02", Rows: []ReportRow{{Cell: "B02", ItemName: "ITEM DUA", SaldoAkhir: 20}},
				Sub: [6]int{7, 8, 9, 10, 11, 12}, KPIs: []ReportKPI{{Label: "Total Baris", Value: "1"}}},
		},
	}
}

func TestBuildReportAll(t *testing.T) {
	f, err := BuildReport(reportFixture())
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if f.SheetCount != 1 {
		t.Fatalf("sheet count = %d, mau 1", f.SheetCount)
	}
	rows, _ := f.GetRows("LAPORAN")
	var text []string
	for _, r := range rows {
		text = append(text, strings.Join(r, " "))
	}
	all := strings.Join(text, "\n")
	for _, want := range []string{"LAPORAN MUTASI STOCK PER CELL", "CELL: A01", "CELL: B02",
		"Sub Total", "Total Baris", "GRAND TOTAL"} {
		if !strings.Contains(all, want) {
			t.Errorf("LAPORAN tidak memuat %q", want)
		}
	}
}

func TestBuildReportPerSheet(t *testing.T) {
	d := reportFixture()
	d.PerSheet = true
	f, err := BuildReport(d)
	if err != nil {
		t.Fatal(err)
	}
	defer f.Close()
	if f.SheetCount != 3 {
		t.Fatalf("sheet count = %d, mau 3 (A01 + B02 + TOTAL)", f.SheetCount)
	}
	for _, name := range []string{"A01", "B02"} {
		rows, err := f.GetRows(name)
		if err != nil {
			t.Fatalf("sheet %s: %v", name, err)
		}
		all := ""
		for _, r := range rows {
			all += strings.Join(r, " ") + "\n"
		}
		for _, want := range []string{"CELL: " + name, "Sub Total", "Total Baris"} {
			if !strings.Contains(all, want) {
				t.Errorf("sheet %s tidak memuat %q", name, want)
			}
		}
		if strings.Contains(all, "GRAND TOTAL") {
			t.Errorf("sheet %s tidak boleh memuat GRAND TOTAL", name)
		}
	}
	rows, err := f.GetRows("TOTAL")
	if err != nil {
		t.Fatalf("sheet TOTAL: %v", err)
	}
	all := ""
	for _, r := range rows {
		all += strings.Join(r, " ") + "\n"
	}
	for _, want := range []string{"GRAND TOTAL", "Total Baris", "3", "Arsip: uji"} {
		if !strings.Contains(all, want) {
			t.Errorf("sheet TOTAL tidak memuat %q", want)
		}
	}
	// tanpa blok → fallback satu sheet LAPORAN (bukan workbook tanpa sheet).
	empty, err := BuildReport(ReportData{PerSheet: true})
	if err != nil {
		t.Fatal(err)
	}
	defer empty.Close()
	if empty.SheetCount != 1 {
		t.Errorf("kosong: sheet count = %d, mau 1", empty.SheetCount)
	}
}
