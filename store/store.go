package store

import (
	"database/sql"
	"encoding/json"
	"fmt"
	"strings"
	"time"

	_ "modernc.org/sqlite"

	"github.com/ragiljarvis-max/zigma-go/calc"
	"github.com/ragiljarvis-max/zigma-go/exporter"
	"github.com/ragiljarvis-max/zigma-go/importer"
)

type Store struct {
	db *sql.DB
}

type Archive struct {
	ID             int64  `json:"id"`
	ParentID       *int64 `json:"parent_id"`
	Kind           string `json:"kind"`
	Name           string `json:"name"`
	Auto           int    `json:"auto"`
	Locked         int    `json:"locked"`
	DeletedAt      string `json:"deleted_at"`
	SourceFile     string `json:"source_file"`
	SHA256         string `json:"sha256"`
	Sheet          string `json:"sheet"`
	LayoutVersion  string `json:"layout_version"`
	PeriodStart    string `json:"period_start"`
	PeriodEnd      string `json:"period_end"`
	RowCount       int    `json:"row_count"`
	Note           string `json:"note"`
	CellSelection  string `json:"cell_selection"`
	ParamProfileID int64  `json:"param_profile_id,omitempty"`
	ProfileName    string `json:"param_profile_name,omitempty"`
	CreatedAt      string `json:"created_at"`
	UpdatedAt      string `json:"updated_at"`
}

type Row struct {
	ID         int64
	ArchiveID  int64
	SourceRow  int
	Cell       string
	Unit       string
	ItemCode   string
	ItemName   string
	Brand      string
	TileType   string
	SizeRaw    string
	SizeKey    string
	Lot        string
	IoID       string
	IoValue    string
	SubIoID    string
	AtID       string
	TagNo      string
	SaldoAwal  int
	ReceiptHP  int
	HasilProd  int
	Spb        int
	TacIn      int
	TacOut     int
	Adjustment int
	Bpr        int

	InterOrgIn       int
	InterOrgOut      int
	Issuing          int
	KoreksiHP        int
	Pemakaian        int
	KoreksiPemakaian int
	TransferHP       int
	Bpb              int
	ShipConfirm      int
	Other            int

	SaldoAkhirFile int
	SaldoCalc      int
	TotalP         int
	Mismatch       int
}

