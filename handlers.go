package main

import (
	"archive/zip"
	"bytes"
	"crypto/sha256"
	"database/sql"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"io"
	"log"
	"net/http"
	"os"
	"path/filepath"
	"sort"
	"strconv"
	"strings"
	"time"

	"github.com/ragiljarvis-max/zigma-go/calc"
	"github.com/ragiljarvis-max/zigma-go/exporter"
	"github.com/ragiljarvis-max/zigma-go/importer"
	"github.com/ragiljarvis-max/zigma-go/store"
	"github.com/xuri/excelize/v2"
)

type app struct {
	st    *store.Store
	token string
	port  int
}

func (a *app) register(mux *http.ServeMux) {
	mux.HandleFunc("GET /api/v1/archives", a.listArchives)
	mux.HandleFunc("POST /api/v1/import", a.importFile)
	mux.HandleFunc("POST /api/v1/inspect", a.inspectFile)
	mux.HandleFunc("GET /api/v1/archives/{id}", a.getArchive)
	mux.HandleFunc("GET /api/v1/archives/{id}/rows", a.rows)
	mux.HandleFunc("GET /api/v1/archives/{id}/before", a.beforeRows)
	mux.HandleFunc("GET /api/v1/archives/{id}/summary", a.summary)
	mux.HandleFunc("GET /api/v1/archives/{id}/cells", a.cells)
	mux.HandleFunc("PUT /api/v1/archives/{id}/cells", a.setCells)
	mux.HandleFunc("POST /api/v1/archives/{id}/lock", a.lock(true))
	mux.HandleFunc("POST /api/v1/archives/{id}/unlock", a.lock(false))
	mux.HandleFunc("POST /api/v1/archives/{id}/duplicate", a.duplicate)
	mux.HandleFunc("POST /api/v1/archives/{id}/restore", a.restore)
	mux.HandleFunc("POST /api/v1/archives/{id}/hard-delete", a.hardDelete)
	mux.HandleFunc("PATCH /api/v1/archives/{id}", a.patchArchive)
	mux.HandleFunc("GET /api/v1/archives/{id}/backup.zgb", a.downloadZGB)
	mux.HandleFunc("POST /api/v1/restore", a.restoreUpload)
	mux.HandleFunc("GET /api/v1/backups", a.listBackups)
	mux.HandleFunc("POST /api/v1/backups", a.createBackup)
	mux.HandleFunc("DELETE /api/v1/archives/{id}", a.softDelete)
	mux.HandleFunc("GET /api/v1/export.xlsx", a.exportXLSX)
	mux.HandleFunc("GET /api/v1/export.zip", a.exportFolderZip)
	mux.HandleFunc("GET /api/v1/export.csv", a.exportCSV)
	mux.HandleFunc("GET /api/v1/export.chart.xlsx", a.chartXLSX)
	mux.HandleFunc("GET /api/v1/explore/export.xlsx", a.exportXLSX)
	mux.HandleFunc("GET /api/v1/report.txt", a.reportText)
	mux.HandleFunc("GET /api/v1/report.xlsx", a.reportXLSX)
	mux.HandleFunc("GET /api/v1/report.plain.xlsx", a.reportPlainXLSX)
	mux.HandleFunc("GET /api/v1/report.pdf", a.reportPDF)
	mux.HandleFunc("GET /api/v1/report.test.txt", a.reportTestText)
	mux.HandleFunc("GET /api/v1/printers", a.printers)
	mux.HandleFunc("POST /api/v1/report/print", a.reportPrint)
	mux.HandleFunc("POST /api/v1/report/test-print", a.reportTestPrint)
	mux.HandleFunc("GET /api/v1/archives/{id}/params", a.getParams)
	mux.HandleFunc("PUT /api/v1/archives/{id}/params", a.putParams)
	mux.HandleFunc("GET /api/v1/archives/{id}/prefs", a.getPrefs)
	mux.HandleFunc("PUT /api/v1/archives/{id}/prefs", a.putPrefs)
	mux.HandleFunc("GET /api/v1/archives/{id}/formulas", a.formulas)
	mux.HandleFunc("GET /api/v1/param-profiles", a.listProfiles)
	mux.HandleFunc("POST /api/v1/param-profiles", a.createProfile)
	mux.HandleFunc("PATCH /api/v1/param-profiles/{id}", a.updateProfile)
	mux.HandleFunc("DELETE /api/v1/param-profiles/{id}", a.deleteProfile)
	mux.HandleFunc("POST /api/v1/param-profiles/{id}/clone", a.cloneProfile)
	mux.HandleFunc("POST /api/v1/rng/destroy-all", a.destroyAllRNG)
	mux.HandleFunc("GET /api/v1/about", a.about)
	mux.HandleFunc("GET /api/v1/layout", a.layout)
	mux.HandleFunc("GET /api/v1/audit", a.audit)
	mux.HandleFunc("GET /api/v1/series", a.series)
}

func (a *app) destroyAllRNG(w http.ResponseWriter, r *http.Request) {
	profiles, err := a.st.ListProfiles()
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	profileCount, archiveCount := 0, 0
	for _, profile := range profiles {
		if calc.RNGCount(profile.Params) == 0 {
			continue
		}
		p := calc.DestroyRNG(profile.Params)
		if err := a.st.UpdateProfile(profile.ID, profile.Name, p); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		profileCount += calc.RNGCount(profile.Params)
	}
	archives, err := a.st.ListArchives(true)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	active, err := a.st.ListArchives(false)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	archives = append(archives, active...)
	seen := map[int64]bool{}
	for _, archive := range archives {
		if seen[archive.ID] {
			continue
		}
		seen[archive.ID] = true
		p, err := a.st.ParamsFor(archive.ID)
		if err != nil {
			continue
		}
		count := calc.RNGCount(p)
		if count == 0 {
			continue
		}
		if err := a.st.SaveParamsFor(archive.ID, calc.DestroyRNG(p), 0, "", "rng-destroy-all"); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		archiveCount += count
	}
	writeJSON(w, http.StatusOK, map[string]int{"profiles": profileCount, "archives": archiveCount})
}

func (a *app) listArchives(w http.ResponseWriter, r *http.Request) {
	trash := r.URL.Query().Get("trash") == "1"
	list, err := a.st.ListArchives(trash)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"archives": list, "has_data": a.st.HasData()})
}

