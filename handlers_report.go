package main

// handlers_report.go — endpoint laporan mutasi stock: teks dot-matrix, xlsx (berhias
// & plain), pdf, daftar printer, print native, dan halaman uji cetak.

import (
	"encoding/json"
	"fmt"
	"net/http"
	"net/url"
	"strconv"
	"strings"
	"time"

	"github.com/ragiljarvis-max/zigma-go/calc"
	"github.com/ragiljarvis-max/zigma-go/exporter"
	"github.com/ragiljarvis-max/zigma-go/store"
)

// reportQuery: arsip + pilihan tampilan laporan.
type reportQuery struct {
	Archive  int64
	Cells    []string
	Paper    string
	CPI      int
	Lines    bool
	Start    string
	End      string
	PerSheet bool // sheet=cell → 1 cell = 1 sheet (xlsx)
}

// validCPI: pitch (char per inci) yang didukung; selain itu default 17.
func validCPI(cpi int) int {
	for _, c := range reportCPI {
		if c == cpi {
			return c
		}
	}
	return 17
}

// validPaper: kertas yang didukung; selain itu default Letter 8×11.
func validPaper(paper string) string {
	for _, p := range reportPapers {
		if p.id == paper {
			return p.id
		}
	}
	return reportPapers[0].id
}

func parseReportQuery(r *http.Request) reportQuery {
	q := r.URL.Query()
	id, _ := strconv.ParseInt(q.Get("archive"), 10, 64)
	return reportQuery{
		Archive: id, Cells: cellsFromQ(q), Paper: validPaper(strings.ToLower(q.Get("paper"))),
		CPI: validCPI(atoiDefault(q.Get("cpi"))), Lines: q.Get("lines") == "1",
		Start: q.Get("start"), End: q.Get("end"), PerSheet: q.Get("sheet") == "cell",
	}
}

func atoiDefault(s string) int {
	n, _ := strconv.Atoi(strings.TrimSpace(s))
	return n
}

// parsePDFOpts: opsi pratinjau/unduh PDF dari query string.
func parsePDFOpts(q url.Values) pdfOpts {
	margin, _ := strconv.ParseFloat(q.Get("margin"), 64)
	font, _ := strconv.ParseFloat(q.Get("font"), 64)
	orient := strings.ToLower(strings.TrimSpace(q.Get("orient")))
	if orient != "landscape" {
		orient = "portrait"
	}
	return pdfOpts{Paper: validPaper(strings.ToLower(q.Get("paper"))), Margin: margin, Font: font, Orient: orient}
}

// reportPeriod: periode dari query, fallback ke periode arsip.
func reportPeriod(rq reportQuery, ar store.Archive) (string, string) {
	start, end := rq.Start, rq.End
	if start == "" {
		start = ar.PeriodStart
	}
	if end == "" {
		end = ar.PeriodEnd
	}
	return start, end
}

// reportFileName: Mutasi_<cell terpilih>_<dd-mm-yy>[_plain].<ext>
func reportFileName(cells []string, ext string, plain bool) string {
	seg := "semua-cell"
	switch {
	case len(cells) == 1:
		seg = sanitize(cells[0])
	case len(cells) == 2, len(cells) == 3:
		parts := make([]string, len(cells))
		for i, c := range cells {
			parts[i] = sanitize(c)
		}
		seg = strings.Join(parts, "+")
	case len(cells) > 3:
		seg = strconv.Itoa(len(cells)) + "-cell"
	}
	name := "Mutasi_" + seg + "_" + time.Now().Format("02-01-06")
	if plain {
		name += "_plain"
	}
	return name + "." + ext
}

// setDownload: Content-Disposition; dl=1 → attachment, selain itu inline (pratinjau).
func setDownload(w http.ResponseWriter, name string, dl bool) {
	disp := "inline"
	if dl {
		disp = "attachment"
	}
	w.Header().Set("Content-Disposition",
		disp+"; filename=\""+name+"\"; filename*=UTF-8''"+url.PathEscape(name))
}

// reportData: hitung baris terfilter + blok per cell.
func (a *app) reportData(rq reportQuery) ([]calc.RowResult, calc.Params, []reportBlock, store.Archive, error) {
	var zero store.Archive
	if rq.Archive == 0 {
		return nil, calc.Params{}, nil, zero, fmt.Errorf("archive wajib")
	}
	computed, err := a.computedRowsSel(rq.Archive, true)
	if err != nil {
		return nil, calc.Params{}, nil, zero, err
	}
	if len(rq.Cells) > 0 {
		in := map[string]bool{}
		for _, c := range rq.Cells {
			in[c] = true
		}
		var kept []calc.RowResult
		for _, c := range computed {
			if in[c.Cell] {
				kept = append(kept, c)
			}
		}
		computed = kept
	}
	params, _ := a.st.ParamsFor(rq.Archive)
	ar, _ := a.st.Archive(rq.Archive)
	return computed, params, buildReportBlocks(computed, params), ar, nil
}

