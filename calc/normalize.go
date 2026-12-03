package calc

import (
	"regexp"
	"strings"
)

var reDigits = regexp.MustCompile(`\d+`)
var reSize = regexp.MustCompile(`(\d+)(?:[.,]\d+)?\s*[xX×]\s*(\d+)(?:[.,]\d+)?`)

func NormalizeSize(raw string) string {
	s := strings.ToUpper(strings.TrimSpace(raw))
	if m := reSize.FindStringSubmatch(s); m != nil {
		return m[1] + "X" + m[2]
	}
	parts := reDigits.FindAllString(s, -1)
	if len(parts) >= 2 {
		return parts[0] + "X" + parts[1]
	}
	if len(parts) == 1 {
		return parts[0]
	}
	return s
}

// SizeOf: ukuran kanonik sebuah baris. Sumber utama Item Name (mis.
// "K ALPHA BLACK 30.00X30.00 (B)" → "30X30"), kolom Ukuran hanya fallback.
func SizeOf(itemName, sizeRaw string) string {
	if reSize.MatchString(strings.ToUpper(itemName)) {
		return NormalizeSize(itemName)
	}
	return NormalizeSize(sizeRaw)
}

func NormalizeBrand(r RowInput) string {
	m := strings.ToUpper(r.Brand)
	if strings.Contains(m, "ASIA") {
		return "A"
	}
	if strings.Contains(m, "PLATINUM") {
		return "P"
	}
	code := strings.ToUpper(r.ItemCode)
	switch {
	case strings.Contains(code, "F1A"), strings.Contains(code, "F2B"),
		strings.Contains(code, "F2Q"), strings.Contains(code, "F2S"):
		return "A"
	case strings.Contains(code, "F1P"):
		return "P"
	}
	return ""
}
