package importer

import (
	"bytes"
	"fmt"
	"os"
	"strconv"
	"strings"
	"unicode/utf8"
)

type Row struct {
	SourceRow int
	IoID      string
	Unit      string
	Cell      string
	IoValue   string
	SubIoID   string
	AtID      string
	ItemCode  string
	ItemName  string
	TagNo     string
	Brand     string
	TileType  string
	SizeRaw   string
	Lot       string

	SaldoAwal        int
	ReceiptHP        int
	InterOrgIn       int
	InterOrgOut      int
	Issuing          int
	HasilProduksi    int
	KoreksiHP        int
	Pemakaian        int
	KoreksiPemakaian int
	TransferHP       int
	Bpb              int
	Bpr              int
	Adjustment       int
	Spb              int
	TacIn            int
	TacOut           int
	ShipConfirm      int
	Other            int
	SaldoAkhirFile   int
}

type Workbook struct {
	File      string
	Format    string
	Sheet     string
	Layout    string
	Header    []string
	Rows      []Row
	Discarded int
	Sheets    []string
	Delimiter string
}

type sheetData struct {
	Name string
	Rows [][]string
}

func detectFormat(b []byte) string {
	if len(b) >= 8 && bytes.Equal(b[:8], []byte{0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1}) {
		return "xls"
	}
	if len(b) >= 4 && b[0] == 'P' && b[1] == 'K' && b[2] == 3 && b[3] == 4 {
		return "xlsx"
	}
	if looksLikeCSV(b) {
		return "csv"
	}
	return ""
}

// looksLikeCSV: teks, bukan biner, dan header memuat pemisah kolom.
func looksLikeCSV(b []byte) bool {
	if len(b) == 0 {
		return false
	}
	for _, c := range b {
		if c == 0 {
			return false
		}
	}
	s := string(b)
	if !utf8.ValidString(s) {
		return false
	}
	line := s
	if i := strings.IndexAny(s, "\r\n"); i >= 0 {
		line = s[:i]
	}
	lower := strings.ToLower(line)
	// header layout v1 selalu memuat "nama cell" atau minimal 3 kolom terpisah
	if strings.Contains(lower, "nama cell") || strings.Contains(lower, "item name") {
		return true
	}
	// Minimal 3 kolom terpisah → perlakukan sebagai CSV agar pesan error
	// yang muncul adalah UNKNOWN_LAYOUT (lebih informatif), bukan BAD_FORMAT.
	return countFields(line, ',') >= 3 || countFields(line, ';') >= 3 || countFields(line, '\t') >= 3
}

func Import(path string) (*Workbook, error) {
	head, err := os.ReadFile(path)
	if err != nil {
		return nil, fmt.Errorf("gagal membaca file: %w", err)
	}
	if len(head) > 4096 {
		head = head[:4096]
	}
	format := detectFormat(head)
	switch format {
	case "xls":
		sheets, err := readXLS(path)
		if err != nil {
			return nil, err
		}
		return build(path, "xls", sheets)
	case "xlsx":
		sheets, err := readXLSX(path)
		if err != nil {
			return nil, err
		}
		return build(path, "xlsx", sheets)
	case "csv":
		sheets, delim, err := readCSV(path)
		if err != nil {
			return nil, err
		}
		wb, err := build(path, "csv", sheets)
		if err != nil {
			return nil, fmt.Errorf("%w (delimiter terdeteksi: %s)", err, delim)
		}
		wb.Delimiter = delim
		return wb, nil
	default:
		return nil, fmt.Errorf("BAD_FORMAT: file bukan .xls OLE2 maupun .xlsx ZIP")
	}
}