func (a *app) importFile(w http.ResponseWriter, r *http.Request) {
	if err := r.ParseMultipartForm(64 << 20); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "form tidak valid"})
		return
	}
	file, hdr, err := r.FormFile("file")
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "file belum dipilih"})
		return
	}
	defer file.Close()
	periodStart := strings.TrimSpace(r.FormValue("period_start"))
	periodEnd := strings.TrimSpace(r.FormValue("period_end"))
	if periodStart == "" || periodEnd == "" {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "PERIOD_REQUIRED: periode wajib diisi"})
		return
	}
	// Hari periode adalah turunan periode: server tidak mempercayai angka kiriman klien.
	days, err := calc.PeriodDays(periodStart, periodEnd)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "PERIOD_INVALID: " + err.Error()})
		return
	}
	tmp, err := os.CreateTemp("", "zigma-import-*"+filepath.Ext(hdr.Filename))
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	defer os.Remove(tmp.Name())
	if _, err := io.Copy(tmp, file); err != nil {
		tmp.Close()
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	tmp.Close()

	wb, err := importer.Import(tmp.Name())
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	params, profID, profName := a.importParams(r, wb)
	params.Days = days
	// total baris per cell diturunkan dari matriks ukuran bila operator
	// membiarkannya kosong — import tidak boleh gagal hanya karena itu.
	calc.NormalizeCellTotals(&params)
	if err := validateCellSizeRows(params); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	computed := calc.Compute(toInputs(wb.Rows), params)
	name := strings.TrimSpace(r.FormValue("name"))
	if name == "" {
		name = strings.TrimSuffix(filepath.Base(hdr.Filename), filepath.Ext(hdr.Filename))
	}
	id, err := a.st.CreateArchive(wb, name, periodStart, periodEnd, params, computed, "")
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	// snapshot parameter arsip baru (provenance profil)
	if err := a.st.SaveParamsFor(id, params, profID, profName, ""); err != nil {
		log.Printf("peringatan: simpan parameter arsip %d: %v", id, err)
	}
	// rumus (best effort) — kegagalan tidak menggagalkan import
	if cells, err := importer.ExtractFormulas(tmp.Name()); err == nil && len(cells) > 0 {
		if err := a.st.SaveFormulas(id, cells); err != nil {
			log.Printf("peringatan: simpan rumus arsip %d: %v", id, err)
		}
	}
	_ = a.st.Audit("archive", strconv.FormatInt(id, 10), "import", "", hdr.Filename, "operator")
	a.serveSummary(w, id, nil)
}

// inspectFile membaca file yang dipilih user TANPA menulis database, lalu
// mengembalikan daftar ukuran yang benar-benar ada di file itu (dihitung dari
// Item Name). Dipakai UI Import untuk mengisi tabel parameter sebelum import.
func (a *app) inspectFile(w http.ResponseWriter, r *http.Request) {
	if err := r.ParseMultipartForm(64 << 20); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "form tidak valid"})
		return
	}
	file, hdr, err := r.FormFile("file")
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "file belum dipilih"})
		return
	}
	defer file.Close()

	tmp, err := os.CreateTemp("", "zigma-inspect-*"+filepath.Ext(hdr.Filename))
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	defer os.Remove(tmp.Name())
	if _, err := io.Copy(tmp, file); err != nil {
		tmp.Close()
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	tmp.Close()

	wb, err := importer.Import(tmp.Name())
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}

	type sizeInfo struct {
		Size     string `json:"size"`
		Rows     int    `json:"rows"`
		Items    map[string]bool
		Standard bool `json:"standard"`
	}
	agg := map[string]*sizeInfo{}
	cells := map[string]bool{}
	var unknown []string
	for _, row := range wb.Rows {
		size := calc.SizeOf(row.ItemName, row.SizeRaw)
		s := agg[size]
		if s == nil {
			s = &sizeInfo{Size: size, Items: map[string]bool{}}
			s.Standard = calc.IsCanonicalSize(size)
			if !s.Standard {
				unknown = append(unknown, size)
			}
			agg[size] = s
		}
		s.Rows++
		s.Items[row.ItemName] = true
		if row.Cell != "" {
			cells[row.Cell] = true
		}
	}
	out := make([]map[string]any, 0, len(agg))
	for _, s := range agg {
		out = append(out, map[string]any{
			"size": s.Size, "rows": s.Rows, "items": len(s.Items), "standard": s.Standard,
		})
	}
	sort.Slice(out, func(i, j int) bool {
		return out[i]["size"].(string) < out[j]["size"].(string)
	})
	cellList := make([]string, 0, len(cells))
	for c := range cells {
		cellList = append(cellList, c)
	}
	sort.Strings(cellList)
	sort.Strings(unknown)

	writeJSON(w, http.StatusOK, map[string]any{
		"file": hdr.Filename, "format": wb.Format, "sheet": wb.Sheet, "layout": wb.Layout,
		"layout_ok": true, "columns": len(wb.Header), "row_count": len(wb.Rows),
		"cells": cellList, "sizes": out, "unknown_sizes": unknown,
		"delimiter": wb.Delimiter,
	})
}

// importParams menentukan parameter untuk arsip baru: field form (bila ada)
// → profil terpilih → fallback dari ukuran di file (tanpa konstanta hardcode).
func (a *app) importParams(r *http.Request, wb *importer.Workbook) (calc.Params, int64, string) {
	def, _ := a.st.DefaultProfileParams()
	id, name := int64(0), ""

	if raw := strings.TrimSpace(r.FormValue("params")); raw != "" {
		var p calc.Params
		// Parameter form dipakai bila ada isinya. Matriks baris per cell atau
		// override per cell saja sudah cukup — jangan jatuh ke fallback hanya
		// karena dus/pallet belum diisi, itu membuang total baris per cell.
		if err := json.Unmarshal([]byte(raw), &p); err == nil &&
			(len(p.DusPerPallet) > 0 || len(p.CellSizeRows) > 0 || len(p.CellProfiles) > 0) {
			if pid := strings.TrimSpace(r.FormValue("profile_id")); pid != "" {
				if n, e := strconv.ParseInt(pid, 10, 64); e == nil && n > 0 {
					id, name = n, ""
				}
			}
			return p, id, name
		}
	}
	if raw := strings.TrimSpace(r.FormValue("profile_id")); raw != "" {
		if pid, err := strconv.ParseInt(raw, 10, 64); err == nil && pid > 0 {
			if p, err := a.st.Profile(pid); err == nil {
				return p.Params, p.ID, p.Name
			}
		}
	}

	// Fallback: hanya ukuran yang benar-benar ada di file, nilai 0. Tidak
	// mengarang 5 ukuran dan tidak menempelkan konstanta dus/pallet/alokasi.
	p := calc.EmptyParams()
	p.Days = def.Days
	if wb != nil {
		seen := map[string]bool{}
		for _, row := range wb.Rows {
			sz := calc.SizeOf(row.ItemName, row.SizeRaw)
			if sz == "" || seen[sz] {
				continue
			}
			seen[sz] = true
			p.DusPerPallet[sz] = 0
			p.PalletsPerRow[sz] = 0
			p.RowAllocPct[sz] = 0
		}
	}
	return p, 0, ""
}

