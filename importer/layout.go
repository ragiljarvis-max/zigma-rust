package importer

import "strings"

type Layout struct {
	Name    string
	Columns []string
}

var LayoutV1 = Layout{
	Name: "v1",
	Columns: []string{
		"Io Id", "Nama Unit", "Nama Cell", "Io Value", "Sub Io Id", "At Id",
		"Item Code", "Item Name", "Tag No", "M", "T", "Ukuran", "Lot Number",
		"Saldo Awal", "Receipt Hasil Produksi", "Inter Org In", "Inter Org Out",
		"Issuing", "Hasil Produksi", "Koreksi Hasil Produksi", "Pemakaian Produksi",
		"Koreksi Pemakaian Produksi", "Transfer Hasil Produksi", "Bpb", "Bpr",
		"Adjustment", "Spb", "Tac In", "Tac Out", "Ship Confirm", "Other", "Saldo Akhir",
	},
}

func normalize(s string) string {
	return strings.Join(strings.Fields(strings.ToLower(s)), " ")
}

func headerMatches(header []string, layout Layout) bool {
	if len(header) != len(layout.Columns) {
		return false
	}
	for i := range layout.Columns {
		if normalize(header[i]) != normalize(layout.Columns[i]) {
			return false
		}
	}
	return true
}

func headerDiff(header []string, layout Layout) (missing, extra []string, orderOK bool) {
	set := map[string]bool{}
	for _, c := range layout.Columns {
		set[normalize(c)] = true
	}
	got := map[string]bool{}
	for _, c := range header {
		got[normalize(c)] = true
	}
	for _, c := range layout.Columns {
		if !got[normalize(c)] {
			missing = append(missing, c)
		}
	}
	for _, c := range header {
		if !set[normalize(c)] {
			extra = append(extra, c)
		}
	}
	if len(missing) == 0 && len(extra) == 0 && len(header) == len(layout.Columns) {
		for i := range layout.Columns {
			if normalize(header[i]) != normalize(layout.Columns[i]) {
				return missing, extra, false
			}
		}
		return nil, nil, true
	}
	return missing, extra, false
}

// Columns mengembalikan daftar kolom layout (urut) untuk dipakai UI/API.
func (l Layout) ColumnsCopy() []string {
	out := make([]string, len(l.Columns))
	copy(out, l.Columns)
	return out
}