// reportBlocksToExport: blok internal → struct exporter.
func reportBlocksToExport(blocks []reportBlock) ([]exporter.ReportBlock, int) {
	total := 0
	dBlocks := make([]exporter.ReportBlock, 0, len(blocks))
	for _, b := range blocks {
		rows := make([]exporter.ReportRow, 0, len(b.Rows))
		for _, row := range b.Rows {
			rows = append(rows, exporter.ReportRow{
				Cell: row.Cell, ItemName: row.ItemName, Brand: row.BrandCode, Lot: row.Lot,
				SaldoAwal: row.SaldoAwal, HP: row.ReceiptHP, Spb: row.Spb,
				TacIn: row.TacIn, TacOut: row.TacOut, SaldoAkhir: row.SaldoCalc,
			})
			total++
		}
		kpis := make([]exporter.ReportKPI, 0, len(b.KPIs))
		for _, k := range b.KPIs {
			kpis = append(kpis, exporter.ReportKPI{Label: k.Label, Value: k.Value})
		}
		dBlocks = append(dBlocks, exporter.ReportBlock{Cell: b.Cell, Rows: rows, Sub: b.Sub, KPIs: kpis})
	}
	return dBlocks, total
}

func (a *app) reportText(w http.ResponseWriter, r *http.Request) {
	rq := parseReportQuery(r)
	_, _, blocks, ar, err := a.reportData(rq)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	start, end := reportPeriod(rq, ar)
	text := renderReport(ar.Name, reportTitlePeriod(start, end), blocks, pickLayout(rq.Paper, rq.CPI), rq.Lines)
	w.Header().Set("Content-Type", "text/plain; charset=utf-8")
	setDownload(w, reportFileName(rq.Cells, "txt", false), false)
	fmt.Fprint(w, text)
}

func (a *app) reportXLSX(w http.ResponseWriter, r *http.Request) {
	rq := parseReportQuery(r)
	_, _, blocks, ar, err := a.reportData(rq)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	dBlocks, total := reportBlocksToExport(blocks)
	start, end := reportPeriod(rq, ar)
	f, err := exporter.BuildReport(exporter.ReportData{
		Archive: ar.Name, Period: reportTitlePeriod(start, end), Version: AppVersion,
		Blocks: dBlocks, GrandRows: total, PerSheet: rq.PerSheet,
	})
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	defer f.Close()
	w.Header().Set("Content-Type", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
	setDownload(w, reportFileName(rq.Cells, "xlsx", false), true)
	_ = f.Write(w)
}

// reportPlainXLSX: sheet DATA — 13 kolom apa adanya (tanpa blok/KPI), siap difilter.
func (a *app) reportPlainXLSX(w http.ResponseWriter, r *http.Request) {
	rq := parseReportQuery(r)
	rows, _, _, ar, err := a.reportData(rq)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	prows := make([]exporter.PlainRow, 0, len(rows))
	for _, c := range rows {
		prows = append(prows, exporter.PlainRow{
			Src: c.SourceRow, Cell: c.Cell, ItemName: c.ItemName, Brand: c.BrandCode,
			Lot: c.Lot, Size: c.SizeKey, SaldoAwal: c.SaldoAwal, HP: c.ReceiptHP,
			Spb: c.Spb, TacIn: c.TacIn, TacOut: c.TacOut, SaldoAkhir: c.SaldoCalc, TotalP: c.TotalP,
		})
	}
	start, end := reportPeriod(rq, ar)
	f, err := exporter.BuildReportPlain(exporter.PlainData{
		Archive: ar.Name, Period: reportTitlePeriod(start, end), Version: AppVersion,
		Rows: prows, PerSheet: rq.PerSheet,
	})
	if err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]string{"error": err.Error()})
		return
	}
	defer f.Close()
	w.Header().Set("Content-Type", "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet")
	setDownload(w, reportFileName(rq.Cells, "xlsx", true), true)
	_ = f.Write(w)
}

// reportPDF: laporan teks → PDF (Courier) dengan opsi margin/font/orientasi.
func (a *app) reportPDF(w http.ResponseWriter, r *http.Request) {
	q := r.URL.Query()
	rq := parseReportQuery(r)
	o := parsePDFOpts(q)
	_, _, blocks, ar, err := a.reportData(rq)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	start, end := reportPeriod(rq, ar)
	layout := pickLayout(rq.Paper, rq.CPI)
	text := renderReport(ar.Name, reportTitlePeriod(start, end), blocks, layout, rq.Lines)
	plan := pdfPlanFor(o, layout.total)
	w.Header().Set("Content-Type", "application/pdf")
	setDownload(w, reportFileName(rq.Cells, "pdf", false), q.Get("dl") == "1")
	_ = buildPDFTo(w, text, plan)
}