func (a *app) getArchive(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	ar, err := a.st.Archive(id)
	if err != nil {
		writeJSON(w, http.StatusNotFound, map[string]string{"error": "arsip tidak ditemukan"})
		return
	}
	writeJSON(w, http.StatusOK, ar)
}

func (a *app) rows(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	computed, err := a.computedRows(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	computed = filterRows(computed, r.URL.Query())
	rows := make([]map[string]any, 0, len(computed))
	for _, c := range computed {
		rows = append(rows, map[string]any{
			"cell": c.Cell, "item_name": c.ItemName, "brand": c.BrandCode, "lot": c.Lot,
			"size": c.SizeKey, "saldo_awal": c.SaldoAwal, "hasil_produksi": c.ReceiptHP,
			"spb": c.Spb, "tac_in": c.TacIn, "tac_out": c.TacOut,
			"saldo_akhir": c.SaldoCalc, "total_pallet": c.TotalP, "mismatch": c.Mismatch,
			"source_row": c.SourceRow,
		})
	}
	writeJSON(w, http.StatusOK, map[string]any{"total": len(rows), "rows": rows})
}

func (a *app) beforeRows(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	raw, err := a.st.Rows(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	limit := 400
	rows := make([]map[string]any, 0, limit)
	for i, r := range raw {
		if i >= limit {
			break
		}
		rows = append(rows, map[string]any{
			"source_row": r.SourceRow, "io_id": r.IoID, "unit": r.Unit, "cell": r.Cell,
			"io_value": r.IoValue, "sub_io_id": r.SubIoID, "at_id": r.AtID,
			"item_code": r.ItemCode, "item_name": r.ItemName, "tag_no": r.TagNo,
			"brand": r.Brand, "tile_type": r.TileType, "size": r.SizeRaw, "lot": r.Lot,
			"saldo_awal": r.SaldoAwal, "receipt": r.ReceiptHP, "hasil_produksi": r.HasilProd,
			"spb": r.Spb, "tac_in": r.TacIn, "tac_out": r.TacOut,
			"adjustment": r.Adjustment, "bpr": r.Bpr,
			"inter_org_in": r.InterOrgIn, "inter_org_out": r.InterOrgOut, "issuing": r.Issuing,
			"koreksi_hp": r.KoreksiHP, "pemakaian": r.Pemakaian, "koreksi_pemakaian": r.KoreksiPemakaian,
			"transfer_hp": r.TransferHP, "bpb": r.Bpb, "ship_confirm": r.ShipConfirm, "other": r.Other,
			"saldo_akhir_file": r.SaldoAkhirFile, "saldo_akhir_calc": r.SaldoCalc,
			"total_pallet": r.TotalP, "mismatch": r.Mismatch == 1,
		})
	}
	writeJSON(w, http.StatusOK, map[string]any{"total": len(raw), "shown": len(rows), "rows": rows, "columns": 32})
}

func (a *app) summary(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	a.serveSummary(w, id, r.URL.Query())
}

func (a *app) serveSummary(w http.ResponseWriter, id int64, q map[string][]string) {
	computed, err := a.computedRowsSel(id, scopeAll(q))
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	if q != nil {
		computed = filterRows(computed, q)
	}
	scopeCells, scoped := a.summaryScope(id, q)
	params, _ := a.st.ParamsFor(id)
	params = params.ScopeCells(scopeCells)
	s := calc.ComputeSummary(computed, params.FlattenCellProfiles())
	whatif := false
	if v := getQ(q, "avg_hp_mult"); v != "" {
		if m, err := strconv.ParseFloat(v, 64); err == nil && m > 0 {
			s.AvgHP *= m
			whatif = true
		}
	}
	if v := getQ(q, "pickup_mult"); v != "" {
		if m, err := strconv.ParseFloat(v, 64); err == nil && m >= 0 {
			s.AvgPickup *= m
			whatif = true
		}
	}
	if whatif {
		s.Net = s.AvgHP - s.AvgPickup
		if s.AvgHP > 0 {
			s.Days = s.Available / s.AvgHP
		} else {
			s.Days = 0
		}
	}
	ar, _ := a.st.Archive(id)

	// Daftar mismatch teratas (maks 8) untuk kartu kualitas data.
	type mmRow struct {
		SourceRow int    `json:"source_row"`
		Cell      string `json:"cell"`
		ItemName  string `json:"item_name"`
		Lot       string `json:"lot"`
		Size      string `json:"size"`
		SaldoFile int    `json:"saldo_file"`
		SaldoCalc int    `json:"saldo_calc"`
		Delta     int    `json:"delta"`
	}
	mismatches := make([]mmRow, 0, 8)
	for _, c := range computed {
		if !c.Mismatch {
			continue
		}
		mismatches = append(mismatches, mmRow{
			SourceRow: c.SourceRow, Cell: c.Cell, ItemName: c.ItemName, Lot: c.Lot,
			Size: c.SizeKey, SaldoFile: c.SaldoAkhir, SaldoCalc: c.SaldoCalc,
			Delta: c.SaldoCalc - c.SaldoAkhir,
		})
		if len(mismatches) >= 8 {
			break
		}
	}
	mismatchPct := 0.0
	if len(computed) > 0 {
		mismatchPct = float64(s.Mismatch) / float64(len(computed)) * 100
	}

	writeJSON(w, http.StatusOK, map[string]any{
		"archive": ar, "params": params, "summary": s, "row_count": len(computed), "whatif": whatif,
		"mismatches": mismatches, "mismatch_pct": mismatchPct,
		"capacity_scoped": scoped, "capacity_known": s.CapacityKnown,
	})
}

func (a *app) cells(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	cells, err := a.st.Cells(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	ar, _ := a.st.Archive(id)
	writeJSON(w, http.StatusOK, map[string]any{"cells": cells, "selection": selectionOf(ar)})
}

func (a *app) setCells(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	ar, err := a.st.Archive(id)
	if err != nil {
		writeJSON(w, http.StatusNotFound, map[string]string{"error": "arsip tidak ditemukan"})
		return
	}
	if ar.Locked == 1 {
		writeJSON(w, http.StatusForbidden, map[string]string{"error": "arsip terkunci — buka kunci dulu"})
		return
	}
	var body struct {
		Cells []string `json:"cells"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	if err := a.st.SetCellSelection(id, body.Cells); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "cell_selection", ar.CellSelection, mustJSON(body.Cells), "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "cells": body.Cells})
}

func (a *app) lock(locked bool) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
		if err := a.st.SetLocked(id, locked, "operator"); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
		_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "locked", "", fmt.Sprintf("%v", locked), "operator")
		writeJSON(w, http.StatusOK, map[string]any{"success": true, "locked": locked})
	}
}

func (a *app) duplicate(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	newID, err := a.st.Duplicate(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "duplicate", "", fmt.Sprintf("%d", newID), "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "id": newID})
}

func (a *app) restore(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if err := a.st.SetDeleted(id, false); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "restore", "", "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true})
}

func (a *app) softDelete(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	ar, err := a.st.Archive(id)
	if err != nil {
		writeJSON(w, http.StatusNotFound, map[string]string{"error": "arsip tidak ditemukan"})
		return
	}
	if ar.Locked == 1 {
		writeJSON(w, http.StatusForbidden, map[string]string{"error": "arsip terkunci — buka kunci dulu"})
		return
	}
	if err := a.st.SetDeleted(id, true); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "soft_delete", "", "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true})
}

func (a *app) exportXLSX(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.URL.Query().Get("archive"), 10, 64)
	computed, err := a.computedRows(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	computed = filterRows(computed, r.URL.Query())
	params, _ := a.st.ParamsFor(id)
	s := calc.ComputeSummary(computed, params.FlattenCellProfiles())
	ar, _ := a.st.Archive(id)
	beforeRows, _ := a.st.BeforeRows(id)

	rows := make([]exporter.Row, 0, len(computed))
	for _, c := range computed {
		rows = append(rows, exporter.Row{
			Cell: c.Cell, ItemName: c.ItemName, Brand: c.BrandCode, Lot: c.Lot, SizeKey: c.SizeKey,
			SaldoAwal: c.SaldoAwal, HasilProd: c.ReceiptHP, Spb: c.Spb, TacIn: c.TacIn, TacOut: c.TacOut,
			SaldoAkhir: c.SaldoCalc, TotalP: c.TotalP, Mismatch: c.Mismatch,
		})
	}
	f, err := exporter.Build(rows, params, s, exporter.Options{
		ArchiveName: ar.Name, Period: ar.PeriodStart + "_" + ar.PeriodEnd,
		Mode: r.URL.Query().Get("mode"), Version: AppVersion,
		Before: beforeRows,
	})
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	defer f.Close()
	name := fmt.Sprintf("BEFORE_AFTER_%s_%s.xlsx", sanitize(ar.Name), sanitize(ar.PeriodStart+"_"+ar.PeriodEnd))
	w.Header().Set("Content-Type", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
	w.Header().Set("Content-Disposition", "attachment; filename=\""+name+"\"")
	if err := f.Write(w); err != nil {
		return
	}
}

func (a *app) exportFolderZip(w http.ResponseWriter, r *http.Request) {
	folderID, _ := strconv.ParseInt(r.URL.Query().Get("folder"), 10, 64)
	if folderID == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "folder wajib"})
		return
	}
	all, err := a.st.ListArchives(false)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	children := map[int64][]store.Archive{}
	for _, ar := range all {
		if ar.ParentID != nil {
			children[*ar.ParentID] = append(children[*ar.ParentID], ar)
		}
	}
	var targets []store.Archive
	var walk func(id int64)
	walk = func(id int64) {
		for _, ch := range children[id] {
			if ch.Kind == "archive" {
				targets = append(targets, ch)
			} else {
				walk(ch.ID)
			}
		}
	}
	walk(folderID)
	if len(targets) == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "tidak ada arsip di folder itu"})
		return
	}
	w.Header().Set("Content-Type", "application/zip")
	w.Header().Set("Content-Disposition", "attachment; filename=\"AFTER_folder.zip\"")
	zw := zip.NewWriter(w)
	defer zw.Close()

	var manifest strings.Builder
	manifest.WriteString("AFTER export folder " + time.Now().UTC().Format(time.RFC3339) + "\n")
	for _, ar := range targets {
		computed, err := a.computedRows(ar.ID)
		if err != nil {
			continue
		}
		rows := make([]exporter.Row, 0, len(computed))
		for _, c := range computed {
			rows = append(rows, exporter.Row{
				Cell: c.Cell, ItemName: c.ItemName, Brand: c.BrandCode, Lot: c.Lot, SizeKey: c.SizeKey,
				SaldoAwal: c.SaldoAwal, HasilProd: c.ReceiptHP, Spb: c.Spb, TacIn: c.TacIn, TacOut: c.TacOut,
				SaldoAkhir: c.SaldoCalc, TotalP: c.TotalP, Mismatch: c.Mismatch,
			})
		}
		params, _ := a.st.ParamsFor(ar.ID)
		sm := calc.ComputeSummary(computed, params.FlattenCellProfiles())
		beforeRows, _ := a.st.BeforeRows(ar.ID)
		f, err := exporter.Build(rows, params, sm, exporter.Options{ArchiveName: ar.Name, Mode: "combined", Version: AppVersion, Before: beforeRows})
		if err != nil {
			continue
		}
		var buf bytes.Buffer
		if err := f.Write(&buf); err != nil {
			f.Close()
			continue
		}
		f.Close()
		name := fmt.Sprintf("AFTER_%s_%s.xlsx", sanitize(ar.Name), sanitize(ar.PeriodStart))
		entry, err := zw.Create(name)
		if err != nil {
			continue
		}
		_, _ = entry.Write(buf.Bytes())
		sum := sha256.Sum256(buf.Bytes())
		fmt.Fprintf(&manifest, "%s\t%s\t%s\tsha256=%s\n", ar.Name, ar.PeriodStart, ar.PeriodEnd, hex.EncodeToString(sum[:]))
	}
	me, _ := zw.Create("MANIFEST.txt")
	_, _ = me.Write([]byte(manifest.String()))
}

func (a *app) chartXLSX(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	id, _ := strconv.ParseInt(q.Get("archive"), 10, 64)
	if id == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "archive wajib"})
		return
	}
	group := q.Get("group")
	if group == "" {
		group = "cell"
	}
	metric := q.Get("metric")
	if metric == "" {
		metric = "pallet"
	}
	computed, err := a.computedRows(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	computed = filterRows(computed, q)

	f := excelize.NewFile()
	sheet := "GRAFIK"
	f.SetSheetName("Sheet1", sheet)
	title := fmt.Sprintf("ZIGMA · %s · %s", metric, group)
	f.SetCellValue(sheet, "A1", title)
	f.SetCellValue(sheet, "A2", "dibuat "+time.Now().UTC().Format(time.RFC3339))

	if by := q.Get("by"); by != "" {
		mat := map[string]map[string][3]int{}
		cellsSet := map[string]bool{}
		colsSet := map[string]bool{}
		for _, c := range computed {
			row := groupKey(c, group)
			col := groupKey(c, by)
			cellsSet[row] = true
			colsSet[col] = true
			if mat[row] == nil {
				mat[row] = map[string][3]int{}
			}
			v := mat[row][col]
			v[0] += c.TotalP
			v[1] += c.SaldoCalc
			v[2]++
			mat[row][col] = v
		}
		var labels, cols []string
		for k := range cellsSet {
			labels = append(labels, k)
		}
		for k := range colsSet {
			cols = append(cols, k)
		}
		sort.Strings(labels)
		sort.Strings(cols)
		f.SetCellValue(sheet, "A4", group+" / "+by)
		for j, col := range cols {
			cell, _ := excelize.CoordinatesToCellName(2+j, 4)
			f.SetCellValue(sheet, cell, col)
		}
		for i, row := range labels {
			rcell, _ := excelize.CoordinatesToCellName(1, 5+i)
			f.SetCellValue(sheet, rcell, row)
			for j, col := range cols {
				v := mat[row][col]
				cc, _ := excelize.CoordinatesToCellName(2+j, 5+i)
				f.SetCellValue(sheet, cc, metricValue(metric, v[0], v[1], v[2]))
			}
		}
	} else {
		order := []string{}
		pallet := map[string]int{}
		dus := map[string]int{}
		rowsN := map[string]int{}
		for _, c := range computed {
			k := groupKey(c, group)
			if _, seen := pallet[k]; !seen {
				order = append(order, k)
			}
			pallet[k] += c.TotalP
			dus[k] += c.SaldoCalc
			rowsN[k]++
		}
		sort.Strings(order)
		f.SetCellValue(sheet, "A4", group)
		f.SetCellValue(sheet, "B4", metric)
		for i, k := range order {
			rcell, _ := excelize.CoordinatesToCellName(1, 5+i)
			f.SetCellValue(sheet, rcell, k)
			cc, _ := excelize.CoordinatesToCellName(2, 5+i)
			f.SetCellValue(sheet, cc, metricValue(metric, pallet[k], dus[k], rowsN[k]))
		}
	}
	w.Header().Set("Content-Type", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
	w.Header().Set("Content-Disposition", `attachment; filename="zigma_chart.xlsx"`)
	_ = f.Write(w)
}

func (a *app) exportCSV(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.URL.Query().Get("archive"), 10, 64)
	computed, err := a.computedRows(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	computed = filterRows(computed, r.URL.Query())
	rows := make([]exporter.Row, 0, len(computed))
	for _, c := range computed {
		rows = append(rows, exporter.Row{
			Cell: c.Cell, ItemName: c.ItemName, Brand: c.BrandCode, Lot: c.Lot, SizeKey: c.SizeKey,
			SaldoAwal: c.SaldoAwal, HasilProd: c.ReceiptHP, Spb: c.Spb, TacIn: c.TacIn, TacOut: c.TacOut,
			SaldoAkhir: c.SaldoCalc, TotalP: c.TotalP, Mismatch: c.Mismatch,
		})
	}
	w.Header().Set("Content-Type", "text/csv; charset=utf-8")
	w.Header().Set("Content-Disposition", "attachment; filename=\"AFTER.csv\"")
	_, _ = w.Write([]byte(exporter.CSV(rows)))
}

func (a *app) getParams(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if id == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "archive wajib"})
		return
	}
	p, err := a.st.ParamsFor(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	name := a.st.ArchiveProfileName(id)
	cells, _ := a.st.Cells(id)
	sizes := []map[string]any{}
	if computed, err := a.computedRows(id); err == nil {
		seen := map[string]bool{}
		for _, c := range computed {
			if c.SizeKey != "" && !seen[c.SizeKey] {
				seen[c.SizeKey] = true
				sizes = append(sizes, map[string]any{"size": c.SizeKey, "standard": calc.IsCanonicalSize(c.SizeKey)})
			}
		}
		sort.Slice(sizes, func(i, j int) bool { return sizes[i]["size"].(string) < sizes[j]["size"].(string) })
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"params": p, "profile_name": name, "profile_missing": name != "" && !a.st.ProfileExistsByName(name),
		"sizes": sizes, "cells": cells,
	})
}

func (a *app) putParams(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if id == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "archive wajib"})
		return
	}
	var body struct {
		Params      calc.Params `json:"params"`
		ProfileID   int64       `json:"profile_id"`
		ProfileName string      `json:"profile_name"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	p := body.Params
	archive, err := a.st.Archive(id)
	if err != nil {
		writeJSON(w, http.StatusNotFound, map[string]string{"error": "arsip tidak ditemukan"})
		return
	}
	// Konsisten dengan handler lain (seleksi cell, delete): arsip terkunci
	// menolak perubahan datanya, termasuk snapshot parameter.
	if archive.Locked == 1 {
		writeJSON(w, http.StatusForbidden, map[string]string{"error": "arsip terkunci — buka kunci dulu"})
		return
	}
	// Hari periode turunan dari rentang arsip. Arsip lama tanpa periode tetap
	// menerima nilai kiriman (kompatibilitas data lama).
	if archive.PeriodStart != "" && archive.PeriodEnd != "" {
		days, err := calc.PeriodDays(archive.PeriodStart, archive.PeriodEnd)
		if err != nil {
			writeJSON(w, http.StatusConflict, map[string]string{"error": "periode arsip tidak valid: " + err.Error()})
			return
		}
		p.Days = days
	}
	calc.NormalizeCellTotals(&p)
	if err := validateCellSizeRows(p); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	if p.DusPerPallet == nil {
		p.DusPerPallet = map[string]int{}
	}
	if p.PalletsPerRow == nil {
		p.PalletsPerRow = map[string]int{}
	}
	if p.RowAllocPct == nil {
		p.RowAllocPct = map[string]float64{}
	}
	if err := a.st.SaveParamsFor(id, p, body.ProfileID, body.ProfileName, "operator"); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "params": p})
}

// ── profil parameter ──

func (a *app) getPrefs(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if id == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "archive wajib"})
		return
	}
	prefs, err := a.st.ArchivePrefs(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"prefs": prefs})
}

