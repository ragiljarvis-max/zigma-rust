package store

import (
	"os"
	"path/filepath"
	"testing"
)

func openTest(t *testing.T) (*Store, string) {
	t.Helper()
	dir := t.TempDir()
	st, err := Open(filepath.Join(dir, "zigma.db"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { st.Close() })
	return st, dir
}

func insertArchive(t *testing.T, st *Store, name string) int64 {
	t.Helper()
	res, err := st.db.Exec(`INSERT INTO archives(kind,name,period_start,period_end,row_count,created_at,updated_at)
	  VALUES('archive',?,?,?,?,?,?)`, name, "2026-10-01", "2026-10-17", 2, now(), now())
	if err != nil {
		t.Fatal(err)
	}
	id, _ := res.LastInsertId()
	for i := 1; i <= 2; i++ {
		if _, err := st.db.Exec(`INSERT INTO stock_rows(archive_id,source_row,cell,item_name,size_key,saldo_awal,saldo_akhir_file,saldo_akhir_calc,total_pallet)
		  VALUES(?,?,?,?,?,?,?,?,?)`, id, i, "PKF-FG21", "K TEST", "40X40", 100, 120, 120, 2); err != nil {
			t.Fatal(err)
		}
	}
	return id
}

func TestBackupRestoreDB(t *testing.T) {
	st, dir := openTest(t)
	insertArchive(t, st, "bulan-okt")
	backupDir := filepath.Join(dir, "backups")

	path, err := st.BackupDB(backupDir)
	if err != nil {
		t.Fatalf("BackupDB: %v", err)
	}
	if _, err := os.Stat(path); err != nil {
		t.Fatalf("file backup tidak ada: %v", err)
	}
	list, err := st.ListBackups(backupDir)
	if err != nil || len(list) != 1 {
		t.Fatalf("ListBackups = %v, err=%v", list, err)
	}
}

func TestZGBRoundTrip(t *testing.T) {
	st, _ := openTest(t)
	id := insertArchive(t, st, "arsip-uji")

	before, _ := st.Rows(id)
	data, err := st.ExportZGB(id)
	if err != nil {
		t.Fatalf("ExportZGB: %v", err)
	}
	if len(data) == 0 {
		t.Fatal("zgb kosong")
	}

	newID, err := st.RestoreZGB(data, nil)
	if err != nil {
		t.Fatalf("RestoreZGB: %v", err)
	}
	after, _ := st.Rows(newID)
	if len(after) != len(before) {
		t.Fatalf("baris restore = %d, mau %d", len(after), len(before))
	}
	var sumBefore, sumAfter int
	for i := range before {
		sumBefore += before[i].SaldoCalc
		sumAfter += after[i].SaldoCalc
	}
	if sumBefore != sumAfter {
		t.Errorf("Σ saldo beda: %d vs %d", sumBefore, sumAfter)
	}
}

func TestZGBRejectsCorrupt(t *testing.T) {
	st, _ := openTest(t)
	id := insertArchive(t, st, "arsip-uji")
	data, err := st.ExportZGB(id)
	if err != nil {
		t.Fatal(err)
	}
	// rusak isi zip dengan mengubah byte di-tengah
	bad := append([]byte(nil), data...)
	for i := len(bad) / 2; i < len(bad)/2+16 && i < len(bad); i++ {
		bad[i] ^= 0xFF
	}
	if _, err := st.RestoreZGB(bad, nil); err == nil {
		t.Fatal("mau menolak .zgb rusak")
	}
}

func TestHardDeleteOnlyFromTrash(t *testing.T) {
	st, _ := openTest(t)
	id := insertArchive(t, st, "arsip-uji")
	if err := st.HardDelete(id); err == nil {
		t.Fatal("hard delete arsip aktif harus ditolak")
	}
	if err := st.SetDeleted(id, true); err != nil {
		t.Fatal(err)
	}
	if err := st.HardDelete(id); err != nil {
		t.Fatalf("hard delete dari sampah: %v", err)
	}
	list, _ := st.ListArchives(true)
	for _, a := range list {
		if a.ID == id {
			t.Error("arsip masih ada setelah hard delete")
		}
	}
}