const schema = `
CREATE TABLE IF NOT EXISTS archives (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  parent_id INTEGER,
  kind TEXT NOT NULL DEFAULT 'archive',
  name TEXT NOT NULL,
  auto INTEGER NOT NULL DEFAULT 0,
  locked INTEGER NOT NULL DEFAULT 0,
  locked_at TEXT, locked_by TEXT,
  deleted_at TEXT,
  source_file TEXT, sha256 TEXT, sheet TEXT, layout_version TEXT,
  period_start TEXT, period_end TEXT,
  row_count INTEGER DEFAULT 0, note TEXT,
  params_snapshot TEXT, cell_selection TEXT,
  created_at TEXT, updated_at TEXT
);
CREATE TABLE IF NOT EXISTS stock_rows (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  archive_id INTEGER NOT NULL,
  source_row INTEGER, cell TEXT, unit TEXT, item_code TEXT, item_name TEXT,
  brand TEXT, tile_type TEXT, size_raw TEXT, size_key TEXT, lot TEXT,
  saldo_awal INTEGER, receipt_hp INTEGER, hasil_produksi INTEGER, spb INTEGER,
  tac_in INTEGER, tac_out INTEGER, adjustment INTEGER, bpr INTEGER,
  inter_org_in INTEGER, inter_org_out INTEGER, issuing INTEGER,
  koreksi_hp INTEGER, pemakaian INTEGER, koreksi_pemakaian INTEGER,
  transfer_hp INTEGER, bpb INTEGER, ship_confirm INTEGER, other INTEGER,
  saldo_akhir_file INTEGER, saldo_akhir_calc INTEGER, total_pallet INTEGER, mismatch INTEGER
);
CREATE INDEX IF NOT EXISTS idx_rows_archive ON stock_rows(archive_id);
CREATE INDEX IF NOT EXISTS idx_rows_cell ON stock_rows(cell);
CREATE INDEX IF NOT EXISTS idx_rows_size ON stock_rows(size_key);
CREATE TABLE IF NOT EXISTS parameters (key TEXT PRIMARY KEY, value TEXT, unit TEXT, updated_at TEXT);
CREATE TABLE IF NOT EXISTS size_params (
  size_key TEXT PRIMARY KEY, dus_per_pallet INTEGER, pallets_per_row INTEGER, row_alloc_pct REAL
);
CREATE TABLE IF NOT EXISTS audit_log (
  id INTEGER PRIMARY KEY AUTOINCREMENT, entity TEXT, entity_id TEXT, field TEXT,
  old_value TEXT, new_value TEXT, actor TEXT, created_at TEXT
);
CREATE TABLE IF NOT EXISTS exports (
  id INTEGER PRIMARY KEY AUTOINCREMENT, archive_id INTEGER, format TEXT, created_at TEXT
);
CREATE TABLE IF NOT EXISTS row_formulas (
  archive_id INTEGER NOT NULL, sheet TEXT NOT NULL, source_row INTEGER NOT NULL,
  col INTEGER NOT NULL, ref TEXT, formula TEXT, cached_value TEXT,
  supported INTEGER NOT NULL DEFAULT 1
);
CREATE INDEX IF NOT EXISTS idx_formulas_archive ON row_formulas(archive_id, sheet);
CREATE TABLE IF NOT EXISTS param_profiles (
  id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL,
  params_json TEXT NOT NULL, is_default INTEGER NOT NULL DEFAULT 0,
  created_at TEXT, updated_at TEXT
);
CREATE TABLE IF NOT EXISTS archive_prefs (
  archive_id INTEGER NOT NULL, key TEXT NOT NULL, value TEXT,
  updated_at TEXT, PRIMARY KEY(archive_id,key)
);
`

func Open(path string) (*Store, error) {
	dsn := fmt.Sprintf("file:%s?_pragma=foreign_keys(1)&_pragma=journal_mode(WAL)&_pragma=busy_timeout(5000)", path)
	db, err := sql.Open("sqlite", dsn)
	if err != nil {
		return nil, err
	}
	db.SetMaxOpenConns(1)
	if err := db.Ping(); err != nil {
		db.Close()
		return nil, err
	}
	s := &Store{db: db}
	if err := s.migrate(); err != nil {
		db.Close()
		return nil, err
	}
	return s, nil
}

func (s *Store) Close() error { return s.db.Close() }

func (s *Store) migrate() error {
	// Tabel dasar (tanpa kolom yang bergantung versi).
	if _, err := s.db.Exec(schema); err != nil {
		return err
	}

	ver := 0
	_ = s.db.QueryRow(`PRAGMA user_version`).Scan(&ver)

	if err := s.seedParams(calc.EmptyParams()); err != nil {
		return err
	}
	if err := s.ensureColumns(); err != nil {
		return err
	}
	if err := s.migrateProfiles(); err != nil {
		return err
	}
	if err := s.stripDefaultHardcode(); err != nil {
		return err
	}
	if _, err := s.db.Exec(`PRAGMA user_version = 3`); err != nil {
		return err
	}
	_ = ver
	return nil
}

