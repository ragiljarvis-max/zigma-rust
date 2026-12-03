package store

import (
	"database/sql"
	"encoding/json"
	"fmt"
	"time"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

// ── profil parameter ─────────────────────────────────────────────────────

type ParamProfile struct {
	ID        int64       `json:"id"`
	Name      string      `json:"name"`
	Params    calc.Params `json:"params"`
	IsDefault bool        `json:"is_default"`
	CreatedAt string      `json:"created_at"`
	UpdatedAt string      `json:"updated_at"`
}

func (s *Store) ListProfiles() ([]ParamProfile, error) {
	rows, err := s.db.Query(`SELECT id,name,params_json,is_default,COALESCE(created_at,''),COALESCE(updated_at,'') FROM param_profiles ORDER BY is_default DESC, name`)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	var out []ParamProfile
	for rows.Next() {
		var p ParamProfile
		var raw string
		var def int
		if err := rows.Scan(&p.ID, &p.Name, &raw, &def, &p.CreatedAt, &p.UpdatedAt); err != nil {
			return nil, err
		}
		p.IsDefault = def == 1
		if err := json.Unmarshal([]byte(raw), &p.Params); err != nil {
			p.Params = calc.EmptyParams()
		}
		out = append(out, p)
	}
	return out, nil
}

func (s *Store) Profile(id int64) (ParamProfile, error) {
	var p ParamProfile
	var raw string
	var def int
	err := s.db.QueryRow(`SELECT id,name,params_json,is_default,COALESCE(created_at,''),COALESCE(updated_at,'') FROM param_profiles WHERE id=?`, id).
		Scan(&p.ID, &p.Name, &raw, &def, &p.CreatedAt, &p.UpdatedAt)
	if err != nil {
		return p, err
	}
	p.IsDefault = def == 1
	if err := json.Unmarshal([]byte(raw), &p.Params); err != nil {
		return p, fmt.Errorf("params_json rusak: %w", err)
	}
	return p, nil
}

func (s *Store) CreateProfile(name string, p calc.Params, isDefault bool) (int64, error) {
	b, err := json.Marshal(p)
	if err != nil {
		return 0, err
	}
	def := 0
	if isDefault {
		def = 1
		if _, err := s.db.Exec(`UPDATE param_profiles SET is_default=0`); err != nil {
			return 0, err
		}
	}
	res, err := s.db.Exec(`INSERT INTO param_profiles(name,params_json,is_default,created_at,updated_at) VALUES(?,?,?,?,?)`,
		name, string(b), def, now(), now())
	if err != nil {
		return 0, err
	}
	return res.LastInsertId()
}

func (s *Store) StoredRNGCount() (int, error) {
	profiles, err := s.ListProfiles()
	if err != nil {
		return 0, err
	}
	count := 0
	for _, profile := range profiles {
		count += calc.RNGCount(profile.Params)
	}
	archives, err := s.ListArchives(false)
	if err != nil {
		return 0, err
	}
	trash, err := s.ListArchives(true)
	if err != nil {
		return 0, err
	}
	archives = append(archives, trash...)
	seen := map[int64]bool{}
	for _, a := range archives {
		if seen[a.ID] {
			continue
		}
		seen[a.ID] = true
		p, err := s.ParamsFor(a.ID)
		if err != nil {
			continue
		}
		count += calc.RNGCount(p)
	}
	return count, nil
}

func (s *Store) UpdateProfile(id int64, name string, p calc.Params) error {
	b, err := json.Marshal(p)
	if err != nil {
		return err
	}
	_, err = s.db.Exec(`UPDATE param_profiles SET name=?,params_json=?,updated_at=? WHERE id=?`, name, string(b), now(), id)
	return err
}

func (s *Store) RenameProfile(id int64, name string) error {
	_, err := s.db.Exec(`UPDATE param_profiles SET name=?,updated_at=? WHERE id=?`, name, now(), id)
	return err
}

func (s *Store) CloneProfile(id int64, name string) (int64, error) {
	p, err := s.Profile(id)
	if err != nil {
		return 0, err
	}
	return s.CreateProfile(name, p.Params, false)
}

func (s *Store) DeleteProfile(id int64) error {
	_, err := s.db.Exec(`DELETE FROM param_profiles WHERE id=?`, id)
	return err
}

// ── parameter per arsip ──────────────────────────────────────────────────

// ParamsFor mengembalikan parameter efektif arsip: snapshot arsip apa adanya.
// Tanpa snapshot dikembalikan Params kosong (nilai 0) — tidak menulis default
// ke snapshot (baca-tanpa-tulis) dan tidak mengarang ukuran.
func (s *Store) ParamsFor(archiveID int64) (calc.Params, error) {
	var raw sql.NullString
	err := s.db.QueryRow(`SELECT params_snapshot FROM archives WHERE id=?`, archiveID).Scan(&raw)
	if err != nil {
		if err == sql.ErrNoRows {
			return calc.Params{}, nil
		}
		return calc.Params{}, err
	}
	if raw.Valid && raw.String != "" {
		var p calc.Params
		if err := json.Unmarshal([]byte(raw.String), &p); err == nil {
			return p, nil
		}
	}
	return calc.Params{}, nil
}

// DefaultProfileParams: params dari profil default. Tanpa profil/rusak →
// EmptyParams (bukan hardcode). Profil default yang sengaja kosong dihormati.
func (s *Store) DefaultProfileParams() (calc.Params, error) {
	var raw string
	err := s.db.QueryRow(`SELECT params_json FROM param_profiles WHERE is_default=1 ORDER BY id LIMIT 1`).Scan(&raw)
	if err != nil {
		return calc.EmptyParams(), nil
	}
	var p calc.Params
	if err := json.Unmarshal([]byte(raw), &p); err != nil {
		return calc.EmptyParams(), nil
	}
	return p, nil
}

// SaveParamsFor menyimpan parameter arsip (snapshot) + provenance profil.
func (s *Store) SaveParamsFor(archiveID int64, p calc.Params, profileID int64, profileName, actor string) error {
	b, err := json.Marshal(p)
	if err != nil {
		return err
	}
	var pid any
	if profileID > 0 {
		pid = profileID
	}
	_, err = s.db.Exec(`UPDATE archives SET params_snapshot=?, param_profile_id=?, param_profile_name=?, updated_at=? WHERE id=?`,
		string(b), pid, profileName, now(), archiveID)
	if err != nil {
		return err
	}
	if actor != "" {
		_ = s.Audit("archive", fmt.Sprintf("%d", archiveID), "params", "", "update", actor)
	}
	return nil
}

// ArchiveProfileName: nama profil tercatat untuk arsip ("" bila tak ada).
func (s *Store) ArchiveProfileName(archiveID int64) string {
	var name sql.NullString
	if err := s.db.QueryRow(`SELECT param_profile_name FROM archives WHERE id=?`, archiveID).Scan(&name); err != nil {
		return ""
	}
	if !name.Valid {
		return ""
	}
	return name.String
}

func timeNow() string { return time.Now().UTC().Format(time.RFC3339) }

// ── preferensi UI per arsip (tersimpan di DB, bukan localStorage) ─────────

// ArchivePrefs mengembalikan seluruh preferensi UI arsip sebagai map key→string
// (nilai JSON-encoded).
func (s *Store) ArchivePrefs(archiveID int64) (map[string]string, error) {
	rows, err := s.db.Query(`SELECT key, COALESCE(value,'') FROM archive_prefs WHERE archive_id=?`, archiveID)
	if err != nil {
		return nil, err
	}
	defer rows.Close()
	out := map[string]string{}
	for rows.Next() {
		var k, v string
		if err := rows.Scan(&k, &v); err != nil {
			return nil, err
		}
		out[k] = v
	}
	return out, rows.Err()
}

// SaveArchivePrefs menimpa preferensi arsip dengan map key→string (nilai JSON).
func (s *Store) SaveArchivePrefs(archiveID int64, prefs map[string]string) error {
	tx, err := s.db.Begin()
	if err != nil {
		return err
	}
	defer tx.Rollback()
	if _, err := tx.Exec(`DELETE FROM archive_prefs WHERE archive_id=?`, archiveID); err != nil {
		return err
	}
	stmt, err := tx.Prepare(`INSERT INTO archive_prefs(archive_id,key,value,updated_at) VALUES(?,?,?,?)`)
	if err != nil {
		return err
	}
	defer stmt.Close()
	for k, v := range prefs {
		if _, err := stmt.Exec(archiveID, k, v, now()); err != nil {
			return err
		}
	}
	return tx.Commit()
}

// ProfileExistsByName: apakah profil dengan nama itu masih ada.
func (s *Store) ProfileExistsByName(name string) bool {
	if name == "" {
		return false
	}
	var n int
	_ = s.db.QueryRow(`SELECT COUNT(*) FROM param_profiles WHERE name=?`, name).Scan(&n)
	return n > 0
}
