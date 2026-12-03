package importer

import (
	"encoding/csv"
	"fmt"
	"io"
	"os"
	"strings"
)

// readCSV membaca file CSV dengan deteksi delimiter otomatis dan toleransi
// BOM, CRLF, serta tanda kutip standar RFC 4180.
func readCSV(path string) ([]sheetData, string, error) {
	raw, err := os.ReadFile(path)
	if err != nil {
		return nil, "", fmt.Errorf("gagal membaca CSV: %w", err)
	}
	// buang BOM UTF-8
	raw = []byte(strings.TrimPrefix(string(raw), "\ufeff"))

	delim := detectDelimiter(string(raw))
	rd := csv.NewReader(strings.NewReader(string(raw)))
	rd.Comma = delim
	rd.FieldsPerRecord = -1
	rd.LazyQuotes = true
	rd.TrimLeadingSpace = true

	var rows [][]string
	for {
		rec, err := rd.Read()
		if err == io.EOF {
			break
		}
		if err != nil {
			return nil, "", fmt.Errorf("CSV tidak valid: %w", err)
		}
		cells := make([]string, len(rec))
		for i, c := range rec {
			cells[i] = strings.TrimSpace(c)
		}
		rows = append(rows, cells)
	}
	if len(rows) == 0 {
		return nil, "", fmt.Errorf("CSV kosong")
	}

	name := "BEFORE"
	// CSV tidak punya nama sheet; header tetap divalidasi 32 kolom oleh build().
	return []sheetData{{Name: name, Rows: rows}}, delimiterName(delim), nil
}

// detectDelimiter memilih delimiter dari baris header pertama:
// jumlah kolom terbanyak antar kandidat (koma, titik-koma, tab).
func detectDelimiter(s string) rune {
	line := s
	if i := strings.IndexAny(s, "\r\n"); i >= 0 {
		line = s[:i]
	}
	best := ','
	bestN := 0
	for _, cand := range []rune{',', ';', '\t'} {
		n := countFields(line, cand)
		if n > bestN {
			bestN = n
			best = cand
		}
	}
	return best
}

func countFields(line string, delim rune) int {
	n := 1
	inQuote := false
	for _, r := range line {
		switch {
		case r == '"':
			inQuote = !inQuote
		case r == delim && !inQuote:
			n++
		}
	}
	return n
}

func delimiterName(r rune) string {
	switch r {
	case ';':
		return "titik-koma (;)"
	case '\t':
		return "tab"
	default:
		return "koma (,)"
	}
}