// ensureColumns menambahkan kolom provenance profil pada archives (idempoten).
func (s *Store) ensureColumns() error {
	cols := map[string]string{
		"param_profile_id":   "INTEGER",
		"param_profile_name": "TEXT",
	}
	for col, typ := range cols {
		var name string
		err := s.db.QueryRow(`SELECT name FROM pragma_table_info('archives') WHERE name=?`, col).Scan(&name)
		if err == nil {
			continue
		}
		if err := func() error {
			_, e := s.db.Exec(fmt.Sprintf(`ALTER TABLE archives ADD COLUMN %s %s`, col, typ))
			return e
		}(); err != nil {
			return err
		}
	}
	// kolom tambahan stock_rows (layout 32 kolom penuh)
	for col, typ := range map[string]string{
		"io_id": "TEXT", "io_value": "TEXT", "sub_io_id": "TEXT", "at_id": "TEXT", "tag_no": "TEXT",
	} {
		var n string
		if s.db.QueryRow(`SELECT name FROM pragma_table_info('stock_rows') WHERE name=?`, col).Scan(&n) == nil {
			continue
		}
		if _, err := s.db.Exec(fmt.Sprintf(`ALTER TABLE stock_rows ADD COLUMN %s %s`, col, typ)); err != nil {
			return err
		}
	}
	return nil
}

// migrateProfiles membuat profil default dari parameter global lama lalu
// mengisi snapshot arsip yang masih kosong (idempoten).
func (s *Store) migrateProfiles() error {
	var n int
	if err := s.db.QueryRow(`SELECT COUNT(*) FROM param_profiles`).Scan(&n); err != nil {
		return err
	}
	if n == 0 {
		p, err := s.Params()
		if err != nil {
			return err
		}
		b, err := json.Marshal(p)
		if err != nil {
			return err
		}
		if _, err := s.db.Exec(
			`INSERT INTO param_profiles(name,params_json,is_default,created_at,updated_at) VALUES(?,?,1,?,?)`,
			"Default", string(b), now(), now()); err != nil {
			return err
		}
	}

	// Backfill snapshot arsip yang kosong memakai profil default.
	var defJSON string
	if err := s.db.QueryRow(`SELECT params_json FROM param_profiles WHERE is_default=1 ORDER BY id LIMIT 1`).Scan(&defJSON); err != nil {
		defJSON = ""
	}
	if defJSON == "" {
		return nil
	}
	rows, err := s.db.Query(`SELECT id FROM archives WHERE COALESCE(params_snapshot,'')=''`)
	if err != nil {
		return err
	}
	var ids []int64
	for rows.Next() {
		var id int64
		if err := rows.Scan(&id); err == nil {
			ids = append(ids, id)
		}
	}
	rows.Close()
	for _, id := range ids {
		if _, err := s.db.Exec(`UPDATE archives SET params_snapshot=? WHERE id=?`, defJSON, id); err != nil {
			return err
		}
	}
	return nil
}

func now() string { return time.Now().UTC().Format(time.RFC3339) }

// stripDefaultHardcode mengosongkan profil "Default" hanya bila isinya persis
// sama dengan calc.DefaultParams() (hardcode lama). Profil yang sudah diedit
// user tidak disentuh. Idempoten.
func (s *Store) stripDefaultHardcode() error {
	rows, err := s.db.Query(`SELECT id,params_json FROM param_profiles WHERE is_default=1`)
	if err != nil {
		return err
	}
	type hit struct {
		id  int64
		raw string
	}
	var hits []hit
	for rows.Next() {
		var h hit
		if err := rows.Scan(&h.id, &h.raw); err != nil {
			rows.Close()
			return err
		}
		hits = append(hits, h)
	}
	rows.Close()
	hard, _ := json.Marshal(calc.DefaultParams())
	empty, _ := json.Marshal(calc.EmptyParams())
	for _, h := range hits {
		if h.raw == string(hard) {
			if _, err := s.db.Exec(`UPDATE param_profiles SET params_json=?, updated_at=? WHERE id=?`, string(empty), now(), h.id); err != nil {
				return err
			}
		}
	}
	return nil
}

