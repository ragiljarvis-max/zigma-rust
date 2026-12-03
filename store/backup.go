package store

import (
	"archive/zip"
	"bytes"
	"crypto/sha256"
	"database/sql"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"time"
)

type zgbManifest struct {
	Version   string  `json:"version"`
	Archive   Archive `json:"archive"`
	RowsSHA   string  `json:"rows_sha256"`
	CreatedAt string  `json:"created_at"`
}

func (s *Store) Move(id int64, parentID *int64) error {
	_, err := s.db.Exec(`UPDATE archives SET parent_id=?, updated_at=? WHERE id=?`, parentID, now(), id)
	return err
}

func (s *Store) HardDelete(id int64) error {
	ar, err := s.Archive(id)
	if err != nil {
		return err
	}
	if ar.DeletedAt == "" {
		return fmt.Errorf("hard delete hanya dari Sampah")
	}
	if ar.Locked == 1 {
		return fmt.Errorf("arsip terkunci")
	}
	tx, err := s.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if _, err := tx.Exec(`DELETE FROM stock_rows WHERE archive_id=?`, id); err != nil {
		return err
	}
	if _, err := tx.Exec(`DELETE FROM archives WHERE id=?`, id); err != nil {
		return err
	}
	return tx.Commit()
}

func (s *Store) BackupDB(backupDir string) (string, error) {
	if err := os.MkdirAll(backupDir, 0o755); err != nil {
		return "", err
	}
	name := fmt.Sprintf("zigma_%s.db", time.Now().UTC().Format("20060102-150405"))
	dest := filepath.Join(backupDir, name)
	var v string
	if err := s.db.QueryRow(`SELECT COALESCE((SELECT value FROM parameters WHERE key='grid_total_rows'),'164')`).Scan(&v); err != nil && err != sql.ErrNoRows {
		return "", err
	}
	if _, err := s.db.Exec(`VACUUM INTO ?`, dest); err != nil {
		return "", err
	}
	return dest, nil
}

func (s *Store) ListBackups(backupDir string) ([]string, error) {
	entries, err := os.ReadDir(backupDir)
	if err != nil {
		if os.IsNotExist(err) {
			return nil, nil
		}
		return nil, err
	}
	var out []string
	for _, e := range entries {
		if !e.IsDir() && filepath.Ext(e.Name()) == ".db" {
			out = append(out, e.Name())
		}
	}
	return out, nil
}

func (s *Store) ExportZGB(id int64) ([]byte, error) {
	ar, err := s.Archive(id)
	if err != nil {
		return nil, err
	}
	rows, err := s.Rows(id)
	if err != nil {
		return nil, err
	}
	var rowsBuf bytes.Buffer
	enc := json.NewEncoder(&rowsBuf)
	for _, r := range rows {
		if err := enc.Encode(r); err != nil {
			return nil, err
		}
	}
	sum := sha256.Sum256(rowsBuf.Bytes())

	man := zgbManifest{
		Version:   "0.1.0",
		Archive:   ar,
		RowsSHA:   hex.EncodeToString(sum[:]),
		CreatedAt: time.Now().UTC().Format(time.RFC3339),
	}
	manBuf, _ := json.MarshalIndent(man, "", "  ")

	var out bytes.Buffer
	zw := zip.NewWriter(&out)
	if err := addZip(zw, "manifest.json", manBuf); err != nil {
		return nil, err
	}
	if err := addZip(zw, "rows.jsonl", rowsBuf.Bytes()); err != nil {
		return nil, err
	}
	if err := zw.Close(); err != nil {
		return nil, err
	}
	return out.Bytes(), nil
}

func addZip(zw *zip.Writer, name string, data []byte) error {
	w, err := zw.Create(name)
	if err != nil {
		return err
	}
	_, err = w.Write(data)
	return err
}

func (s *Store) RestoreZGB(data []byte, parentID *int64) (int64, error) {
	zr, err := zip.NewReader(bytes.NewReader(data), int64(len(data)))
	if err != nil {
		return 0, fmt.Errorf("bukan berkas .zgb yang sah")
	}
	var man zgbManifest
	var rowsRaw []byte
	for _, f := range zr.File {
		switch f.Name {
		case "manifest.json":
			b, err := readZip(f)
			if err != nil {
				return 0, err
			}
			if err := json.Unmarshal(b, &man); err != nil {
				return 0, err
			}
		case "rows.jsonl":
			b, err := readZip(f)
			if err != nil {
				return 0, err
			}
			rowsRaw = b
		}
	}
	if man.Version == "" {
		return 0, fmt.Errorf("manifest tidak ditemukan")
	}
	sum := sha256.Sum256(rowsRaw)
	if hex.EncodeToString(sum[:]) != man.RowsSHA {
		return 0, fmt.Errorf("checksum rusak — restore ditolak")
	}

	tx, err := s.db.Begin()
	if err != nil {
		return 0, err
	}
	defer tx.Rollback()

	pid := parentID
	if pid == nil {
		pid = man.Archive.ParentID
	}
	res, err := tx.Exec(`INSERT INTO archives(parent_id,kind,name,auto,source_file,sha256,sheet,layout_version,period_start,period_end,row_count,note,params_snapshot,cell_selection,created_at,updated_at)
	 VALUES(?,?,?,0,?,?,?,?,?,?,?,?,?,?,?,?)`,
		pid, "archive", man.Archive.Name, man.Archive.SourceFile, man.Archive.SHA256, man.Archive.Sheet,
		man.Archive.LayoutVersion, man.Archive.PeriodStart, man.Archive.PeriodEnd, man.Archive.RowCount,
		man.Archive.Note, "", man.Archive.CellSelection, now(), now())
	if err != nil {
		return 0, err
	}
	id, _ := res.LastInsertId()

	dec := json.NewDecoder(bytes.NewReader(rowsRaw))
	stmt, err := tx.Prepare(`INSERT INTO stock_rows(archive_id,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
	 saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
	 inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
	 saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch,io_id,io_value,sub_io_id,at_id,tag_no)
	 VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)`)
	if err != nil {
		return 0, err
	}
	defer stmt.Close()
	for {
		var r Row
		if err := dec.Decode(&r); err == io.EOF {
			break
		} else if err != nil {
			return 0, err
		}
		if _, err := stmt.Exec(id, r.SourceRow, r.Cell, "", r.ItemCode, r.ItemName, r.Brand, "", r.SizeRaw, r.SizeKey, r.Lot,
			r.SaldoAwal, r.ReceiptHP, r.HasilProd, r.Spb, r.TacIn, r.TacOut, r.Adjustment, r.Bpr,
			r.InterOrgIn, r.InterOrgOut, r.Issuing, r.KoreksiHP, r.Pemakaian, r.KoreksiPemakaian, r.TransferHP, r.Bpb, r.ShipConfirm, r.Other,
			r.SaldoAkhirFile, r.SaldoCalc, r.TotalP, r.Mismatch,
			r.IoID, r.IoValue, r.SubIoID, r.AtID, r.TagNo); err != nil {
			return 0, err
		}
	}
	if err := tx.Commit(); err != nil {
		return 0, err
	}
	return id, nil
}

func readZip(f *zip.File) ([]byte, error) {
	rc, err := f.Open()
	if err != nil {
		return nil, err
	}
	defer rc.Close()
	return io.ReadAll(rc)
}
