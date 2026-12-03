package importer

import (
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// fixtureCSV menulis CSV 32 kolom sesuai LayoutV1 dengan beberapa baris.
func fixtureCSV(t *testing.T, delim rune, withBOM bool) string {
	t.Helper()
	dir := t.TempDir()
	p := filepath.Join(dir, "mutasi.csv")

	var b strings.Builder
	if withBOM {
		b.WriteString("\ufeff")
	}
	header := make([]string, len(LayoutV1.Columns))
	copy(header, LayoutV1.Columns)
	// header dibungkus kutip untuk menguji parser
	for i := range header {
		header[i] = `"` + header[i] + `"`
	}
	b.WriteString(strings.Join(header, string(delim)) + "\r\n")

	row := func(cell, item, size string, saldo int) string {
		vals := make([]string, len(LayoutV1.Columns))
		for i := range vals {
			vals[i] = "0"
		}
		vals[2] = cell
		vals[7] = item
		vals[9] = "M1"
		vals[11] = size
		vals[12] = "LOT1"
		vals[13] = itoa(saldo)
		vals[31] = itoa(saldo)
		return strings.Join(vals, string(delim))
	}
	b.WriteString(row("PKF-FG21", "Keramik A", "30X30", 120) + "\r\n")
	b.WriteString(row("PKF-FG21", "Keramik B", "40X40", 60) + "\r\n")
	b.WriteString(strings.Repeat(string(delim), len(LayoutV1.Columns)-1) + "\r\n") // baris kosong

	if err := os.WriteFile(p, []byte(b.String()), 0o644); err != nil {
		t.Fatal(err)
	}
	return p
}

func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	neg := n < 0
	if neg {
		n = -n
	}
	var d []byte
	for n > 0 {
		d = append([]byte{byte('0' + n%10)}, d...)
		n /= 10
	}
	if neg {
		return "-" + string(d)
	}
	return string(d)
}

func TestCSVImport(t *testing.T) {
	for _, tc := range []struct {
		name  string
		delim rune
		bom   bool
	}{
		{"koma", ',', false},
		{"titik-koma", ';', true},
	} {
		t.Run(tc.name, func(t *testing.T) {
			path := fixtureCSV(t, tc.delim, tc.bom)
			wb, err := Import(path)
			if err != nil {
				t.Fatalf("Import CSV: %v", err)
			}
			if wb.Format != "csv" {
				t.Fatalf("format = %q, mau csv", wb.Format)
			}
			if wb.Delimiter == "" {
				t.Fatal("delimiter tidak terdeteksi")
			}
			if len(wb.Rows) != 2 {
				t.Fatalf("baris = %d, mau 2 (baris kosong dibuang)", len(wb.Rows))
			}
			if wb.Rows[0].Cell != "PKF-FG21" || wb.Rows[0].ItemName != "Keramik A" {
				t.Fatalf("baris pertama salah: %+v", wb.Rows[0])
			}
			if wb.Rows[0].SaldoAwal != 120 || wb.Rows[1].SaldoAwal != 60 {
				t.Fatalf("angka salah: %d / %d", wb.Rows[0].SaldoAwal, wb.Rows[1].SaldoAwal)
			}
		})
	}
}

func TestCSVRejectsWrongColumnCount(t *testing.T) {
	dir := t.TempDir()
	p := filepath.Join(dir, "salah.csv")
	// header hanya 3 kolom → harus gagal dengan pesan layout, bukan crash
	if err := os.WriteFile(p, []byte("A,B,C\r\n1,2,3\r\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := Import(p)
	if err == nil {
		t.Fatal("CSV 3 kolom seharusnya ditolak")
	}
	if !strings.Contains(err.Error(), "UNKNOWN_LAYOUT") {
		t.Fatalf("pesan error = %v, mau UNKNOWN_LAYOUT", err)
	}
}

func TestDetectDelimiter(t *testing.T) {
	cases := map[string]rune{
		"a,b,c,d,e":  ',',
		"a;b;c;d;e":  ';',
		"a\tb\tc\td": '\t',
		"a,b;c,d;e":  ',',
	}
	for line, want := range cases {
		if got := detectDelimiter(line); got != want {
			t.Errorf("detectDelimiter(%q) = %q, mau %q", line, got, want)
		}
	}
}

func TestLayoutHas32Columns(t *testing.T) {
	if n := len(LayoutV1.Columns); n != 32 {
		t.Fatalf("layout v1 punya %d kolom, mau 32", n)
	}
	cols := LayoutV1.ColumnsCopy()
	cols[0] = "berubah"
	if LayoutV1.Columns[0] == "berubah" {
		t.Fatal("ColumnsCopy harus mengembalikan salinan")
	}
}
