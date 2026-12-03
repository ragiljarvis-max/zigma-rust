package importer

import (
	"strings"

	"github.com/shakinm/xlsReader/xls"
)

func readXLS(path string) ([]sheetData, error) {
	wb, err := xls.OpenFile(path)
	if err != nil {
		return nil, err
	}
	var sheets []sheetData
	for i := 0; i < wb.GetNumberSheets(); i++ {
		sh, err := wb.GetSheet(i)
		if err != nil {
			continue
		}
		var rows [][]string
		for _, r := range sh.GetRows() {
			cols := r.GetCols()
			rec := make([]string, 0, len(cols))
			for _, c := range cols {
				rec = append(rec, strings.TrimSpace(c.GetString()))
			}
			rows = append(rows, rec)
		}
		sheets = append(sheets, sheetData{Name: sh.GetName(), Rows: rows})
	}
	return sheets, nil
}
