package importer

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/xuri/excelize/v2"
)

const fixture = "../excel/mutasi.xls"

func sumSaldo(wb *Workbook) int {
	total := 0
	for _, r := range wb.Rows {
		total += r.SaldoAkhirFile
	}
	return total
}

func TestImportXLS(t *testing.T) {
	wb, err := Import(fixture)
	if err != nil {
		t.Fatalf("Import: %v", err)
	}
	if wb.Format != "xls" {
		t.Errorf("format = %q, mau xls", wb.Format)
	}
	if wb.Sheet != "BEFORE" {
		t.Errorf("sheet = %q, mau BEFORE", wb.Sheet)
	}
	if wb.Layout != "v1" {
		t.Errorf("layout = %q, mau v1", wb.Layout)
	}
	if len(wb.Rows) != 1643 {
		t.Errorf("rows = %d, mau 1643", len(wb.Rows))
	}
	if wb.Discarded != 1 {
		t.Errorf("discarded = %d, mau 1 (baris Total)", wb.Discarded)
	}
	if got := sumSaldo(wb); got != 2159240 {
		t.Errorf("Σ Saldo Akhir = %d, mau 2159240", got)
	}
	if len(wb.Header) != 32 {
		t.Errorf("header = %d kolom, mau 32", len(wb.Header))
	}
}

func TestImportAnyFilename(t *testing.T) {
	dir := t.TempDir()
	dst := filepath.Join(dir, "LAPORAN_2026-10-17_(3).xls")
	b, err := os.ReadFile(fixture)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(dst, b, 0o644); err != nil {
		t.Fatal(err)
	}
	wb, err := Import(dst)
	if err != nil {
		t.Fatalf("Import nama acak: %v", err)
	}
	if len(wb.Rows) != 1643 {
		t.Errorf("rows = %d, mau 1643", len(wb.Rows))
	}
}

func writeXLSXFromXLS(t *testing.T, src, dst string) {
	t.Helper()
	sheets, err := readXLS(src)
	if err != nil {
		t.Fatal(err)
	}
	f := excelize.NewFile()
	defer f.Close()
	for i, s := range sheets {
		name := s.Name
		if i == 0 {
			f.SetSheetName("Sheet1", name)
		} else {
			if _, err := f.NewSheet(name); err != nil {
				t.Fatal(err)
			}
		}
		for r, rec := range s.Rows {
			for c, val := range rec {
				cell, _ := excelize.CoordinatesToCellName(c+1, r+1)
				if val != "" {
					f.SetCellValue(name, cell, val)
				}
			}
		}
	}
	if err := f.SaveAs(dst); err != nil {
		t.Fatal(err)
	}
}

func TestImportXLSXIdentical(t *testing.T) {
	dir := t.TempDir()
	dst := filepath.Join(dir, "mutasi.xlsx")
	writeXLSXFromXLS(t, fixture, dst)

	wbXLS, err := Import(fixture)
	if err != nil {
		t.Fatal(err)
	}
	wbXLSX, err := Import(dst)
	if err != nil {
		t.Fatalf("Import xlsx: %v", err)
	}
	if wbXLSX.Format != "xlsx" {
		t.Errorf("format = %q, mau xlsx", wbXLSX.Format)
	}
	if len(wbXLSX.Rows) != len(wbXLS.Rows) {
		t.Fatalf("rows xlsx=%d xls=%d", len(wbXLSX.Rows), len(wbXLS.Rows))
	}
	if a, b := sumSaldo(wbXLS), sumSaldo(wbXLSX); a != b {
		t.Errorf("Σ Saldo Akhir beda: xls=%d xlsx=%d", a, b)
	}
	for i := range wbXLS.Rows {
		if wbXLS.Rows[i] != wbXLSX.Rows[i] {
			t.Fatalf("baris %d beda:\n xls=%+v\n xlsx=%+v", i, wbXLS.Rows[i], wbXLSX.Rows[i])
		}
	}
}

func TestLayoutRejected(t *testing.T) {
	dir := t.TempDir()
	dst := filepath.Join(dir, "salah.xlsx")
	f := excelize.NewFile()
	defer f.Close()
	f.SetSheetName("Sheet1", "BEFORE")
	header := []string{"Io Id", "Nama Unit", "Nama Cell"}
	for i, h := range header {
		cell, _ := excelize.CoordinatesToCellName(i+1, 1)
		f.SetCellValue("BEFORE", cell, h)
	}
	if err := f.SaveAs(dst); err != nil {
		t.Fatal(err)
	}
	_, err := Import(dst)
	if err == nil {
		t.Fatal("mau error, dapat nil")
	}
	if !strings.Contains(err.Error(), "UNKNOWN_LAYOUT") {
		t.Errorf("error = %q, mau memuat UNKNOWN_LAYOUT", err)
	}
}

func TestBadFormatRejected(t *testing.T) {
	dir := t.TempDir()
	dst := filepath.Join(dir, "bukan.xls")
	if err := os.WriteFile(dst, []byte("hello world"), 0o644); err != nil {
		t.Fatal(err)
	}
	_, err := Import(dst)
	if err == nil || !strings.Contains(err.Error(), "BAD_FORMAT") {
		t.Fatalf("error = %v, mau BAD_FORMAT", err)
	}
}