func (s *Store) seedParams(p calc.Params) error {
	var n int
	if err := s.db.QueryRow(`SELECT COUNT(*) FROM size_params`).Scan(&n); err != nil {
		return err
	}
	if n > 0 {
		return nil
	}
	for size := range p.DusPerPallet {
		if _, err := s.db.Exec(
			`INSERT OR IGNORE INTO size_params(size_key,dus_per_pallet,pallets_per_row,row_alloc_pct) VALUES(?,?,?,?)`,
			size, p.DusPerPallet[size], p.PalletsPerRow[size], p.RowAllocPct[size]); err != nil {
			return err
		}
	}
	_, err := s.db.Exec(`INSERT OR IGNORE INTO parameters(key,value,unit,updated_at) VALUES('grid_total_rows',?,?,?)`,
		fmt.Sprintf("%d", p.GridTotalRows), "baris", now())
	return err
}

func (s *Store) Params() (calc.Params, error) {
	p := calc.Params{
		DusPerPallet:  map[string]int{},
		PalletsPerRow: map[string]int{},
		RowAllocPct:   map[string]float64{},
	}
	rows, err := s.db.Query(`SELECT size_key,dus_per_pallet,pallets_per_row,row_alloc_pct FROM size_params`)
	if err != nil {
		return p, err
	}
	defer rows.Close()
	for rows.Next() {
		var k string
		var d, pr int
		var alloc float64
		if err := rows.Scan(&k, &d, &pr, &alloc); err != nil {
			return p, err
		}
		p.DusPerPallet[k] = d
		p.PalletsPerRow[k] = pr
		p.RowAllocPct[k] = alloc
	}
	var v string
	if err := s.db.QueryRow(`SELECT value FROM parameters WHERE key='grid_total_rows'`).Scan(&v); err == nil {
		fmt.Sscanf(v, "%d", &p.GridTotalRows)
	}
	return p, nil
}

func (s *Store) SaveParams(p calc.Params, actor string) error {
	tx, err := s.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	for k, d := range p.DusPerPallet {
		if _, err := tx.Exec(
			`INSERT INTO size_params(size_key,dus_per_pallet,pallets_per_row,row_alloc_pct) VALUES(?,?,?,?)
			 ON CONFLICT(size_key) DO UPDATE SET dus_per_pallet=excluded.dus_per_pallet,
			 pallets_per_row=excluded.pallets_per_row, row_alloc_pct=excluded.row_alloc_pct`,
			k, d, p.PalletsPerRow[k], p.RowAllocPct[k]); err != nil {
			return err
		}
	}
	if _, err := tx.Exec(
		`INSERT INTO parameters(key,value,unit,updated_at) VALUES('grid_total_rows',?,?,?)
		 ON CONFLICT(key) DO UPDATE SET value=excluded.value, updated_at=excluded.updated_at`,
		fmt.Sprintf("%d", p.GridTotalRows), "baris", now()); err != nil {
		return err
	}
	return tx.Commit()
}

