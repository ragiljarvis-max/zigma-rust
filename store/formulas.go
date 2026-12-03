package store

import "github.com/ragiljarvis-max/zigma-go/importer"

// SaveFormulas mengganti set formula milik satu arsip.
func (s *Store) SaveFormulas(archiveID int64, cells []importer.FormulaCell) error {
	tx, err := s.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if _, err := tx.Exec(`DELETE FROM row_formulas WHERE archive_id=?`, archiveID); err != nil {
		return err
	}
	stmt, err := tx.Prepare(`INSERT INTO row_formulas(archive_id,sheet,source_row,col,ref,formula,cached_value,supported) VALUES(?,?,?,?,?,?,?,?)`)
	if err != nil {
		return err
	}
	defer stmt.Close()
	for _, c := range cells {
		sup := 0
		if c.Supported {
			sup = 1
		}
		if _, err := stmt.Exec(archiveID, c.Sheet, c.Row, c.Col, c.Ref, c.Formula, c.Value, sup); err != nil {
			return err
		}
	}
	return tx.Commit()
}

// CopyFormulas menyalin formula antar arsip (duplicate/restore).
func (s *Store) CopyFormulas(fromID, toID int64) error {
	_, err := s.db.Exec(`INSERT INTO row_formulas(archive_id,sheet,source_row,col,ref,formula,cached_value,supported)
		SELECT ?,sheet,source_row,col,ref,formula,cached_value,supported FROM row_formulas WHERE archive_id=?`, toID, fromID)
	return err
}

// FormulaRow adalah satu rumus untuk satu baris (dipakai tooltip).
type FormulaRow struct {
	Col       int    `json:"col"`
	Ref       string `json:"ref"`
	Formula   string `json:"formula"`
	Value     string `json:"value,omitempty"`
	Supported bool   `json:"supported"`
}

// Formulas mengembalikan map source_row → daftar rumus untuk sheet tertentu.
func (s *Store) Formulas(archiveID int64, sheet string) (map[int][]FormulaRow, error) {
	rows, err := s.db.Query(`SELECT source_row,col,COALESCE(ref,''),COALESCE(formula,''),COALESCE(cached_value,''),supported
		FROM row_formulas WHERE archive_id=? AND sheet=? ORDER BY source_row,col`, archiveID, sheet)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	out := map[int][]FormulaRow{}
	for rows.Next() {
		var row int
		var f FormulaRow
		var sup int
		if err := rows.Scan(&row, &f.Col, &f.Ref, &f.Formula, &f.Value, &sup); err != nil {
			return nil, err
		}
		f.Supported = sup == 1
		out[row] = append(out[row], f)
	}
	return out, nil
}

// FormulaCount: jumlah formula tersimpan (dipakai status UI).
func (s *Store) FormulaCount(archiveID int64) int {
	var n int
	_ = s.db.QueryRow(`SELECT COUNT(*) FROM row_formulas WHERE archive_id=?`, archiveID).Scan(&n)
	return n
}