func (a *app) putPrefs(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if id == 0 {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "archive wajib"})
		return
	}
	var body struct {
		Prefs map[string]string `json:"prefs"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	if err := a.st.SaveArchivePrefs(id, body.Prefs); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "prefs": body.Prefs})
}

func (a *app) listProfiles(w http.ResponseWriter, r *http.Request) {
	list, err := a.st.ListProfiles()
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"profiles": list})
}

func (a *app) createProfile(w http.ResponseWriter, r *http.Request) {
	var body struct {
		Name      string      `json:"name"`
		Params    calc.Params `json:"params"`
		IsDefault bool        `json:"is_default"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	body.Name = strings.TrimSpace(body.Name)
	if body.Name == "" {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "nama profil wajib"})
		return
	}
	if body.Params.DusPerPallet == nil {
		body.Params.DusPerPallet = map[string]int{}
	}
	if body.Params.PalletsPerRow == nil {
		body.Params.PalletsPerRow = map[string]int{}
	}
	if body.Params.RowAllocPct == nil {
		body.Params.RowAllocPct = map[string]float64{}
	}
	id, err := a.st.CreateProfile(body.Name, body.Params, body.IsDefault)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"id": id})
}

func (a *app) updateProfile(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	var body struct {
		Name   string       `json:"name"`
		Params *calc.Params `json:"params"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	if body.Params != nil {
		p := *body.Params
		if p.DusPerPallet == nil {
			p.DusPerPallet = map[string]int{}
		}
		if p.PalletsPerRow == nil {
			p.PalletsPerRow = map[string]int{}
		}
		if p.RowAllocPct == nil {
			p.RowAllocPct = map[string]float64{}
		}
		name := strings.TrimSpace(body.Name)
		if name == "" {
			if cur, err := a.st.Profile(id); err == nil {
				name = cur.Name
			}
		}
		if err := a.st.UpdateProfile(id, name, p); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
	} else if name := strings.TrimSpace(body.Name); name != "" {
		if err := a.st.RenameProfile(id, name); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
	}
	writeJSON(w, http.StatusOK, map[string]any{"success": true})
}

func (a *app) deleteProfile(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if err := a.st.DeleteProfile(id); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"success": true})
}

func (a *app) cloneProfile(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	var body struct {
		Name string `json:"name"`
	}
	_ = json.NewDecoder(r.Body).Decode(&body)
	name := strings.TrimSpace(body.Name)
	if name == "" {
		name = "Salinan"
	}
	newID, err := a.st.CloneProfile(id, name)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"id": newID})
}

// ── rumus ──

func (a *app) formulas(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	sheet := strings.ToUpper(strings.TrimSpace(r.URL.Query().Get("sheet")))
	if sheet == "" {
		sheet = "AFTER"
	}
	rows, err := a.st.Formulas(id, sheet)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{
		"sheet": sheet, "total": a.st.FormulaCount(id), "rows": rows,
	})
}

// ── layout ──

func (a *app) layout(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{
		"version": importer.LayoutV1.Name,
		"columns": importer.LayoutV1.ColumnsCopy(),
		"count":   len(importer.LayoutV1.Columns),
		"sheet":   "BEFORE",
		"note":    "Urutan kolom harus sama; header tidak peka huruf besar/kecil. Sheet bernama BEFORE (Excel) atau file CSV dengan header ini.",
	})
}

// ── about ──

func (a *app) about(w http.ResponseWriter, r *http.Request) {
	writeJSON(w, http.StatusOK, map[string]any{
		"title": "Created by", "lines": AboutLines, "hash": AboutHash, "version": AppVersion,
	})
}

func (a *app) audit(w http.ResponseWriter, r *http.Request) {
	list, err := a.st.AuditList(200)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"audit": list})
}

func (a *app) computedRows(id int64) ([]calc.RowResult, error) {
	return a.computedRowsSel(id, false)
}

// computedRowsSel menghitung baris arsip. ignoreSelection=true melewati seleksi
// cell tersimpan (dipakai ?scope=all agar bisa melihat seluruh arsip).
// Arsip yang tidak ada (stale id dari klien) bukan error: hasilnya kosong.
func (a *app) computedRowsSel(id int64, ignoreSelection bool) ([]calc.RowResult, error) {
	ar, err := a.st.Archive(id)
	if err == sql.ErrNoRows {
		return nil, nil
	}
	if err != nil {
		return nil, err
	}
	raw, err := a.st.Rows(id)
	if err != nil {
		return nil, err
	}
	params, err := a.st.ParamsFor(id)
	if err != nil {
		return nil, err
	}
	var selected []string
	if !ignoreSelection {
		selected = selectionOf(ar)
	}
	included := func(cell string) bool {
		if len(selected) == 0 {
			return true
		}
		for _, s := range selected {
			if s == cell {
				return true
			}
		}
		return false
	}
	var inputs []calc.RowInput
	for _, r := range raw {
		if !included(r.Cell) {
			continue
		}
		inputs = append(inputs, calc.RowInput{
			SourceRow: r.SourceRow, Cell: r.Cell, ItemCode: r.ItemCode, ItemName: r.ItemName,
			Brand: r.Brand, SizeRaw: r.SizeRaw, Lot: r.Lot,
			IoID: r.IoID, IoValue: r.IoValue, SubIoID: r.SubIoID, AtID: r.AtID, TagNo: r.TagNo,
			SaldoAwal: r.SaldoAwal, ReceiptHP: r.ReceiptHP, HasilProd: r.HasilProd, Spb: r.Spb,
			TacIn: r.TacIn, TacOut: r.TacOut, Adjustment: r.Adjustment, Bpr: r.Bpr, SaldoAkhir: r.SaldoAkhirFile,
			InterOrgIn: r.InterOrgIn, InterOrgOut: r.InterOrgOut, Issuing: r.Issuing,
			KoreksiHP: r.KoreksiHP, Pemakaian: r.Pemakaian, KoreksiPemakaian: r.KoreksiPemakaian,
			TransferHP: r.TransferHP, Bpb: r.Bpb, ShipConfirm: r.ShipConfirm, Other: r.Other,
		})
	}
	return calc.Compute(inputs, params), nil
}

func toInputs(rows []importer.Row) []calc.RowInput {
	out := make([]calc.RowInput, 0, len(rows))
	for _, r := range rows {
		out = append(out, calc.RowInput{
			SourceRow: r.SourceRow, Cell: r.Cell, ItemCode: r.ItemCode, ItemName: r.ItemName,
			Brand: r.Brand, SizeRaw: r.SizeRaw, Lot: r.Lot,
			IoID: r.IoID, IoValue: r.IoValue, SubIoID: r.SubIoID, AtID: r.AtID, TagNo: r.TagNo,
			SaldoAwal: r.SaldoAwal, ReceiptHP: r.ReceiptHP, HasilProd: r.HasilProduksi, Spb: r.Spb,
			TacIn: r.TacIn, TacOut: r.TacOut, Adjustment: r.Adjustment, Bpr: r.Bpr, SaldoAkhir: r.SaldoAkhirFile,
			InterOrgIn: r.InterOrgIn, InterOrgOut: r.InterOrgOut, Issuing: r.Issuing,
			KoreksiHP: r.KoreksiHP, Pemakaian: r.Pemakaian, KoreksiPemakaian: r.KoreksiPemakaian,
			TransferHP: r.TransferHP, Bpb: r.Bpb, ShipConfirm: r.ShipConfirm, Other: r.Other,
		})
	}
	return out
}

func filterRows(rows []calc.RowResult, q map[string][]string) []calc.RowResult {
	get := func(k string) string {
		if v, ok := q[k]; ok && len(v) > 0 {
			return v[0]
		}
		return ""
	}
	search := strings.ToLower(get("q"))
	mismatch := get("mismatch")
	cells := cellsFromQ(q)
	rules := parseFilterRules(q["f"])
	if len(cells) == 0 && search == "" && mismatch == "" && len(rules) == 0 {
		return rows
	}
	wantMismatch := mismatch == "1" || strings.EqualFold(mismatch, "true")
	inCells := func(c string) bool {
		for _, x := range cells {
			if x == c {
				return true
			}
		}
		return false
	}
	var out []calc.RowResult
	for _, r := range rows {
		if len(cells) > 0 && !inCells(r.Cell) {
			continue
		}
		if search != "" && !matchWild(r, search) {
			continue
		}
		if wantMismatch && !r.Mismatch {
			continue
		}
		out = append(out, r)
	}
	if strings.EqualFold(get("logic"), "or") {
		return applyFiltersAny(out, rules)
	}
	return applyFilters(out, rules)
}

func matchWild(r calc.RowResult, q string) bool {
	hay := strings.ToLower(strings.Join([]string{r.Cell, r.ItemName, r.Lot, r.SizeKey, r.BrandCode}, " "))
	parts := strings.Split(q, "*")
	pos := 0
	for i, p := range parts {
		if p == "" {
			continue
		}
		idx := strings.Index(hay[pos:], p)
		if idx < 0 {
			return false
		}
		if i == 0 && !strings.HasPrefix(q, "*") && idx != 0 {
			return false
		}
		pos += idx + len(p)
	}
	if !strings.HasSuffix(q, "*") && len(parts) > 0 {
		last := parts[len(parts)-1]
		if last != "" && !strings.HasSuffix(hay, last) {
			return false
		}
	}
	return true
}

func selectionOf(ar store.Archive) []string {
	if ar.CellSelection == "" {
		return nil
	}
	var out []string
	if err := json.Unmarshal([]byte(ar.CellSelection), &out); err != nil {
		return nil
	}
	return out
}

func scopeAll(q map[string][]string) bool {
	return strings.EqualFold(getQ(q, "scope"), "all")
}

// cellsFromQ: dukung ?cell=a&cell=b atau ?cell=a,b.
func cellsFromQ(q map[string][]string) []string {
	var cells []string
	for _, raw := range q["cell"] {
		for _, c := range strings.Split(raw, ",") {
			if c = strings.TrimSpace(c); c != "" {
				cells = append(cells, c)
			}
		}
	}
	return cells
}

func getQ(q map[string][]string, k string) string {
	if q == nil {
		return ""
	}
	if v, ok := q[k]; ok && len(v) > 0 {
		return v[0]
	}
	return ""
}

func mustJSON(v any) string {
	b, _ := json.Marshal(v)
	return string(b)
}

// sanitize: aman untuk nama file — spasi → "_", separator path → "-",
// karakter terlarang Windows dibuang, dipotong 48 rune.
func sanitize(s string) string {
	repl := strings.NewReplacer(" ", "_", "/", "-", "\\", "-",
		":", "", "*", "", "?", "", "\"", "", "<", "", ">", "", "|", "")
	s = repl.Replace(strings.TrimSpace(s))
	if len([]rune(s)) > 48 {
		s = string([]rune(s)[:48])
	}
	return s
}

func (a *app) hardDelete(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	if err := a.st.HardDelete(id); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "hard_delete", "", "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true})
}

func (a *app) patchArchive(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	var body struct {
		Name     *string `json:"name"`
		ParentID *int64  `json:"parent_id"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	if body.Name != nil {
		if err := a.st.Rename(id, *body.Name); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
	}
	if body.ParentID != nil {
		if err := a.st.Move(id, body.ParentID); err != nil {
			writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
			return
		}
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "patch", "", "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true})
}

func (a *app) downloadZGB(w http.ResponseWriter, r *http.Request) {
	id, _ := strconv.ParseInt(r.PathValue("id"), 10, 64)
	data, err := a.st.ExportZGB(id)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	ar, _ := a.st.Archive(id)
	w.Header().Set("Content-Type", "application/zip")
	w.Header().Set("Content-Disposition", "attachment; filename=\""+sanitize(ar.Name)+".zgb\"")
	_, _ = w.Write(data)
}

func (a *app) restoreUpload(w http.ResponseWriter, r *http.Request) {
	if err := r.ParseMultipartForm(64 << 20); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "form tidak valid"})
		return
	}
	file, _, err := r.FormFile("file")
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "file belum dipilih"})
		return
	}
	defer file.Close()
	data, err := io.ReadAll(io.LimitReader(file, 256<<20))
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	id, err := a.st.RestoreZGB(data, nil)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("archive", fmt.Sprintf("%d", id), "restore_zgb", "", "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "id": id})
}

