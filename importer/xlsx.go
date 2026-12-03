package importer

import (
	"github.com/xuri/excelize/v2"
)

func readXLSX(path string) ([]sheetData, error) {
	f, err := excelize.OpenFile(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()
	var sheets []sheetData
	for _, name := range f.GetSheetList() {
		rows, err := f.GetRows(name)
		if err != nil {
			continue
		}
		sheets = append(sheets, sheetData{Name: name, Rows: rows})
	}
	return sheets, nil
}