func (s *Store) CreateArchive(wb *importer.Workbook, name, periodStart, periodEnd string, params calc.Params, computed []calc.RowResult, sha string) (int64, error) {
	tx, err := s.db.Begin()
	if err != nil {
		return 0, err
	}
	defer tx.Rollback()

	if err := s.ensureAutoGroup(tx, periodStart); err != nil {
		return 0, err
	}
	parent := autoGroupIDTx(tx, periodStart)
	ps, _ := json.Marshal(params)

	sel, _ := json.Marshal([]string{})
	res, err := tx.Exec(
		`INSERT INTO archives(parent_id,kind,name,auto,source_file,sha256,sheet,layout_version,period_start,period_end,row_count,params_snapshot,cell_selection,created_at,updated_at)
		 VALUES(?,?,?,0,?,?,?,?,?,?,?,?,?,?,?)`,
		parent, "archive", name, wb.File, sha, wb.Sheet, wb.Layout, periodStart, periodEnd, len(computed), string(ps), string(sel), now(), now())
	if err != nil {
		return 0, err
	}
	id, _ := res.LastInsertId()

	stmt, err := tx.Prepare(`INSERT INTO stock_rows(archive_id,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
	 saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
	 inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
	 saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch,io_id,io_value,sub_io_id,at_id,tag_no)
	 VALUES(` + strings.TrimSuffix(strings.Repeat("?,", 38), ",") + `)`)
	if err != nil {
		return 0, err
	}
	defer stmt.Close()

	for i, r := range computed {
		if _, err := stmt.Exec(id, r.SourceRow, r.Cell, "", r.ItemCode, r.ItemName, r.Brand, "", r.SizeRaw, r.SizeKey, r.Lot,
			r.SaldoAwal, r.ReceiptHP, r.HasilProd, r.Spb, r.TacIn, r.TacOut, r.Adjustment, r.Bpr,
			r.InterOrgIn, r.InterOrgOut, r.Issuing, r.KoreksiHP, r.Pemakaian, r.KoreksiPemakaian, r.TransferHP, r.Bpb, r.ShipConfirm, r.Other,
			r.SaldoAkhir, r.SaldoCalc, r.TotalP, boolInt(r.Mismatch),
			r.IoID, r.IoValue, r.SubIoID, r.AtID, r.TagNo); err != nil {
			_ = i
			return 0, err
		}
	}
	if err := tx.Commit(); err != nil {
		return 0, err
	}
	return id, nil
}

func boolInt(b bool) int {
	if b {
		return 1
	}
	return 0
}

func (s *Store) ensureAutoGroup(tx *sql.Tx, periodStart string) error {
	year, month := groupParts(periodStart)
	if year == "" {
		return nil
	}
	var yID int64
	err := tx.QueryRow(`SELECT id FROM archives WHERE kind='folder' AND name=? AND auto=1`, year).Scan(&yID)
	if err == sql.ErrNoRows {
		res, ierr := tx.Exec(`INSERT INTO archives(parent_id,kind,name,auto,created_at,updated_at) VALUES(NULL,'folder',?,1,?,?)`, year, now(), now())
		if ierr != nil {
			return ierr
		}
		yID, _ = res.LastInsertId()
	} else if err != nil {
		return err
	}
	var mID int64
	err = tx.QueryRow(`SELECT id FROM archives WHERE kind='folder' AND name=? AND auto=1`, month).Scan(&mID)
	if err == sql.ErrNoRows {
		if _, ierr := tx.Exec(`INSERT INTO archives(parent_id,kind,name,auto,created_at,updated_at) VALUES(?,'folder',?,1,?,?)`, yID, month, now(), now()); ierr != nil {
			return ierr
		}
	} else if err != nil {
		return err
	}
	return nil
}

func autoGroupIDTx(tx *sql.Tx, periodStart string) *int64 {
	_, month := groupParts(periodStart)
	if month == "" {
		return nil
	}
	var id int64
	if err := tx.QueryRow(`SELECT id FROM archives WHERE kind='folder' AND name=? AND auto=1`, month).Scan(&id); err != nil {
		return nil
	}
	return &id
}

func groupParts(periodStart string) (string, string) {
	if len(periodStart) < 7 {
		return "", ""
	}
	return periodStart[:4], periodStart[:7]
}

func (s *Store) HasData() bool {
	var n int
	_ = s.db.QueryRow(`SELECT COUNT(*) FROM archives WHERE kind='archive' AND deleted_at IS NULL`).Scan(&n)
	return n > 0
}