func buildPDFTo(w http.ResponseWriter, text string, plan pdfPlan) error {
	_, err := w.Write(buildPDF(pdfPages(text, plan), plan))
	return err
}

func (a *app) printers(w http.ResponseWriter, r *http.Request) {
	list, err := listPrinters()
	if err != nil {
		writeJSON(w, http.StatusOK, map[string]any{"printers": []string{}, "error": err.Error()})
		return
	}
	if list == nil {
		list = []string{}
	}
	def := defaultPrinter()
	writeJSON(w, http.StatusOK, map[string]any{"printers": list, "default": def})
}

// reportTestText: halaman uji 2 baris sintetis — tak butuh arsip.
func (a *app) reportTestText(w http.ResponseWriter, r *http.Request) {
	rq := parseReportQuery(r)
	text := renderReport("HALAMAN UJI CETAK", "zigma-go v"+AppVersion, buildTestBlocks(),
		pickLayout(rq.Paper, rq.CPI), true)
	w.Header().Set("Content-Type", "text/plain; charset=utf-8")
	setDownload(w, "Uji_cetak_zigma.txt", false)
	fmt.Fprint(w, text)
}

// reportTestPrint: kirim halaman uji ke printer; tanpa printer → 409.
func (a *app) reportTestPrint(w http.ResponseWriter, r *http.Request) {
	var body struct {
		Paper   string `json:"paper"`
		CPI     int    `json:"cpi"`
		Lines   bool   `json:"lines"`
		Printer string `json:"printer"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	printer := strings.TrimSpace(body.Printer)
	if printer == "" {
		printer = defaultPrinter()
	}
	if printer == "" {
		writeJSON(w, http.StatusConflict, map[string]any{
			"error": "printer tidak ditemukan — pakai Export .xlsx", "printers": []string{},
		})
		return
	}
	layout := pickLayout(validPaper(strings.ToLower(strings.TrimSpace(body.Paper))), validCPI(body.CPI))
	text := renderReport("HALAMAN UJI CETAK", "zigma-go v"+AppVersion, buildTestBlocks(), layout, body.Lines)
	if err := rawPrint(printer, escp2Condensed(text), validPaper(strings.ToLower(strings.TrimSpace(body.Paper)))); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]any{
			"error": "gagal cetak ke " + printer + ": " + err.Error(),
		})
		return
	}
	_ = a.st.Audit("report", "0", "test-print", printer, "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "printer": printer})
}

func (a *app) reportPrint(w http.ResponseWriter, r *http.Request) {
	var body struct {
		Archive int64    `json:"archive"`
		Cells   []string `json:"cells"`
		Paper   string   `json:"paper"`
		CPI     int      `json:"cpi"`
		Lines   bool     `json:"lines"`
		Start   string   `json:"start"`
		End     string   `json:"end"`
		Printer string   `json:"printer"`
	}
	if err := json.NewDecoder(r.Body).Decode(&body); err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": "JSON tidak valid"})
		return
	}
	rq := reportQuery{
		Archive: body.Archive, Cells: body.Cells,
		Paper: validPaper(strings.ToLower(strings.TrimSpace(body.Paper))),
		CPI:   validCPI(body.CPI), Lines: body.Lines, Start: body.Start, End: body.End,
	}
	_, _, blocks, ar, err := a.reportData(rq)
	if err != nil {
		writeJSON(w, http.StatusBadRequest, map[string]string{"error": err.Error()})
		return
	}
	printer := strings.TrimSpace(body.Printer)
	if printer == "" {
		printer = defaultPrinter()
	}
	if printer == "" {
		writeJSON(w, http.StatusConflict, map[string]any{
			"error": "printer tidak ditemukan — pakai Export .xlsx", "printers": []string{},
		})
		return
	}
	start, end := reportPeriod(rq, ar)
	text := renderReport(ar.Name, reportTitlePeriod(start, end), blocks, pickLayout(rq.Paper, rq.CPI), rq.Lines)
	if err := rawPrint(printer, escp2Condensed(text), rq.Paper); err != nil {
		writeJSON(w, http.StatusInternalServerError, map[string]any{
			"error": "gagal cetak ke " + printer + ": " + err.Error(),
		})
		return
	}
	_ = a.st.Audit("report", fmt.Sprintf("%d", rq.Archive), "print", printer, "", "operator")
	writeJSON(w, http.StatusOK, map[string]any{"success": true, "printer": printer})
}
