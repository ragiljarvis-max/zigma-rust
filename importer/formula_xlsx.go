package importer

import (
	"strconv"

	"github.com/xuri/excelize/v2"
)

// extractXLSXFormulas membaca formula dari sheet tertentu memakai excelize.
func extractXLSXFormulas(path string, sheets map[string]string) ([]FormulaCell, error) {
	f, err := excelize.OpenFile(path)
	if err != nil {
		return nil, err
	}
	defer f.Close()

	var out []FormulaCell
	for sheetName, mapName := range sheets {
		rows, err := f.GetRows(sheetName)
		if err != nil {
			continue
		}
		for i := range rows {
			for col := 0; col < 64; col++ {
				ref, err := excelize.CoordinatesToCellName(col+1, i+1)
				if err != nil {
					continue
				}
				formula, err := f.GetCellFormula(sheetName, ref)
				if err != nil || formula == "" {
					continue
				}
				value, _ := f.GetCellValue(sheetName, ref)
				cell := FormulaCell{
					Sheet:     mapName,
					Row:       i + 1,
					Col:       col,
					Ref:       ref,
					Formula:   "=" + formula,
					Value:     value,
					Supported: true,
				}
				if _, err := strconv.ParseFloat(value, 64); err != nil {
					cell.Value = ""
				}
				out = append(out, cell)
			}
		}
	}
	return out, nil
}