func (s *Store) ListArchives(includeTrash bool) ([]Archive, error) {
	q := `SELECT id,parent_id,kind,name,auto,locked,COALESCE(deleted_at,''),COALESCE(source_file,''),COALESCE(sha256,''),COALESCE(sheet,''),COALESCE(layout_version,''),COALESCE(period_start,''),COALESCE(period_end,''),row_count,COALESCE(note,''),COALESCE(cell_selection,''),COALESCE(created_at,''),COALESCE(updated_at,'') FROM archives`
	if !includeTrash {
		q += ` WHERE deleted_at IS NULL`
	}
	q += ` ORDER BY kind DESC, name`
	rows, err := s.db.Query(q)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []Archive
	for rows.Next() {
		var a Archive
		var parent sql.NullInt64
		if err := rows.Scan(&a.ID, &parent, &a.Kind, &a.Name, &a.Auto, &a.Locked, &a.DeletedAt, &a.SourceFile, &a.SHA256, &a.Sheet, &a.LayoutVersion, &a.PeriodStart, &a.PeriodEnd, &a.RowCount, &a.Note, &a.CellSelection, &a.CreatedAt, &a.UpdatedAt); err != nil {
			return nil, err
		}
		if parent.Valid {
			v := parent.Int64
			a.ParentID = &v
		}
		out = append(out, a)
	}
	return out, nil
}

func (s *Store) Archive(id int64) (Archive, error) {
	var a Archive
	var parent sql.NullInt64
	err := s.db.QueryRow(`SELECT id,parent_id,kind,name,auto,locked,COALESCE(deleted_at,''),COALESCE(source_file,''),COALESCE(sha256,''),COALESCE(sheet,''),COALESCE(layout_version,''),COALESCE(period_start,''),COALESCE(period_end,''),row_count,COALESCE(note,''),COALESCE(cell_selection,''),COALESCE(param_profile_id,0),COALESCE(param_profile_name,''),COALESCE(created_at,''),COALESCE(updated_at,'') FROM archives WHERE id=?`, id).
		Scan(&a.ID, &parent, &a.Kind, &a.Name, &a.Auto, &a.Locked, &a.DeletedAt, &a.SourceFile, &a.SHA256, &a.Sheet, &a.LayoutVersion, &a.PeriodStart, &a.PeriodEnd, &a.RowCount, &a.Note, &a.CellSelection, &a.ParamProfileID, &a.ProfileName, &a.CreatedAt, &a.UpdatedAt)
	if parent.Valid {
		v := parent.Int64
		a.ParentID = &v
	}
	return a, err
}

func (s *Store) SetLocked(id int64, locked bool, actor string) error {
	l := 0
	if locked {
		l = 1
	}
	_, err := s.db.Exec(`UPDATE archives SET locked=?, locked_at=?, locked_by=?, updated_at=? WHERE id=?`, l, now(), actor, now(), id)
	return err
}

func (s *Store) SetDeleted(id int64, deleted bool) error {
	if deleted {
		_, err := s.db.Exec(`UPDATE archives SET deleted_at=?, updated_at=? WHERE id=?`, now(), now(), id)
		return err
	}
	_, err := s.db.Exec(`UPDATE archives SET deleted_at=NULL, updated_at=? WHERE id=?`, now(), id)
	return err
}

func (s *Store) SetCellSelection(id int64, cells []string) error {
	b, _ := json.Marshal(cells)
	_, err := s.db.Exec(`UPDATE archives SET cell_selection=?, updated_at=? WHERE id=?`, string(b), now(), id)
	return err
}

func (s *Store) Rename(id int64, name string) error {
	_, err := s.db.Exec(`UPDATE archives SET name=?, updated_at=? WHERE id=?`, name, now(), id)
	return err
}

