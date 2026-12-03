package importer

import (
	"fmt"
	"os"
	"strings"
)

// ExtractFormulas membaca semua sel berformula dari workbook (xls atau xlsx).
// Hasilnya dipakai untuk tooltip rumus di UI; sel yang tidak didukung tetap
// dikembalikan dengan Supported=false agar UI bisa menyatakannya apa adanya.
func ExtractFormulas(path string) ([]FormulaCell, error) {
	head, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("gagal membaca file: %w", err)
	}
	if len(head) > 4096 {
		head = head[:4096]
	}
	switch detectFormat(head) {
	case "xls":
		return extractXLSFormulas(path)
	case "xlsx":
		sheets, err := readXLSX(path)
		if err != nil {
			return nil, err
		}
		m := map[string]string{}
		for _, s := range sheets {
			m[s.Name] = canonicalSheet(s.Name)
		}
		return extractXLSXFormulas(path, m)
	default:
		return nil, fmt.Errorf("format tidak dikenal")
	}
}

// canonicalSheet menormalkan nama sheet ke bentuk yang dipakai UI.
func canonicalSheet(name string) string {
	up := strings.ToUpper(strings.TrimSpace(name))
	switch up {
	case "BEFORE", "AFTER", "PERHITUNGAN":
		return up
	}
	return strings.TrimSpace(name)
}