func build(path, format string, sheets []sheetData) (*Workbook, error) {
	wb := &Workbook{File: path, Format: format, Layout: LayoutV1.Name}
	for _, s := range sheets {
		wb.Sheets = append(wb.Sheets, s.Name)
	}

	var chosen *sheetData
	for i := range sheets {
		if strings.EqualFold(strings.TrimSpace(sheets[i].Name), "BEFORE") {
			chosen = &sheets[i]
			break
		}
	}
	if chosen == nil {
		for i := range sheets {
			h := headerRow(sheets[i].Rows)
			if headerMatches(h, LayoutV1) {
				chosen = &sheets[i]
				break
			}
		}
	}
	if chosen == nil {
		return nil, fmt.Errorf("NO_BEFORE: sheet `BEFORE` tidak ditemukan. Sheet tersedia: %s", strings.Join(wb.Sheets, ", "))
	}
	wb.Sheet = chosen.Name

	header := headerRow(chosen.Rows)
	if !headerMatches(header, LayoutV1) {
		missing, extra, orderOK := headerDiff(header, LayoutV1)
		var b strings.Builder
		b.WriteString("UNKNOWN_LAYOUT: struktur tidak cocok dengan layout v1")
		if len(missing) > 0 {
			b.WriteString("; kolom hilang: " + strings.Join(missing, ", "))
		}
		if len(extra) > 0 {
			b.WriteString("; kolom ekstra: " + strings.Join(extra, ", "))
		}
		if !orderOK && len(missing) == 0 && len(extra) == 0 {
			b.WriteString("; urutan kolom berbeda")
		}
		b.WriteString(fmt.Sprintf("; sheet: %s", chosen.Name))
		return nil, fmt.Errorf("%s", b.String())
	}
	wb.Header = header

	start := headerIndex(chosen.Rows)
	for i := start; i < len(chosen.Rows); i++ {
		rec := chosen.Rows[i]
		if isEmpty(rec) {
			wb.Discarded++
			continue
		}
		if isTotal(rec) {
			wb.Discarded++
			continue
		}
		wb.Rows = append(wb.Rows, parseRow(rec, i+1))
	}
	return wb, nil
}

func headerRow(rows [][]string) []string {
	for _, r := range rows {
		if !isEmpty(r) {
			return pad(r)
		}
	}
	return nil
}

func headerIndex(rows [][]string) int {
	for i, r := range rows {
		if !isEmpty(r) {
			return i + 1
		}
	}
	return len(rows)
}

func pad(rec []string) []string {
	out := make([]string, len(LayoutV1.Columns))
	copy(out, rec)
	for i := range out {
		out[i] = strings.TrimSpace(out[i])
	}
	return out
}

func isEmpty(rec []string) bool {
	for _, c := range rec {
		if strings.TrimSpace(c) != "" {
			return false
		}
	}
	return true
}

func isTotal(rec []string) bool {
	for _, c := range rec {
		if strings.EqualFold(strings.TrimSpace(c), "Total") {
			return true
		}
	}
	return false
}

func parseRow(rec []string, sourceRow int) Row {
	r := pad(rec)
	return Row{
		SourceRow: sourceRow,
		IoID:      r[0],
		Unit:      r[1],
		Cell:      r[2],
		IoValue:   r[3],
		SubIoID:   r[4],
		AtID:      r[5],
		ItemCode:  r[6],
		ItemName:  r[7],
		TagNo:     r[8],
		Brand:     r[9],
		TileType:  r[10],
		SizeRaw:   r[11],
		Lot:       r[12],

		SaldoAwal:        num(r[13]),
		ReceiptHP:        num(r[14]),
		InterOrgIn:       num(r[15]),
		InterOrgOut:      num(r[16]),
		Issuing:          num(r[17]),
		HasilProduksi:    num(r[18]),
		KoreksiHP:        num(r[19]),
		Pemakaian:        num(r[20]),
		KoreksiPemakaian: num(r[21]),
		TransferHP:       num(r[22]),
		Bpb:              num(r[23]),
		Bpr:              num(r[24]),
		Adjustment:       num(r[25]),
		Spb:              num(r[26]),
		TacIn:            num(r[27]),
		TacOut:           num(r[28]),
		ShipConfirm:      num(r[29]),
		Other:            num(r[30]),
		SaldoAkhirFile:   num(r[31]),
	}
}

func num(s string) int {
	s = strings.TrimSpace(s)
	if s == "" {
		return 0
	}
	if strings.Contains(s, ",") {
		if strings.Contains(s, ".") {
			s = strings.ReplaceAll(s, ".", "")
		}
		s = strings.ReplaceAll(s, ",", ".")
	}
	f, err := strconv.ParseFloat(s, 64)
	if err != nil {
		return 0
	}
	return int(f)
}