func (s *Store) Duplicate(id int64) (int64, error) {
	a, err := s.Archive(id)
	if err != nil {
		return 0, err
	}
	var snap string
	_ = s.db.QueryRow(`SELECT COALESCE(params_snapshot,'') FROM archives WHERE id=?`, id).Scan(&snap)
	res, err := s.db.Exec(`INSERT INTO archives(parent_id,kind,name,auto,source_file,sha256,sheet,layout_version,period_start,period_end,row_count,note,params_snapshot,cell_selection,param_profile_id,param_profile_name,created_at,updated_at)
	  VALUES(?,?,?,0,?,?,?,?,?,?,?,?,?,?,?,?,?,?)`,
		a.ParentID, "archive", a.Name+" (copy)", a.SourceFile, a.SHA256, a.Sheet, a.LayoutVersion, a.PeriodStart, a.PeriodEnd, a.RowCount, a.Note, snap, a.CellSelection, a.ParamProfileID, a.ProfileName, now(), now())
	if err != nil {
		return 0, err
	}
	newID, _ := res.LastInsertId()
	_, err = s.db.Exec(`INSERT INTO stock_rows(archive_id,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
	  saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
	  inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
	  saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch)
	  SELECT ?,source_row,cell,unit,item_code,item_name,brand,tile_type,size_raw,size_key,lot,
	  saldo_awal,receipt_hp,hasil_produksi,spb,tac_in,tac_out,adjustment,bpr,
	  inter_org_in,inter_org_out,issuing,koreksi_hp,pemakaian,koreksi_pemakaian,transfer_hp,bpb,ship_confirm,other,
	  saldo_akhir_file,saldo_akhir_calc,total_pallet,mismatch FROM stock_rows WHERE archive_id=?`, newID, id)
	if err != nil {
		return newID, err
	}
	_ = s.CopyFormulas(id, newID)
	return newID, nil
}