func (a *app) listBackups(w http.ResponseWriter, r *http.Request) {
	list, err := a.st.ListBackups(a.backupDir())
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	writeJSON(w, http.StatusOK, map[string]any{"backups": list})
}

func (a *app) createBackup(w http.ResponseWriter, r *http.Request) {
	path, err := a.st.BackupDB(a.backupDir())
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	_ = a.st.Audit("db", "global", "backup", "", filepath.Base(path), "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "file": filepath.Base(path)})
}

func (a *app) backupDir() string { return filepath.Join(dataDir, "backups") }

func (a *app) summaryFor(id int64, q map[string][]string) (calc.Summary, []calc.RowResult, error) {
	computed, err := a.computedRowsSel(id, scopeAll(q))
	if err != nil {
		return calc.Summary{}, nil, err
	}
	if q != nil {
		computed = filterRows(computed, q)
	}
	scopeCells, _ := a.summaryScope(id, q)
	params, err := a.st.ParamsFor(id)
	if err != nil {
		return calc.Summary{}, nil, err
	}
	s := calc.ComputeSummary(computed, params.ScopeCells(scopeCells).FlattenCellProfiles())
	whatif := false
	if v := getQ(q, "avg_hp_mult"); v != "" {
		if m, err := strconv.ParseFloat(v, 64); err == nil && m > 0 {
			s.AvgHP *= m
			whatif = true
		}
	}
	if v := getQ(q, "pickup_mult"); v != "" {
		if m, err := strconv.ParseFloat(v, 64); err == nil && m >= 0 {
			s.AvgPickup *= m
			whatif = true
		}
	}
	if whatif {
		s.Net = s.AvgHP - s.AvgPickup
		if s.AvgHP > 0 {
			s.Days = s.Available / s.AvgHP
		} else {
			s.Days = 0
		}
	}
	return s, computed, nil
}

// summaryScope menentukan cell yang dipakai untuk lingkup kapasitas. Urutan:
// ?cell=… → seleksi tersimpan arsip → semua cell arsip. Nilai kedua true bila
// kapasitas benar-benar dibatasi (bukan seluruh arsip).
func (a *app) summaryScope(id int64, q map[string][]string) ([]string, bool) {
	if cells := cellsFromQ(q); len(cells) > 0 {
		return cells, true
	}
	if !scopeAll(q) {
		if ar, err := a.st.Archive(id); err == nil {
			if sel := selectionOf(ar); len(sel) > 0 {
				return sel, true
			}
		}
	}
	cells, _ := a.st.Cells(id)
	return cells, false
}

func (a *app) series(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	group := q.Get("group")
	if group == "" {
		group = "cell"
	}
	metric := q.Get("metric")
	if metric == "" {
		metric = "pallet"
	}
	if q.Get("scope") == "trend" {
		a.seriesTrend(w, r, metric)
		return
	}
	id, _ := strconv.ParseInt(q.Get("archive"), 10, 64)
	computed, err := a.computedRowsSel(id, scopeAll(q))
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	computed = filterRows(computed, q)
	if by := q.Get("by"); by != "" {
		a.seriesMatrix(w, computed, group, by, metric)
		return
	}
	var order []string
	pallet := map[string]int{}
	dus := map[string]int{}
	rowsN := map[string]int{}
	for _, c := range computed {
		k := groupKey(c, group)
		if _, seen := pallet[k]; !seen {
			order = append(order, k)
		}
		pallet[k] += c.TotalP
		dus[k] += c.SaldoCalc
		rowsN[k]++
	}
	sort.Strings(order)
	labels := make([]string, 0, len(order))
	values := make([]float64, 0, len(order))
	for _, k := range order {
		labels = append(labels, k)
		values = append(values, metricValue(metric, pallet[k], dus[k], rowsN[k]))
	}
	writeJSON(w, http.StatusOK, map[string]any{"group": group, "metric": metric, "labels": labels, "values": values})
}

func groupKey(c calc.RowResult, group string) string {
	switch group {
	case "size":
		return c.SizeKey
	case "brand":
		if c.BrandCode == "" {
			return "(?)"
		}
		return c.BrandCode
	default:
		return c.Cell
	}
}

func metricValue(metric string, pallet, dus, rows int) float64 {
	switch metric {
	case "dus":
		return float64(dus)
	case "rows":
		return float64(rows)
	default:
		return float64(pallet)
	}
}

func (a *app) seriesMatrix(w http.ResponseWriter, computed []calc.RowResult, group, by, metric string) {
	mat := map[string]map[string][3]int{}
	cellsSet := map[string]bool{}
	colsSet := map[string]bool{}
	for _, c := range computed {
		row := groupKey(c, group)
		col := groupKey(c, by)
		cellsSet[row] = true
		colsSet[col] = true
		if mat[row] == nil {
			mat[row] = map[string][3]int{}
		}
		v := mat[row][col]
		v[0] += c.TotalP
		v[1] += c.SaldoCalc
		v[2]++
		mat[row][col] = v
	}
	labels := make([]string, 0, len(cellsSet))
	for k := range cellsSet {
		labels = append(labels, k)
	}
	sort.Strings(labels)
	cols := make([]string, 0, len(colsSet))
	for k := range colsSet {
		cols = append(cols, k)
	}
	sort.Strings(cols)
	type seriesOut struct {
		Label  string    `json:"label"`
		Values []float64 `json:"values"`
	}
	out := make([]seriesOut, 0, len(cols))
	for _, col := range cols {
		vals := make([]float64, len(labels))
		for i, row := range labels {
			v := mat[row][col]
			vals[i] = metricValue(metric, v[0], v[1], v[2])
		}
		out = append(out, seriesOut{Label: col, Values: vals})
	}
	writeJSON(w, http.StatusOK, map[string]any{"kind": "heatmap", "x": labels, "xlabel": group, "ylabel": by, "series": out, "metric": metric})
}

func (a *app) seriesTrend(w http.ResponseWriter, r *http.Request, metric string) {
	qv := r.URL.Query()
	cells := cellsFromQ(qv)
	cell := strings.Join(cells, ",")
	inCells := func(c string) bool {
		if len(cells) == 0 {
			return true
		}
		for _, x := range cells {
			if x == c {
				return true
			}
		}
		return false
	}
	all, err := a.st.ListArchives(false)
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	var ars []store.Archive
	for _, ar := range all {
		if ar.Kind == "archive" {
			ars = append(ars, ar)
		}
	}
	sort.Slice(ars, func(i, j int) bool { return ars[i].PeriodStart < ars[j].PeriodStart })
	labels := make([]string, 0, len(ars))
	values := make([]float64, 0, len(ars))
	for _, ar := range ars {
		computed, err := a.computedRows(ar.ID)
		if err != nil {
			continue
		}
		pallet, dus, rows := 0, 0, 0
		for _, c := range computed {
			if !inCells(c.Cell) {
				continue
			}
			pallet += c.TotalP
			dus += c.SaldoCalc
			rows++
		}
		labels = append(labels, ar.PeriodStart)
		values = append(values, metricValue(metric, pallet, dus, rows))
	}
	writeJSON(w, http.StatusOK, map[string]any{"kind": "trend", "group": "period", "metric": metric, "cell": cell, "labels": labels, "values": values})
}

func validateCellSizeRows(p calc.Params) error { return calc.ValidateCellSizeRows(p) }

func runImport(st *store.Store, path, ps, pe string) error {
	days, err := calc.PeriodDays(ps, pe)
	if err != nil {
		return fmt.Errorf("PERIOD_INVALID: %w", err)
	}
	wb, err := importer.Import(path)
	if err != nil {
		return err
	}
	params, err := st.DefaultProfileParams()
	if err != nil {
		return err
	}
	params.Days = days
	computed := calc.Compute(toInputs(wb.Rows), params)
	name := strings.TrimSuffix(filepath.Base(path), filepath.Ext(path))
	id, err := st.CreateArchive(wb, name, ps, pe, params, computed, "")
	if err != nil {
		return err
	}
	if cells, err := importer.ExtractFormulas(path); err == nil && len(cells) > 0 {
		if err := st.SaveFormulas(id, cells); err != nil {
			return fmt.Errorf("simpan rumus: %w", err)
		}
	}
	s := calc.ComputeSummary(computed, params.FlattenCellProfiles())
	fmt.Printf("import ok: id=%d baris=%d dus=%d pallet=%d total_baris_import=%d\n",
		id, s.Rows, s.DusTotal, s.Filled, len(wb.Rows))
	return nil
}
