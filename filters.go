package main

// filters.go — filter multi-baris untuk Eksplorasi Data.
// Baris filter dikirim berulang sebagai ?f=kolom|mode|nilai; semua baris AND.

import (
	"math"
	"strconv"
	"strings"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

// filterCols: kolom yang bisa difilter. Num=true → mode angka.
var filterCols = []struct {
	ID    string
	Label string
	Num   bool
}{
	{"source_row", "Src", true},
	{"cell", "Cell", false},
	{"item_name", "Item Name", false},
	{"brand", "M", false},
	{"lot", "Lot", false},
	{"size", "Ukuran", false},
	{"saldo_awal", "S.Awal", true},
	{"hasil_produksi", "HP", true},
	{"spb", "Spb", true},
	{"tac_in", "T.in", true},
	{"tac_out", "T.Out", true},
	{"saldo_akhir", "S.Akhir", true},
	{"total_pallet", "Total P", true},
}

type filterRule struct {
	Col  string
	Mode string
	Val  string
}

// parseFilterRules: "f" berulang → daftar aturan; baris tak lengkap/tak dikenal dilewati.
func parseFilterRules(vals []string) []filterRule {
	var out []filterRule
	for _, raw := range vals {
		parts := strings.SplitN(raw, "|", 3)
		if len(parts) < 2 {
			continue
		}
		col := strings.TrimSpace(parts[0])
		mode := strings.ToLower(strings.TrimSpace(parts[1]))
		val := ""
		if len(parts) > 2 {
			val = strings.TrimSpace(parts[2])
		}
		if col == "" || !knownFilterCol(col) || !knownFilterMode(mode, col) {
			continue
		}
		out = append(out, filterRule{Col: col, Mode: mode, Val: val})
	}
	return out
}

func knownFilterCol(col string) bool {
	for _, c := range filterCols {
		if c.ID == col {
			return true
		}
	}
	return false
}

func filterColIsNum(col string) bool {
	for _, c := range filterCols {
		if c.ID == col {
			return c.Num
		}
	}
	return false
}

// knownFilterMode: mode teks & angka (alias Indonesia diterima juga).
func knownFilterMode(mode, col string) bool {
	text := map[string]bool{"contains": true, "mengandung": true, "eq": true, "sama": true,
		"starts": true, "diawali": true, "ends": true, "diakhiri": true,
		"filled": true, "ada": true, "empty": true, "kosong": true}
	num := map[string]bool{"eq": true, "gt": true, "gte": true, "lt": true, "lte": true,
		"filled": true, "ada": true, "empty": true, "kosong": true}
	if filterColIsNum(col) {
		return num[mode]
	}
	return text[mode]
}

// filterValueOf: nilai kolom sebagai teks + angka.
func filterValueOf(r calc.RowResult, col string) (string, float64) {
	switch col {
	case "source_row":
		return strconv.Itoa(r.SourceRow), float64(r.SourceRow)
	case "cell":
		return r.Cell, math.NaN()
	case "item_name":
		return r.ItemName, math.NaN()
	case "brand":
		return r.BrandCode, math.NaN()
	case "lot":
		return r.Lot, math.NaN()
	case "size":
		return r.SizeKey, math.NaN()
	case "saldo_awal":
		return strconv.Itoa(r.SaldoAwal), float64(r.SaldoAwal)
	case "hasil_produksi":
		return strconv.Itoa(r.ReceiptHP), float64(r.ReceiptHP)
	case "spb":
		return strconv.Itoa(r.Spb), float64(r.Spb)
	case "tac_in":
		return strconv.Itoa(r.TacIn), float64(r.TacIn)
	case "tac_out":
		return strconv.Itoa(r.TacOut), float64(r.TacOut)
	case "saldo_akhir":
		return strconv.Itoa(r.SaldoCalc), float64(r.SaldoCalc)
	case "total_pallet":
		return strconv.Itoa(r.TotalP), float64(r.TotalP)
	}
	return "", math.NaN()
}

func matchFilterRule(r calc.RowResult, f filterRule) bool {
	text, num := filterValueOf(r, f.Col)
	if filterColIsNum(f.Col) {
		switch f.Mode {
		case "filled", "ada":
			return !math.IsNaN(num) && num != 0
		case "empty", "kosong":
			return math.IsNaN(num) || num == 0
		}
		want, err := strconv.ParseFloat(strings.Replace(f.Val, ",", ".", 1), 64)
		if err != nil {
			return false
		}
		switch f.Mode {
		case "eq":
			return num == want
		case "gt":
			return num > want
		case "gte":
			return num >= want
		case "lt":
			return num < want
		case "lte":
			return num <= want
		}
		return false
	}
	hay := strings.ToLower(strings.TrimSpace(text))
	switch f.Mode {
	case "filled", "ada":
		return hay != ""
	case "empty", "kosong":
		return hay == ""
	}
	val := strings.ToLower(f.Val)
	switch f.Mode {
	case "contains", "mengandung":
		// token dipisah spasi, urutan bebas, semua harus ada.
		if val == "" {
			return true
		}
		for _, tok := range strings.Fields(val) {
			if !strings.Contains(hay, tok) {
				return false
			}
		}
		return true
	case "eq", "sama":
		return hay == val
	case "starts", "diawali":
		return val != "" && strings.HasPrefix(hay, val)
	case "ends", "diakhiri":
		return val != "" && strings.HasSuffix(hay, val)
	}
	return false
}

// applyFilters: semua aturan AND.
func applyFilters(rows []calc.RowResult, rules []filterRule) []calc.RowResult {
	if len(rules) == 0 {
		return rows
	}
	out := make([]calc.RowResult, 0, len(rows))
	for _, r := range rows {
		ok := true
		for _, f := range rules {
			if !matchFilterRule(r, f) {
				ok = false
				break
			}
		}
		if ok {
			out = append(out, r)
		}
	}
	return out
}

// applyFiltersAny: satu baris lolos bila MINIMAL satu aturan cocok (OR).
func applyFiltersAny(rows []calc.RowResult, rules []filterRule) []calc.RowResult {
	if len(rules) == 0 {
		return rows
	}
	out := make([]calc.RowResult, 0, len(rows))
	for _, r := range rows {
		for _, f := range rules {
			if matchFilterRule(r, f) {
				out = append(out, r)
				break
			}
		}
	}
	return out
}