func (s *Store) Rows(archiveID int64) ([]Row, error) {
	q := `SELECT id,archive_id,source_row,COALESCE(cell,''),COALESCE(unit,''),COALESCE(item_code,''),COALESCE(item_name,''),COALESCE(brand,''),COALESCE(tile_type,''),COALESCE(size_raw,''),COALESCE(size_key,''),COALESCE(lot,''),
	 COALESCE(saldo_awal,0),COALESCE(receipt_hp,0),COALESCE(hasil_produksi,0),COALESCE(spb,0),COALESCE(tac_in,0),COALESCE(tac_out,0),COALESCE(adjustment,0),COALESCE(bpr,0),
	 COALESCE(inter_org_in,0),COALESCE(inter_org_out,0),COALESCE(issuing,0),COALESCE(koreksi_hp,0),COALESCE(pemakaian,0),COALESCE(koreksi_pemakaian,0),COALESCE(transfer_hp,0),COALESCE(bpb,0),COALESCE(ship_confirm,0),COALESCE(other,0),
	 COALESCE(saldo_akhir_file,0),COALESCE(saldo_akhir_calc,0),COALESCE(total_pallet,0),COALESCE(mismatch,0),
	 COALESCE(io_id,''),COALESCE(io_value,''),COALESCE(sub_io_id,''),COALESCE(at_id,''),COALESCE(tag_no,'') FROM stock_rows WHERE archive_id=? ORDER BY id`
	rows, err := s.db.Query(q, archiveID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []Row
	for rows.Next() {
		var r Row
		if err := rows.Scan(&r.ID, &r.ArchiveID, &r.SourceRow, &r.Cell, &r.Unit, &r.ItemCode, &r.ItemName, &r.Brand, &r.TileType, &r.SizeRaw, &r.SizeKey, &r.Lot,
			&r.SaldoAwal, &r.ReceiptHP, &r.HasilProd, &r.Spb, &r.TacIn, &r.TacOut, &r.Adjustment, &r.Bpr,
			&r.InterOrgIn, &r.InterOrgOut, &r.Issuing, &r.KoreksiHP, &r.Pemakaian, &r.KoreksiPemakaian, &r.TransferHP, &r.Bpb, &r.ShipConfirm, &r.Other,
			&r.SaldoAkhirFile, &r.SaldoCalc, &r.TotalP, &r.Mismatch,
			&r.IoID, &r.IoValue, &r.SubIoID, &r.AtID, &r.TagNo); err != nil {
			return nil, err
		}
		out = append(out, r)
	}
	return out, nil
}

func (s *Store) Cells(archiveID int64) ([]string, error) {
	rows, err := s.db.Query(`SELECT DISTINCT cell FROM stock_rows WHERE archive_id=? ORDER BY cell`, archiveID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []string
	for rows.Next() {
		var c string
		if err := rows.Scan(&c); err != nil {
			return nil, err
		}
		out = append(out, c)
	}
	return out, nil
}

func (s *Store) Audit(entity, entityID, field, oldV, newV, actor string) error {
	_, err := s.db.Exec(`INSERT INTO audit_log(entity,entity_id,field,old_value,new_value,actor,created_at) VALUES(?,?,?,?,?,?,?)`,
		entity, entityID, field, oldV, newV, actor, now())
	return err
}

func (s *Store) AuditList(limit int) ([]map[string]string, error) {
	rows, err := s.db.Query(`SELECT entity,entity_id,field,old_value,new_value,actor,created_at FROM audit_log ORDER BY id DESC LIMIT ?`, limit)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []map[string]string
	for rows.Next() {
		var e, eid, f, o, n, a, c string
		if err := rows.Scan(&e, &eid, &f, &o, &n, &a, &c); err != nil {
			return nil, err
		}
		out = append(out, map[string]string{"entity": e, "entity_id": eid, "field": f, "old": o, "new": n, "actor": a, "at": c})
	}
	return out, nil
}

// BeforeRows mengembalikan baris mentah arsip dalam bentuk 32 kolom layout v1
// (dipakai export BEFORE).
func (s *Store) BeforeRows(archiveID int64) ([]exporter.BeforeRow, error) {
	rows, err := s.db.Query(`SELECT COALESCE(io_id,''),COALESCE(unit,''),COALESCE(cell,''),COALESCE(io_value,''),
		COALESCE(sub_io_id,''),COALESCE(at_id,''),COALESCE(item_code,''),COALESCE(item_name,''),COALESCE(tag_no,''),
		COALESCE(brand,''),COALESCE(tile_type,''),COALESCE(size_raw,''),COALESCE(lot,''),
		COALESCE(saldo_awal,0),COALESCE(receipt_hp,0),COALESCE(inter_org_in,0),COALESCE(inter_org_out,0),
		COALESCE(issuing,0),COALESCE(hasil_produksi,0),COALESCE(koreksi_hp,0),COALESCE(pemakaian,0),
		COALESCE(koreksi_pemakaian,0),COALESCE(transfer_hp,0),COALESCE(bpb,0),COALESCE(bpr,0),
		COALESCE(adjustment,0),COALESCE(spb,0),COALESCE(tac_in,0),COALESCE(tac_out,0),
		COALESCE(ship_confirm,0),COALESCE(other,0),COALESCE(saldo_akhir_file,0)
		FROM stock_rows WHERE archive_id=? ORDER BY id`, archiveID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []exporter.BeforeRow
	for rows.Next() {
		var r exporter.BeforeRow
		if err := rows.Scan(&r.IoID, &r.Unit, &r.Cell, &r.IoValue, &r.SubIoID, &r.AtID, &r.ItemCode, &r.ItemName, &r.TagNo,
			&r.Brand, &r.TileType, &r.SizeRaw, &r.Lot,
			&r.SaldoAwal, &r.ReceiptHP, &r.InterOrgIn, &r.InterOrgOut, &r.Issuing, &r.HasilProduksi,
			&r.KoreksiHP, &r.Pemakaian, &r.KoreksiPemakaian, &r.TransferHP, &r.Bpb, &r.Bpr, &r.Adjustment,
			&r.Spb, &r.TacIn, &r.TacOut, &r.ShipConfirm, &r.Other, &r.SaldoAkhir); err != nil {
			return nil, err
		}
		out = append(out, r)
	}
	return out, rows.Err()
}
