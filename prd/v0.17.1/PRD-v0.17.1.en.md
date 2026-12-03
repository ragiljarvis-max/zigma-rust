# ZIGMA — Product Requirements Document v0.17.1 {#top}

> **ZIGMA** — **Z**one **I**nventory **G**udang (warehouse): **M**utation &
> **A**nalytics. Ceramic warehouse stock & mutation reporting app. Import the
> `BEFORE` sheet from the ERP export, produce `AFTER` + capacity summary. This
> document is the product source of truth for the rebuild from scratch; the old
> version is not used; v0.17.1 is the active reference.

---

## 1 Document Control {#s1}

> Summary: document identity, relationship to the app version, conventions, and
> binding change rules.

### 1.1 Status & version {#s1-1}

| Item | Value |
|---|---|
| Document | ZIGMA PRD |
| PRD version | `v0.17.1` |
| Date | 2026-11-20 |
| Status | Active |
| Related app version | `0.17.1` |
| Owner | Ragil Satrio |

### 1.2 PRD vs app version {#s1-2}

PRD and app versions are independent. The PRD version bumps whenever the document
changes; the app version bumps whenever the software changes. PRD may be `v0.1.1`
while the app is still `0.1.0`, and vice versa.

### 1.3 Document scope {#s1-3}

This document merges product requirements and technical specification into one
thick document (not a split PRD + SPEC): business rules, data model, API contract,
theme system, motion, security, build, and acceptance.

### 1.4 Writing conventions {#s1-4}

- Indonesian is the primary document language; technical terms may be English.
- The English version `PRD-v0.17.1.en.*` uses identical anchors.
- Decimal numbers use Indonesian format (comma), e.g. `4.341,08`.
- Heading anchors are explicit `{#sX-Y}` so they stay stable across languages.
- Requirements carry IDs `FR-...` and `NFR-...`.
- Golden numbers always reference `testdata/golden.json`.

### 1.5 Audience {#s1-5}

Developers (Go/SPA/HTML/CSS/JS), warehouse operators (acceptance testing), warehouse
admins, and decision makers who approve scope.

### 1.7 Implementation status {#s1-7}

Application `0.17.1`. Official status board: **Done** (shipped & tested) and **Todo**.

**Done — v0.11.0**

| # | Item | Evidence |
|---|---|---|
| R1 | **Multi-archive active set**: checkbox dropdown in topbar, synced across tabs | `router.js` `App.setActive`, `app.js` topbar |
| R2 | **Per-section archive picker** in the section header (from the active set) | `Z.sectionPicker`, `App.archiveFor` |
| R3 | **`POST /api/v1/inspect`** — sizes/cells detected from the picked file before import | `handlers.go` `inspectFile`, `views/import.js` |
| R4 | Import parameter table follows the file's sizes (`baru` badge for non-canonical) | `paintParamsFromFile` |
| R5 | **Per-size recap with 13 columns** and Σ table == totals (all sizes computed) | `calc/rekap.go`, `views/summary.js` |
| R6 | Size comes from **Item Name** (`30.00X30.00` → `30X30`), `Ukuran` only fallback | `calc.SizeOf` |
| R7 | **Archive parameters split from profiles** + 28/35 quick-fill for pallet/row | `views/params.js` `paintArsip` |
| R8 | **Total rows per cell**: cell dropdown + auto-elimination of used cells | `U.cellRowsEditor` `options` |
| R9 | **Data & Mutasi**: multi-cell dropdown = persistent selection + table filter | `views/data.js`, `PUT /cells` |
| R10 | **Workspace**: only `.tblwrap` scrolls horizontally (`table.dt.wide`) | `app.css`, `views/workspace.js` |
| R11 | **Section transition animation** (stagger `--tx-i`), honours `prefers-reduced-motion` | `Router.animate`, `@keyframes z-sec-in` |
| R12 | **Sidebar**: archive badge removed; collapse/expand animates `max-width`+`opacity` | `sidebar.js`, `--side-label-w` |
| R13 | **Windows native window** WebView2 + ZIGMA taskbar icon; translate disabled | `window_windows.go`, `appicon.go` |
| R14 | **Port stays fixed**: kills its own zombie, rebinds 3×; names the owner otherwise | `main.go` `bindAll` |
| D1 | Occupancy is dus-based (`DusTotal/CapacityDus` = `N159`), override removed | `calc/rekap.go`, `handlers.go` |
| D2 | `docs/rumus.md` §4.2 corrected: `M155 = L155*15`; `H155`/`H158` file bug documented | `docs/rumus.md` |

**Done — v0.12.0**

| # | Item | Evidence |
|---|---|---|
| D3 | **Formula feature removed**: hover/tooltip & location copy dropped from all three tables (Data & Mutasi, Workspace, Summary); cell click only highlights | `views/data.js`, `workspace.js`, `summary.js`, `ui.js` |
| D4 | **Archive params without hardcode**: table follows `res.sizes`, empty until archive/file picked, 1 size = 1 row; `ParamsFor` no longer writes defaults to snapshot; import uses file sizes only | `views/params.js`, `import.js`, `store/params.go`, `handlers.go` |
| D5 | **Default port 40111**; the port holder is **force killed** without a dialog (SIGTERM → 3 s → SIGKILL / `taskkill /T /F`, v0.14.1); system/session-0 processes are never killed | `main.go`, `proc_*.go`, `portowner_*.go` |
| D6 | **Workspace horizontal scroll** contained inside `.tblwrap` (`min-width:0`, `overflow:hidden`) — panel & page stay put | `web/css/app.css` |

**Done — v0.13.0**

| # | Item | Evidence |
|---|---|---|
| D7 | **Total rows per cell × size matrix** (`CellSizeRows`) — mixed sizes allowed, fillable at import & editable after import; Total Rows/allocation/capacity become derived | `calc/calc.go`, `calc/rekap.go`, `U.cellSizeRowsEditor` |
| D8 | **Explicit KPI units** — `(Pallet)`, `(Days)`, `(rows)`, `%`; unknown capacity shows `-` for Available/Occupancy/Days | `views/summary.js`, `app.css` |
| D9 | **Capacity hardcode removed** — default profile seed is empty, import without profile uses 0, inspect only flags canonical/non-canonical | `store/store.go`, `store/params.go`, `handlers.go` |
| D10 | **Exact cell scope** — capacity follows the selected cells' matrix, not global % | `handlers.go` `summaryScope`, `calc/calc.go` `ScopeCells` |

**Done — v0.14.0**

| # | Item | Evidence |
|---|---|---|
| D11 | **Stock Mutation Report per Cell** (`#/report`) — per-cell blocks: data rows → Sub Total → cell KPI block; Grand Total is row count only; column headers may wrap | `report.go` `renderReport`, `views/report.js` |
| D12 | **Native dot-matrix printing** — Windows winspool RAW (DEVMODE paper + portrait), Linux CUPS `lp -o media=`; no printer → point to Export .xlsx; portrait locked; form feed + column header repeated per page | `print_windows.go`, `print_unix.go`, `handlers_report.go` |
| D13 | **Paper × font presets** — Letter 8×11 / 8½×11 / A4 × 10/17/20 cpi (default 17); auto-fit `wide`(127)/`normal`(111)/`compact`(99)/`two-line`(70); table lines off by default + toggle | `report.go` `pickLayout` |
| D14 | **Data Explorer** (`#/explorer`) — collapsible Filter block, in-place `[Column][Mode][value][×]` rows, all rows AND, persisted per archive, `Reset all` via y/n modal, Export .xlsx of filtered result | `views/explorer.js`, `filters.go` |
| D15 | **KPI eye button** — one `👁 Show: n/total` button at the right of the Summary section; checkbox dropdown + All/Clear; KPI cards stay clean | `views/summary.js`, `ui.js` `U.checkDropdown` `btnText` |
| D16 | **Multi-column filtering in API** — repeated `?f=col|mode|value` (text & number modes, order-free tokens); used by table & export | `filters.go`, `handlers.go` `filterRows` |

**Done — v0.14.1**

| # | Item | Evidence |
|---|---|---|
| D17 | **9-column report** — the `Cell` column is dropped from data rows (only the `CELL: xxx` block title); `numw 8`, `mW 3`, `lotW 7`, `itemW = total − 66`; presets `wide` 127 (item 61), `normal` 111 (item 45), `compact` 99→96 (item 30), `elite` 90 (item 24), `two-line` 70 (line 1 item 59 + M 3 + Lot 6; line 2 = 6 numbers @10 = 65 right-aligned to column 70) | `report.go` `reportLayouts` |
| D18 | **Tight margins + cpi 12/13/15** — Letter 8×11 = 7.5", Letter 8½×11 = 8.0", A4 = 7.77"; cpi 10/12/13/15/17/20 (default 17); cpi hints in the UI (higher cpi = smaller/tighter type, more columns) | `report.go` `reportPapers`, `views/report.js` |
| D19 | **First-page column headers + aligned `Sub Total`** — `cur = title + hdr`; pages joined with `\f\n`; `subTotalLine` = `rowLine("Sub Total","","",sub)` | `report.go` `renderReport` |
| D20 | **Test print button** — `GET /api/v1/report.test.txt` + `POST /api/v1/report/test-print` (2 synthetic rows + Sub Total + KPI + Grand Total, no archive); no printer → 409 | `report.go` `buildTestBlocks`, `handlers_report.go` |
| D21 | **y/n print guard** — confirmation modal (printer, paper, cpi, table lines, cells) before `POST /report/print`; portrait locked only for RAW printing | `views/report.js` `print` |
| D22 | **Force kill the port** — `askKill` + `dialog_unix.go`/`dialog_windows.go` removed; `terminate()` directly; `isSystemProcess` moved to `proc_windows.go` (session 0/SYSTEM/PID ≤ 4) & `proc_unix.go` (PID ≤ 4); `-no-window` never hangs | `main.go` `bindAll`, `proc_*.go` |
| D23 | **Explorer unfiltered → Apply** — opens with an unfiltered table; `S.filters` (draft, persisted) vs `S.applied` (applied); Apply · Show all · Reset all (y/n) buttons; cell click → "Add as filter" popover (contains/eq/empty) then Apply | `views/explorer.js` |
| D24 | **Export .pdf** — minimal PDF writer with no dependency (Courier base-14), `fontSize = printable/(0.6×columns)`, margin 0.05–1.5", font 4–24 pt (0 = auto), portrait/landscape, page sizes 576×792/612×792/595.3×841.9 pt, page-number footer; preview modal + iframe `.pdf-prev` + Font/Margin/Orientation controls (250 ms debounce) + confirmed Download .pdf | `report_pdf.go`, `views/report.js` |
| D25 | **Two XLSX buttons** — `Export .xlsx` (dressed sheet `LAPORAN`) & `XLSX Plain` (sheet `DATA`, 13 columns, bold header + freeze + autofilter); endpoint `/api/v1/report.plain.xlsx` | `exporter/report.go` `BuildReportPlain` |
| D26 | **File name `Mutasi_<cells>_<dd-mm-yy>[_plain].<ext>`** — one helper for 4 endpoints; hardened `sanitize()` (strips `: * ? " < > |`, 48 char cap) + `filename*=` UTF-8; `dl=0` inline / `dl=1` attachment | `handlers_report.go` `reportFileName`, `setDownload` |

**Done — v0.14.2**

| # | Item | Evidence |
|---|---|---|
| D27 | **XLSX sheet option** — `Sheet` dropdown (pref `xlsx_sheet`) in front of both XLSX buttons: `All cells down` (one sheet) or `1 cell = 1 sheet`; `exporter.BuildReport`/`BuildReportPlain` gain a `PerSheet` flag; `sheetName()` sanitizes + caps at 31 + case-insensitive dedupe; per-cell `LAPORAN` appends a `TOTAL` sheet; 0 blocks/rows → single-sheet fallback | `exporter/report.go`, `handlers_report.go`, `views/report.js` |

**Done — v0.15.0**

| # | Item | Evidence |
|---|---|---|
| E1 | **Total rows per cell required** — `CellSizeRows` matrix per cell×size; the size sum may not exceed `CellTotalRows`; the server rejects an empty/0 total when size rows exist | `calc/rng.go` `ValidateCellSizeRows`, `handlers.go` |
| E2 | **RNG provenance** — RNG fields are tagged in `RNGFields`; the topbar button destroys every RNG value (`POST /rng/destroy-all`) + count badge | `calc/rng.go`, `app.js`, `handlers.go` |
| E3 | **Preset + step buttons** — quick dropdown for dus/pallet & pallet/row per field, `−`/`+` clamped ≥ 0, picking a preset only overwrites that field | `PRESETS`, `views/params.js`, `views/import.js` |
| E4 | **Per-cell profile** (`CellProfiles`) overrides the per-size value for that cell | `calc/rng.go` `ForCell` |
| E5 | **ESC/P2 condensed** for RAW printing (SI/DC2) — smaller printer font without touching text, XLSX, or PDF | `escp2.go` |
| E6 | **Period days derived** from the date range (inclusive), never typed | `U.periodDays`, `views/import.js` |

**Done — v0.16.0**

| # | Item | Evidence |
|---|---|---|
| E7 | **Full UI polish** — vertical rhythm, field labels, uniform button heights, softer table zebra, tighter KPI, `.preset-slot`, RNG badge | `web/css/app.css` |
| E8 | **Bounded animations** — honours `prefers-reduced-motion`, skipped when cards > 8, no forced reflow | `router.js` `Router.animate` |
| E9 | **Weak-device fallback** — `prefers-reduced-transparency` disables `backdrop-filter`; `scrollbar-gutter:stable` prevents jumps | `app.css` |

**Done — v0.16.1..v0.16.3**

| # | Item | Evidence |
|---|---|---|
| E10 | **Topbar `is not defined`** fixed; period days shown next to the end date | `app.js`, `views/import.js` |
| E11 | **Row RNG fills the cell total**; per-cell RNG available in the import form | `views/import.js`, `U.cellSizeRowsEditor` |
| E12 | **Parameter Profile page no longer errors** — every optional element write is guarded (`if (el)`), `S.archiveSizes` is filled | `views/params.js` |
| E13 | **Total rows per cell derived from the size sum** on import + quick dropdown & per-cell profile | `calc/rng.go` `NormalizeCellTotals`, `views/import.js` |

**Done — v0.16.4**

| # | Item | Evidence |
|---|---|---|
| E14 | **"Archive parameters" snapshot removed** from the UI; previous values are passed through untouched | `views/params.js` |
| E15 | **Import split into three sections** (global values, cell×size total rows, per-cell parameters) + quick dropdown & `−`/`+` | `views/import.js` |
| E16 | **S.Akhir never clipped** — 2-character right margin; **Item Name wraps** onto continuation lines, numbers stay on the first line | `report.go` `reportRightMargin`, `rowLines` |

**Done — v0.16.5**

| # | Item | Evidence |
|---|---|---|
| E17 | **Data Explorer OR** — `Match` dropdown (any OR / all AND) + `Add contains` button; `?logic=or` handled by `applyFiltersAny` | `views/explorer.js`, `filters.go`, `handlers.go` |
| E18 | **Parameter Profile in two tabs** — *Template Parameter* (injected on import) & *Edit Parameter* (stored archive); the active tab is remembered per archive | `views/params.js` |
| E19 | **Global parameter values removed from the UI** — values come only from per-cell dus/pallet + pallet/row and the cell×size matrix | `views/params.js`, `views/import.js` |
| E20 | **Report uses the full paper width** — leftover `inch×cpi − total` is given to Item Name (20 cpi Letter 8×11: 59 → 82 chars); `lineW()`/`itemW()` follow the effective width | `report.go` `reportLayout.extra` |
| E21 | **cpi 18 & 24** in the font dropdown, `validCPI`, and the pitch note | `report.go`, `views/report.js` |
| E22 | **KPI eye button restored** — `wireHeaders()` now runs after `sectionPicker`, which clears `.right` | `views/summary.js` |
| E23 | **Archive label = date range** `period_start – period_end` in the topbar, section dropdown, and `Z.archiveSelect`; 400px dropdown | `app.js` |

**Done — v0.17.1**

| # | Item | Evidence |
|---|---|---|
| E27 | **Unified parameter editor — one section** on the Parameter (template) page, the Archive editor, and Import: one table per cell holding Total rows per size + dus/pallet + pallet/row (quick presets, `−`/`+` buttons, per-cell lock, rows+parameter RNG) | `ui.js` `U.cellParamsEditor` |
| E28 | **"Selected profile has no parameters" no longer blocks** — `paramsFromProfile()` reads `profile.CellProfiles[cell]` (the removed global values); a profile without values for that cell can still be filled in manually | `arsip-params.js`, `views/params.js`, `views/import.js` |
| E29 | **Import can save the parameters as a new profile** — the profile is created first (POST /param-profiles) and its id is sent as the import `profile_id` | `views/import.js` |
| E30 | **KPI button is an eye icon only** — no label/counter; details in the tooltip (`iconOnly`) | `views/summary.js`, `ui.js` |

**Done — v0.17.0**

| # | Item | Evidence |
|---|---|---|
| E24 | **Archive parameter editor on the Archives page** — a `Parameter` button per archive row opens `web/js/arsip-params.js`: cell × size total-rows matrix (per-row lock, RNG, delete), per-cell parameters (apply profile to one/all cells, RNG, remove override), source-profile provenance; saves via `PUT /archives/{id}/params`; fields are pre-filled from the archive snapshot | `views/archives.js`, `arsip-params.js` |
| E25 | **Parameter page is CRUD-only** — the "Edit Parameter" tab and all archive-editor code removed; prefs key `tab` no longer used; remaining: profile CRUD + template matrix + per-cell parameters (template) + 32-column structure | `views/params.js` |
| E26 | **Locked archive rejects PUT params** — `403 arsip terkunci — buka kunci dulu`, consistent with cell selection & delete; editor shows a 🔒 badge | `handlers.go`, `params_api_test.go` |

**Todo**

| # | Item | Note |
|---|---|---|
| T1 | Manual folder CRUD | `POST/PATCH /api/v1/archives` |
| T2 | Server-side paging/sort | `?page=&sort=&dir=` |
| T3 | PWA/Android | phase 2 |
| T4 | Build signing | minisign/SBOM |
| T5 | `/partials/*` → explicit 404 | legacy routes |
| T6 | Per-row date filter | waits for layout v2 |
| T7 | Exotic formula functions (DGET/array) | shown verbatim |
| T8 | exe icon via `.syso` resource (windres) | currently runtime `LoadImageW` |

### 1.6 Revision history & change rules {#s1-6}

Every change must update three things:

1. **PRD** — bump version (`prd/vX.Y.Z/`); old versions are never deleted.
2. **README** — when the change touches features, repo structure, build, or badges.
3. **CHANGELOG.md** — add an entry under `[Unreleased]`, move it on release.

Classification: bug/hotfix → patch; feature → minor; breaking behavior change →
minor + migration note. Each completed milestone → commit, push, and (on release)
tag + GitHub Release.

---

## 2 Product Summary {#s2}

> Summary: what ZIGMA does, the problem it removes, and its core value.

### 2.1 Name & acronym {#s2-1}

```
Z  Zone
I  Inventory
G  Gudang (warehouse)
M  Mutation
A  Analytics
```

The name comes from a ceramic motif inside the Excel file (`K ZIGMA CREAM`,
`K ZIGMA GREY`). Binary: `zigma-go`. Module: `github.com/ragiljarvis-max/zigma-go`.

### 2.2 Problem {#s2-2}

- Reports are built manually in Excel: 377 formulas, per-size hardcoded row ranges.
- Pasted constants (`54`, `41`, `164`, `31`) do not change when data changes.
- Dirty ERP data: the `Total` row is counted, some rows are inconsistent, duplicates.
- No audit: who changed a parameter, when, from which file.
- No fast way to filter one cell or assess warehouse occupancy.

### 2.3 Solution {#s2-3}

The operator imports a single ERP export file. The app reads the `BEFORE` sheet,
cleans the data, computes mutation and `Total P`, shows a capacity/occupancy
summary, then exports `AFTER` with live formulas.

### 2.4 Unique value {#s2-4}

- **Single source of numbers** for every calculation; no pasted constants.
- **Live-formula export** (not typed values) following `AFTER`.
- **Offline & portable** — one binary, no cloud, no CDN.
- **Built-in audit & data quality**: bad rows are flagged, not hidden.
- **14 full preset themes**, one source for app and PRD.

### 2.5 Tagline {#s2-5}

> Import `BEFORE`, get `AFTER`.

---

## 3 Background & Evidence {#s3}

> Summary: facts recomputed from the fixture; the basis for every rule.

### 3.1 Fixture & source {#s3-1}

| Item | Value |
|---|---|
| File | `excel/mutasi.xls` (never modify/rename) |
| Format | OLE2 / BIFF8 (old `.xls`), code page 1252 |
| Source sheet | `BEFORE` |
| Columns | 32 |
| Data rows | 1,643 (+ 1 `Total` row discarded) |
| Cells | 13 (FG21…FG37) |
| Unique items | 678 (317 motif variants) |
| Period | 1–17 October 2026 |

The app finds data via the **`BEFORE` sheet name**, not the file name. Format is
detected from magic bytes (`D0 CF 11 E0` = OLE2, `PK` = ZIP).

### 3.2 Workbook structure {#s3-2}

| Sheet | Role |
|---|---|
| `BEFORE` | Raw stock/mutation export for all cells — **input** |
| `PERHITUNGAN` | **Explanation** of column mapping + origin of the 8 KPIs + average block 161–168 (not a test target) |
| `AFTER` | **Mandatory output target** (A1:J160) — compared value-by-value |

Flow: `BEFORE` → map columns → compute `Total P` → summary → `AFTER`.
Importing `BEFORE` **must produce an identical `AFTER`**: 150 rows × 10 columns +
the 8-KPI block (rows 153–160). `PERHITUNGAN` is a human illustration, not the app
reference. The average block `161–168` exists only in `PERHITUNGAN`; the app
computes it to fill the `Rata-Rata HP`/`Rata-Rata Pengambilan` KPIs.

### 3.3 Key fixture numbers {#s3-3}

Whole file: Σ `Saldo Akhir` data = **2,159,240**; the `Total` row writes
2,159,154 (86 difference from one ERP-bug row). Cell `PKF-FG21`: 150 rows,
Σ `Saldo Akhir` **269,453** dus, Σ `Total P` **2,279** pallets. Full numbers in
`testdata/golden.json`.

### 3.4 Old Excel problems {#s3-4}

1. `IF(0,0,...)` — condition always false, a leftover switch.
2. `ABS(J163:J167)` — range, relying on implicit intersection.
3. `L167` uses the wrong divisor (`132` for 30X60, should be `96`).
4. Pasted constants `C155`, `C156`, `C160`, `F157` are not formulas.
5. Hardcoded row ranges per size → stale as soon as order changes.
6. `Total P` rounds per row → pallet sum slightly exceeds real capacity.

### 3.5 Lessons adopted {#s3-5}

- Group by **size value**, not row position.
- Compute every indicator from data + parameters; no pasted numbers.
- Flag rows whose balance identity fails; never stay silent.
- Export must contain formulas, not dead values.

---

## 4 Personas & Workflow {#s4}

> Summary: who uses it, for what, and the main/alternate flows.

### 4.1 Warehouse operator {#s4-1}

Imports daily/weekly files, checks the quality report, filters by cell/size, and
sends the `AFTER` result. Needs speed, clarity, few clicks.

### 4.2 Admin / supervisor {#s4-2}

Reads per-cell/size/brand recaps: occupancy, remaining capacity, time-to-full,
and pickup trends. Needs a printable/exportable summary.

### 4.3 Main flow {#s4-3}

1. Open the app → empty page offers an import dropzone.
2. Pick a file, enter the period (manual), confirm.
3. The app parses, validates, and shows a summary + quality warnings.
4. The operator filters by cell/size, inspects the detail drawer, adjusts parameters.
5. Export CSV/XLSX; the result follows the `AFTER` layout.

### 4.4 Re-import flow {#s4-4}

Importing a new file for the same period → offer **replace** (that period's data
is replaced) or **append** (new period). Import history is never deleted.

### 4.5 Correction & audit flow {#s4-5}

Every parameter change is recorded in `audit_log` (who/what/when/old/new).
Recalculation is automatic; summary and export always stay in sync.

---

## 5 Scope {#s5}

> Summary: what v1 does, what it does not, and why.

### 5.1 In scope v1 {#s5-1}

Windows portable + Linux static (glibc-free), offline, import `.xls`/`.xlsx`
(any file name), calculation, table + filters, summary, data quality, parameters,
formatted CSV/XLSX export, audit, autosave, **archive tree** (folders + archives,
lock/unlock, duplicate, soft delete), **`.zgb` backup/restore**, **multi-cell +
cell selection (compute & export)**, **ECharts charts (user-chosen)**, **BEFORE+AFTER
workspace (optional PERHITUNGAN)**, **stock mutation report per cell
(dot-matrix, native printing)**, **data explorer (multi-row filtering)**,
**KPI eye button**, 12 temas, motion system, PRD ID/EN + HTML.

### 5.2 Out of scope {#s5-2}

- Server/domain deployment, reverse proxy, TLS.
- Multi-user, login, roles, multi-tenant.
- ERP (Vue) integration — see Appendix F (informational).
- Native Android app (separate phase).
- Editing `BEFORE` data inside the app (read + parameters only).

### 5.3 Non-goals {#s5-3}

ZIGMA is not an ERP, not an Excel replacement for editing, not a real-time
collaboration tool, not cloud storage. It is one step: import → compute → export.

### 5.4 Platform {#s5-4}

| Platform | Artifact | Note |
|---|---|---|
| Linux amd64 | `zigma-go_V<v>_linux-amd64` | static, glibc-free, runs on Ubuntu 20.04 |
| Windows amd64 | `zigma-go_V<v>_portable.exe` | `-H=windowsgui`, no cmd window |

The desktop window uses Chrome/Edge `--app`; falls back to the default browser.

### 5.5 Phases / roadmap {#s5-5}

Phase 1 desktop (v1) → phase 2 Android (PWA/WebView/native) → phase 3 server & ERP
(only on an official request). Trend charts (`ECharts`) deferred to v1.1.

---

## 6 Functional Requirements {#s6}

> Summary: functional requirements with IDs, priority, acceptance.
> Priority: P0 required for v1, P1 after core, P2 backlog.

### 6.1 Import {#s6-1}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-101 | Manual import via UI/dropzone and `-import` flag | P0 | No automatic import at start |
| FR-102 | Support `.xls` OLE2/BIFF8 and `.xlsx` ZIP | P0 | Both formats give identical results |
| FR-103 | Detect format from magic bytes, not extension | P0 | Wrong extension still correct |
| FR-104 | Find data via the `BEFORE` sheet; if absent, scan all sheets | P0 | File & sheet names free |
| FR-105 | Discard `Total`/empty rows | P0 | 1,643 data rows from fixture |
| FR-106 | Period entered manually, saved as metadata | P0 | Shown in summary & export |
| FR-107 | File hash (SHA-256) + import time | P1 | Stored in `archives` |
| FR-108 | Replace/append mode for the same period | P1 | No duplicate data |
| FR-109 | Message when `BEFORE` is missing; list available sheets | P0 | Clear message |
| FR-110 | Report rows with column count ≠ 32 | P1 | Rows enter the quality report |
| FR-111 | Any file/folder name (random ERP download) | P0 | Import succeeds without inspecting the name |
| FR-112 | Structural detection: 32 columns + correct key column order | P0 | Correct layout accepted |
| FR-113 | Layout registry: `v1` = current 32 columns; `v2` later without core changes | P0 | `layout_version` stored |
| FR-114 | Reject unknown layout + show diff (missing/extra/order) and sheet list | P0 | Message guides the user |
| FR-115 | Manual column mapping (fallback) for deviating files | P2 | Can be mapped |
| FR-116 | **Parameter template** chosen in the import form; `CellSizeRows` + `CellTotalRows` + `CellProfiles` are filled from the template | P0 | Matrix filled without retyping |
| FR-117 | Import sections split into **Total rows per cell × size** and **Per-cell parameters** (no global value table) | P0 | Two separate sections |
| FR-118 | Every dus/pallet & pallet/row field has a preset dropdown + `−`/`+` buttons (clamped ≥ 0) | P1 | Fast entry, no typos |
| FR-119 | Period days derived from the date range (inclusive), read-only input | P0 | 17 days for 2026-10-12..2026-10-28 |

### 6.2 Calculation {#s6-2}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-201 | Full balance identity (all signed columns) | P0 | 1,642/1,643 match; row 71 flagged |
| FR-202 | `Total P = ceil(Saldo Akhir / pallet fill)` | P0 | Σ 2,279 pallets for FG21 |
| FR-203 | Size normalization (`30.00X30.00`→`30X30`) | P0 | 5 canonical sizes |
| FR-204 | Brand derivation from code/`M` column (`A`/`P`) | P1 | Per-brand recap |
| FR-205 | Also show balance/fill without rounding | P1 | Extra info in drawer |
| FR-206 | Averages per period and per day | P0 | Does not mimic the Excel ambiguity |
| FR-207 | Total P = 0 for balance ≤ 0 | P0 | No negative pallets |
| FR-208 | Flag unknown sizes, never silently yield 0 | P0 | Clear error |

### 6.3 Table & search {#s6-3}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-301 | Per-column filter (incl. `!=`, range) | P0 | Results & aggregates follow filter |
| FR-302 | Multi-column sort (Shift+click) | P1 | Order persists after reload |
| FR-303 | Omni wildcard `*` search (e.g. `*GREY*40.00X40*`) | P0 | Matches across columns |
| FR-304 | Paging/segmented so the DOM stays light at 1,643 rows | P0 | Stays responsive |
| FR-305 | Active filter chips, removable one by one | P1 | Clear state |
| FR-306 | Detail drawer + source row number | P0 | Audit back to the file |
| FR-307 | Copy cell/row as TSV | P1 | Clean paste into Excel |
| FR-308 | Table keyboard navigation | P1 | Arrow + Enter |
| FR-309 | Highlight search results | P2 | Mark in results |

### 6.4 Summary & KPI {#s6-4}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-401 | KPI: filled, capacity, available, time-to-full, occupancy | P0 | Matches golden numbers |
| FR-402 | Per-size recap (pallets, dus, share, row allocation) | P0 | Matches `golden.json` |
| FR-403 | Per-brand recap (A/P) | P1 | Separate table |
| FR-404 | KPIs follow the table filter | P0 | Consistent |
| FR-405 | Configurable occupancy threshold + warning strip | P2 | Color + text |
| FR-406 | What-if slider (avg HP / pickup) | P2 | Estimate updates live |
| FR-408 | One eye button `👁 Show: n/total` at the right of the Summary section; dropdown = checkbox per KPI + `All`/`Clear`; persisted per archive | P0 | KPI cards stay clean, no per-card eye |

### 6.5 Data quality {#s6-5}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-501 | List of balance-identity mismatches + difference | P0 | Row 71 appears |
| FR-502 | Detect `Item+Lot` duplicates (within & across cells) | P1 | Warning |
| FR-503 | Warn on negative computed balance | P1 | Flagged |
| FR-504 | Impact summary: "N rows differ, total difference X dus" | P0 | One sentence |
| FR-505 | Export quality report (CSV) | P1 | Attachable to reports |
| FR-506 | "Show only mismatches" button | P1 | Quick filter |

### 6.6 Parameters {#s6-6}

Parameters are **per cell** and **per archive**; no global value applies to every
cell any more. The effective value of a cell is `CellProfiles[cell]` (dus/pallet &
pallet/row per size); a cell with no entry yields capacity 0 until filled.
Parameters **stick to the archive**: once an archive is imported, its parameter
snapshot is stored and edited directly from the **Archives** page (the
**Parameter** button per row → the `arsip-params.js` module). The **Parameter**
page is template/profile CRUD only: create, load, update, clone, rename, delete.
The parameter editor is **unified in one section** (`U.cellParamsEditor`): one
table per cell holds Total rows per size + dus/pallet + pallet/row in one place;
applying a profile reads `CellProfiles[cell]` from the profile — a profile
without values for that cell does not block (fields stay empty to be filled).

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-601 | Per-archive parameter snapshot (`archives.params_snapshot`) | P0 | Two archives can differ |
| FR-602 | Edit archive parameters in the UI from the **Archives** page (a Parameter button per row, the `arsip-params.js` editor); audit records `archive:<id>` | P0 | Fields pre-filled from the archive snapshot |
| FR-603 | **Parameter profile (template)**: save, update, load, clone, rename, delete | P0 | All actions available |
| FR-604 | Profile timestamps (`created_at`, `updated_at`) shown | P1 | Visible in list |
| FR-605 | New archives use the selected template; cell×size matrix and per-cell parameters filled from it | P0 | Values applied on import |
| FR-606 | Deleted profile -> archive remains valid (snapshot) + **Profile Deleted** indicator | P0 | No archive error |
| FR-607 | Duplicate/restore/backup copy the parameter snapshot | P0 | Identical values |
| FR-608 | Division-by-zero, allocation sum, total-rows-per-cell, and negative-value validation | P0 | No crash, warning shown |
| FR-609 | **Parameter page is CRUD-only** — no archive-editor tab; the archive parameter editor lives on the Archives page (`ArsipParams.open`) | P0 | The "Edit Parameter" tab is gone |
| FR-615 | **Unified editor in one section** (`U.cellParamsEditor`): one table per cell = Total rows per size + dus/pallet + pallet/row; quick presets + `−`/`+` buttons; per-cell lock; rows+parameter RNG for one/all cells; used on Parameter (template), the Archive editor, and Import | P0 | No more two separate sections |
| FR-616 | **Applying a profile to a cell reads the profile's `CellProfiles[cell]`**; a profile without values for that cell is NOT rejected — fields stay empty to be filled; informational toast only | P0 | "Apply profile" always opens the cell |
| FR-617 | **Import: save the parameters as a new profile** — check + name → `POST /param-profiles` before the import, its id becomes the import `profile_id` (snapshot + provenance filled) | P1 | New profile appears in the profile list |
| FR-618 | **KPI button is an eye icon only** (no label/counter, tooltip allowed) | P1 | Summary header shows only the icon |
| FR-610 | **Global parameter values removed from the UI** — values come only from per-cell dus/pallet + pallet/row and the cell×size matrix | P0 | No global inputs |
| FR-611 | `CellProfiles[cell]` overrides per-size values for that cell; empty = cell not filled yet | P0 | `ForCell` used by calculations |
| FR-612 | Server validation: Σ size rows ≤ `CellTotalRows`, no negative values, cell name required | P0 | Save rejected with a message |
| FR-613 | RNG provenance: generated fields are tagged and can be destroyed in bulk from the topbar | P1 | RNG badge count accurate |
| FR-614 | **Locked archive rejects `PUT /archives/{id}/params`** with `403 arsip terkunci — buka kunci dulu`; the editor shows a 🔒 badge | P0 | Snapshot unchanged while locked |

### 6.7 Export {#s6-7}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-701 | CSV follows the `AFTER` layout | P0 | Correct header & column order |
| FR-702 | XLSX with live formulas (`ROUNDUP`, `SUMIF`, `AVERAGEIF`) | P0 | Formulas visible in Excel |
| FR-703 | `fullCalcOnLoad` + "formula"/"value" mode | P0 | Selectable |
| FR-704 | Metadata: cell, period, generated time, version | P1 | Top rows of `AFTER` |
| FR-705 | Re-read validation of the export before saving | P0 | Numbers match |
| FR-706 | Period-based file name `AFTER_FG21_2026-10-01_2026-10-17.xlsx` | P1 | Consistent pattern |
| FR-707 | Export all cells at once (zip) | P2 | Monthly archive |
| FR-708 | Print/PDF summary via `@media print` | P2 | Clean layout |
| FR-709 | Formatted XLSX: sheets `BEFORE`/`AFTER`/`PARAMETER`/`RINGKASAN`/`KUALITAS` | P0 | 5 sheets present |
| FR-711 | Export **must** include `BEFORE` (raw source data) | P0 | `BEFORE` sheet exists, 26 columns |
| FR-710 | Coloring: header, borders, banded rows, negative numbers red, mismatch highlighted | P0 | Mirrors `AFTER` look |
| FR-711 | Interactive: freeze panes, autofilter/table, data-validation dropdowns, conditional formatting, hyperlinks, formula-cell comments, sheet protection with parameter cells unlocked | P0 | Works in Excel/WPS |
| FR-712 | Defined names pointing at the `PARAMETER` block for `SUMIF`/`AVERAGEIF`/`ROUNDUP` | P0 | Live, in-sync formulas |
| FR-713 | Total row at the bottom + per-size recap on the `RINGKASAN` sheet | P1 | Numbers consistent |
| FR-714 | `per-cell sheet` export: one `AFTER_<CELL>` sheet per selected cell | P0 | Same numbers as `combined` |
| FR-715 | Folder export (zip): one XLSX per child archive + `MANIFEST.txt` (sha256) | P1 | Valid zip |

### 6.8 API {#s6-8}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-801 | Every UI action has a JSON endpoint `/api/v1/*` | P0 | UI can be split off |
| FR-802 | SPA consumes the `/api/v1` JSON endpoints | P0 | No per-event manual render |
| FR-803 | Versioned, consistent error codes | P0 | §11 |
| FR-804 | Empty auth slot (desktop = no-auth) | P1 | Pluggable middleware |

### 6.9 Port & lifecycle {#s6-9}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-901 | Default port `40111`, `-port` flag, must be 5 digits (10000–65535) | P0 | Illegal port rejected |
| FR-902 | Reuse a healthy ZIGMA instance (`/healthz` token match) | P0 | Second process opens the old window then exits |
| FR-903 | Kill stale ZIGMA process: PID + executable path + start time | P0 | Other processes never killed |
| FR-904 | When another process holds the port: name it (name+PID) then **force kill** — SIGTERM → wait 3 s → SIGKILL (Unix) / `taskkill /T /F` (Windows); **no dialog, no prompt**; system processes (PID ≤ 4, session 0 / SYSTEM / LocalService / NetworkService) are never killed; `-no-window` never hangs | P0 | The port never moves; system processes stay safe |
| FR-905 | `data/zigma.port` + `data/zigma.lock` (flock) | P1 | Reuse & audit |
| FR-906 | Default bind `127.0.0.1`; `-host` explicit | P0 | Never binds 0.0.0.0 without a flag |

### 6.10 Themes {#s6-10}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1001 | Picker with 14 presets + `System`, keyboard, `aria-pressed`, persist | P0 | Per §13 |
| FR-1002 | Deep link `?theme=<slug>` + anti-flash boot script | P0 | No flash |
| FR-1003 | Single `theme/` source for PRD and app | P0 | No manual duplication |
| FR-1004 | `Paper` forced on print, not in picker | P0 | Clean print |
| FR-1005 | Theme Gallery in the PRD (Appendix E) | P1 | 30 live cards |

### 6.11 Motion {#s6-11}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1101 | 12-animation catalog per §14 | P1 | Works & smooth |
| FR-1102 | KPI count-up (rAF), `id-ID` format | P2 | Final number still correct |
| FR-1103 | SPA view transition (view transition) preserves focus/scroll | P1 | Focus not lost |
| FR-1104 | View Transitions for theme/page, crossfade fallback | P2 | No jumps |

### 6.12 Local HTTP security {#s6-12}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1201 | Check `Host` header (anti DNS rebinding) | P0 | Foreign host rejected |
| FR-1202 | Session token for `POST/PUT/DELETE` | P0 | Mutation without token rejected |
| FR-1203 | Reject foreign `Origin` | P0 | 403 |
| FR-1204 | Request body size limit | P0 | 413 when exceeded |

### 6.13 Import limits {#s6-13}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1301 | File size limit (e.g. 64 MB) & row limit (e.g. 200,000) | P0 | Rejected with a message |
| FR-1302 | `.xlsx` zip-bomb protection (decompression ratio) | P0 | Rejected |
| FR-1303 | CSV injection sanitization (`=`, `+`, `-`, `@`) on export | P0 | `'` prefix |

### 6.14 Errors & messages {#s6-14}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1401 | Indonesian, names the file & next step | P0 | No raw messages |
| FR-1402 | Stable error codes for the API | P0 | §11.6 |
| FR-1403 | No internal paths leaked to the UI | P1 | Safe |

### 6.15 Autosave & audit {#s6-15}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1501 | Computed results + parameters persisted; reopen without re-import | P0 | Data shown |
| FR-1502 | Parameter edit audit log (who/what/when/old/new) | P1 | `audit_log` table |
| FR-1503 | DB backup before migration/large import | P1 | Backup file exists |

### 6.16 Archive tree {#s6-16}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1601 | Hybrid archive tree: automatic `YYYY/MM` groups + manual folders | P0 | Shown in the archive panel |
| FR-1602 | Two node kinds: `folder` (auto/manual) and `archive` | P0 | Clear structure |
| FR-1603 | Create, rename, move nodes (`parent_id`) | P0 | Changes persisted |
| FR-1604 | Lock archive/folder; folders inherit to children | P0 | Children locked too |
| FR-1605 | Unlock requires confirmation + audit entry | P0 | History exists |
| FR-1606 | Duplicate = deep copy of rows + parameter snapshot; result unlocked | P0 | Duplicate is independent |
| FR-1607 | Soft delete to Trash | P0 | Lands in Trash |
| FR-1608 | Restore from Trash; hard delete separate | P0 | Recoverable |
| FR-1609 | Locked cannot be changed/deleted/moved | P0 | Rejected with a message |
| FR-1610 | Cell stored as a field + filter, not a folder | P0 | No per-cell folders |
| FR-1611 | New archives auto-placed in the `YYYY/MM` group from the period | P0 | Automatic placement |
| FR-1612 | Archive search/filter (name, period, cell, hash) | P1 | Accurate results |
| FR-1613 | All archive operations recorded in `audit_log` | P1 | Full history |

### 6.17 Backup & restore {#s6-17}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1901 | Formatted `.xlsx` report export (per archive/folder) | P0 | Per §6.7 |
| FR-1902 | Archive/folder backup `.zgb` (zip: `archive.json` + `rows.csv` + sha256) | P0 | File created |
| FR-1903 | Full DB backup + manifest (schema version, time) | P0 | Stored in `backups/` |
| FR-1904 | Restore from `.zgb`; conflicts → rename/skip/overwrite | P0 | Choice honored |
| FR-1905 | Full DB restore requires restart + safety backup first | P0 | Safe |
| FR-1906 | Verify sha256 on restore; corrupt checksum rejected | P0 | Rejected |
| FR-1907 | Locked archives may be exported/backed up (read-only) | P0 | Succeeds |
| FR-1908 | Audit all backup/restore operations | P1 | History exists |

### 6.18 Multi-cell analytics {#s6-18}

Nama Cell (column `C` of `BEFORE`) is a first-class dimension. The fixture contains
only one cell (`PKF-FG21`); real imports carry many cells and must be filtered,
charted, and grouped.

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2001 | Multi-select cell filter (checkbox, search, select all/none/invert) | P0 | Table & aggregates follow |
| FR-2002 | Group-by `Cell | Size | Brand | Unit` with subtotals | P0 | Subtotals == Σ rows |
| FR-2003 | Collapsible group rows | P1 | Tidy at 13+ cells |
| FR-2004 | Per-cell recap (pallets, dus, rows, share) | P0 | Matches data |
| FR-2005 | Cell × size matrix (pallets/dus/share) | P0 | Totals consistent |
| FR-2006 | Cell list + row counts + "new cell" marker | P0 | New cells accepted |
| FR-2007 | Normalize `PKF-FG21` → unit `PKF`, cell `FG21` | P1 | Unit grouping correct |
| FR-2008 | `cells` master feeds the dropdown (not a rejecting whitelist) | P0 | Unknown cells still accepted |

### 6.19 Cell selection (compute & export) {#s6-19}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2010 | Cell selection persisted per archive (`cell_selection`) | P0 | Stored |
| FR-2011 | Default: when empty → **all cells** included | P0 | Correct default |
| FR-2012 | Skipped cells removed from KPI/recap/occupancy/estimate/export | P0 | Server recomputes |
| FR-2013 | Selection is separate from the view filter (two layers) | P0 | No interference |
| FR-2014 | Locked archive → selection frozen until unlock | P0 | Rejected while locked |
| FR-2015 | Selection changes recorded in audit | P1 | History exists |

### 6.20 Charts (Apache ECharts) {#s6-20}

All charts use **Apache ECharts** (vendored, lazy-load). A type switcher
(dropdown + static SVG thumbnails) offers **13 types**. Charts are reactive
(following filter + selection + what-if + theme) and export fully with data.

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2101 | 13 types: bar, grouped bar, stacked bar, line, area, stepped, scatter, pie/donut, radar, heatmap, treemap, funnel, gauge | P0 | Selectable |
| FR-2102 | Switcher dropdown + **static SVG thumbnails**; any type selectable | P0 | Switch < 300 ms |
| FR-2103 | Reactive: `setOption` diff + `universalTransition` | P0 | Syncs with table |
| FR-2104 | Type persisted **per archive** (`zigma-chart-type:<id>`) | P0 | Restored on reload |
| FR-2105 | Colors from theme tokens (12 presets) | P0 | Follows theme |
| FR-2106 | Legend, tooltip, labeled axes + units | P0 | Informative |
| FR-2107 | Fallback data table + `aria-label` + keyboard focus | P0 | A11y passes |
| FR-2108 | `ResizeObserver` + `dispose()` on teardown | P0 | No leak |
| FR-2109 | Cell × size heatmap (`group=cell&by=size`) | P0 | Correct |
| FR-2110 | Cross-period trend (`scope=trend`) | P0 | Needs ≥2 archives |
| FR-2111 | What-if avgHP/pickup slider | P1 | Data unchanged |
| FR-2112 | Export **PNG** | P0 | Valid file |
| FR-2113 | Export **PNG + data table + metadata** | P0 | Numbers correct |
| FR-2114 | Export **SVG** (SVG renderer) | P1 | Valid file |
| FR-2115 | Export **CSV** data | P0 | Numbers correct |
| FR-2116 | Export **XLSX** via Go endpoint `/api/v1/export.chart.xlsx` | P0 | Valid file |
| FR-2117 | `prefers-reduced-motion` → no animation | P0 | Instant |

### 6.21 Multi-view workspace {#s6-21}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2101 | Default mode **Sheet Tabs** | P0 | Opens directly in tabs |
| FR-2102 | Tab order `BEFORE` -> `PERHITUNGAN` -> `AFTER`; initial tab `BEFORE` | P0 | Correct order & default |
| FR-2103 | `PERHITUNGAN` always loaded (no toggle) | P0 | Tab always populated |
| FR-2104 | Other modes (snippet/focus/tiled) still available | P1 | Selectable |
| FR-2105 | Last mode & tab persisted | P1 | Survives reload |
| FR-2106 | Cell click only highlights selection (`cell-sel`) — **no** formula tooltip / location copy (removed v0.12) | P0 | Highlight appears, nothing copied |

### 6.22 KPI summary (`AFTER` block 153–160) {#s6-22}

Eight KPIs with the exact sheet labels. All **computed** from data + parameters (no
pasted constants). Cards show the rounded value like `AFTER`.

| ID | KPI | Prio | Acceptance |
|---|---|---|---|
| FR-407a | Total Capacity (Pallet) | P0 | 4,341.08 for FG21 |
| FR-407b | Filled (Pallet) | P0 | 2,279 for FG21 |
| FR-407c | Avg HP (Pallet) | P0 | 54.2589… (card 54) |
| FR-407d | Avg Pickup (P) | P0 | 41 |
| FR-407e | Available Capacity (P) | P0 | 2,062.08 |
| FR-407f | Days-to-full | P0 | 38.186666… |
| FR-407g | Net Inflow (P) | P0 | 13.2589… (card 13) |
| FR-407h | Total Rows | P0 | Parameter (164), adjustable |
| FR-407i | KPI per cell + aggregate; follows selection + filter | P0 | Consistent |

---

### 6.23 Sidebar navigation {#s6-23}

atlas-go-style collapsible sidebar with **1-level nested** sub-items.

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2301 | Collapse 236↔62px; collapsed = icons only, expanded = icon + label | P0 | `aria-expanded` |
| FR-2302 | Groups + items **collapsible**, persisted (`zigma-side-groups`, `zigma-side-expanded`) | P0 | Restored on reload |
| FR-2303 | **1-level nested sub-items** (Archives ▸ List/Trash; Charts ▸ All/Trend/Heatmap) | P0 | Expand/collapse |
| FR-2304 | Collapsed parent → sub-items shown as **flyout** (fixed) | P1 | Not clipped |
| FR-2305 | Floating tooltip (fixed) when collapsed/truncated | P0 | Appears correctly |
| FR-2306 | Active marker: accent bar + `aria-current="page"` | P0 | Accurate |
| FR-2307 | Count badges (Archives, Trash) | P1 | Correct |
| FR-2308 | Keyboard ↑/↓/Home/End/Enter/←→ | P1 | Full navigation |
| FR-2309 | Sidebar item search | P2 | Quick filter |
| FR-2310 | Pin favorites to top | P2 | Persisted |
| FR-2311 | Drag-resize width + persist | P2 | Saved |
| FR-2312 | **Mobile drawer** (≤825px): hamburger + overlay + focus trap + ESC | P0 | Works |

---

### 6.24 Cell formulas (extraction, no hover UI) {#s6-24}

| ID | Requirement | Prio | Acceptance |
|---|---|---|
| FR-2401 | Extract formulas from `.xls` (BIFF8) and `.xlsx` | P0 | 377/377 fixture cells read |
| FR-2402 | Formulas stored per archive (`row_formulas`) | P0 | Available after import |
| FR-2403 | Hover **row** shows up to 6 formulas + remainder — **removed v0.12** | – | No tooltip |
| FR-2404 | Hover **cell** shows that cell's formula — **removed v0.12** | – | No tooltip |
| FR-2405 | Unsupported cells marked honestly (never guessed) | P0 | "(unsupported)" text |
| FR-2406 | Accuracy verified against Excel cached values | P0 | Zero delta on fixture |
| FR-2407 | Extraction endpoint kept (`GET /archives/{id}/formulas`, debug/export) | P0 | Endpoint alive |

### 6.25 About & credit integrity {#s6-25}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2501 | **About** button at sidebar bottom | P0 | Visible, icon when collapsed |
| FR-2502 | Popup shows 2 lines: `Ragil - WHSP PK`, `Obi - WHFG PK` | P0 | Exact text |
| FR-2503 | Popup closes only via **Close** button | P0 | ESC/backdrop do not close |
| FR-2504 | Credits are integrity-protected: must not be removed/edited | P0 | Guard restores + toast |
| FR-2505 | Credit source lives on the server (`/api/v1/about`), not raw HTML | P0 | Text absent from index.html |

### 6.26 Database hub & multi-format import {#s6-26}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2601 | **Database** menu stands alone at the top of the sidebar | P0 | Appears before Utama group |
| FR-2602 | Database page provides Import & Export shortcuts | P0 | Both cards work |
| FR-2603 | Import accepts `.csv`, `.xls`, `.xlsx` with the 32-column structure | P0 | All three succeed |
| FR-2604 | CSV delimiter auto-detected and reported | P0 | `,` `;` tab detected |
| FR-2605 | Header/column order must match (case-insensitive) | P0 | Clear `UNKNOWN_LAYOUT` error |
| FR-2606 | 32-column structure table shown in UI + copy button | P1 | `GET /api/v1/layout` |

### 6.27 Glow & visual accessibility {#s6-27}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2701 | Glow uses theme tokens (`--accent`, `--ink`), never fixed colors | P0 | Consistent across 12 themes |
| FR-2702 | Different glow alpha for light/dark themes | P0 | `--glow-a` .38/.58 |
| FR-2703 | Text on selected rows/cells stays `--ink` | P0 | contrast ≥ 4.5 |
| FR-2704 | Dark themes use dark gray, not pitch black | P0 | `--bg` relLum ≥ 0.0045 |
| FR-2705 | Contrast regressions blocked by a test | P0 | `theme_contrast_test.go` |

### 6.28 Interactive Summary & KPI {#s6-28}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2801 | KPIs can be hidden/shown via gear | P0 | Per-archive pref |
| FR-2807 | The eye button **must survive** section archive-picker rendering; `sectionPicker` then `wireHeaders` must not clear the button host | P0 | Button present after picking an archive |
| FR-2802 | Per-KPI rounding: ceil/floor/0/1/2 decimals | P0 | In-card dropdown |
| FR-2803 | Multi-cell scope (checkbox) for Summary & Charts | P0 | `?cell=a,b` |
| FR-2804 | Per-section formula mode toggle — **removed v0.12** | – | No eye icon |
| FR-2805 | Cell click copies formula/location — **removed v0.12**; click only highlights | P0 | Highlight, no copy toast |
| FR-2806 | XLSX export includes Nama Cell column (leftmost) | P0 | AFTER column A |

### 6.29 Stock Mutation Report per Cell {#s6-29}

Dot-matrix print report per cell (`#/report`, Analytics group). Title
**Laporan Mutasi Stock Per Cell**; options: Archive + selected Cells + Period
(date pickers — **label only**, row data has no date column).

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-2901 | Columns `Item Name · M · Lot · S.Awal · HP · Spb · T.in · T.Out · S.Akhir` (9 columns — `Cell` only in the `CELL: xxx` block title); headers may wrap | P0 | Exact order & labels |
| FR-2902 | **Per-cell block**: data rows → `Sub Total` → cell KPI block | P0 | Structure repeats per cell |
| FR-2903 | Cell KPIs: Total Kapasitas (Pallet), Terisi (Pallet), Rata - Rata HP (Pallet), Rata - Rata Pengambilan (Pallet), Kapasitas Tersedia (Pallet), Estimasi Penuh (Hari), Pemasukan Bersih (Pallet), Total Baris — integers; `Total Baris` without UOM | P0 | Exact labels & units |
| FR-2904 | Capacity not filled → `-` + “parameter belum diisi” note | P0 | Not 0/negative |
| FR-2905 | **Grand Total = row count only, no KPI block** | P0 | Single total line |
| FR-2906 | Letter 8×11 (print width 7.5") / Letter 8½×11 (8.0") / A4 (7.77") paper — 0.25" margin per side is unprintable; font 10/12/13/15/17 (default)/18/20/24 cpi; auto-fit presets `wide` 127 (item 61), `normal` 111 (item 45), `compact` 96 (item 30), `elite` 90 (item 24), `two-line` 70 (10 cpi: line 1 = item 59 + M 3 + Lot 6; line 2 = 6 numbers @10 + 5 separators = 65, right-aligned to column 70) | P0 | No line over budget |
| FR-2913 | Column headers **must appear on the first page** (after the document title) and repeat on every following page; pages are joined with `\f\n` | P0 | Page 1 has headers |
| FR-2914 | `Sub Total` uses the identical row prefix — label in the Item Name column, the six numbers aligned to the same columns | P0 | No column shift |
| FR-2915 | **Test button** next to Print: 2 synthetic rows + Sub Total + KPI + Grand Total (`GET /api/v1/report.test.txt`, `POST /api/v1/report/test-print`); no archive needed; no printer → 409 | P0 | Print test without an archive |
| FR-2916 | Printing goes through a **y/n confirmation modal** (showing printer, paper, cpi, table lines, cell count) before `POST /report/print` | P0 | Never prints unconfirmed |
| FR-2917 | **Export .pdf** with no dependency (Courier base-14): margin 0.05–1.5" per side, font 4–24 pt (0 = auto = printable width / (0.6 × column count)), portrait/landscape, page sizes 576×792 / 612×792 / 595.3×841.9 pt, page-number footer; preview via `U.modal(..., {width})` + iframe `.pdf-prev` (56 vh) + Font/Margin/Orientation controls (250 ms debounced reload) + a confirmed **Download .pdf** button; prefs `pdf_font`/`pdf_margin`/`pdf_orient` | P0 | PDF opens and reads well |
| FR-2918 | **Two XLSX buttons**: `Export .xlsx` (dressed sheet `LAPORAN`: blocks + KPI + Grand Total) & `XLSX Plain` (sheet `DATA`, 13 columns `Src · Cell · Item Name · M · Lot · Ukuran · S.Awal · HP · Spb · T.in · T.Out · S.Akhir · Total P`, bold header + freeze + autofilter) | P0 | Both sheets correct |
| FR-2920 | **XLSX sheet option** (`Sheet` dropdown in front of both buttons): `All cells down` (default, one sheet) or `1 cell = 1 sheet` — `sheet=cell` splits the workbook per cell; `LAPORAN` appends a `TOTAL` sheet (Archive/Period + Grand Total) at the end; sheet names are sanitized (strips `: \ / ? * [ ]`, 31 rune cap, case-insensitively unique, collisions get a `-2` suffix) | P1 | Per-cell sheets correct |
| FR-2919 | File name `Mutasi_<selected cells>_<dd-mm-yy>[_plain].<ext>` — 1 cell → cell name, 2–3 → `A+B`, ≥4 → `n-cell`, none selected → `semua-cell`; `sanitize()` strips `: * ? " < > |` (48 char cap) + `filename*=` UTF-8 header; `dl=0` inline (preview) / `dl=1` attachment (download) | P1 | Safe, consistent file names |
| FR-2907 | Table lines **off by default** + toggle | P0 | Can be enabled |
| FR-2908 | **Native** print (not the browser dialog): Windows winspool RAW + DEVMODE (paper & portrait), Linux `lpstat` + `lp -o media=`; portrait locked | P0 | Text reaches printer |
| FR-2909 | Form feed + column header repeated per page (60 lines/page) | P0 | Page split correct |
| FR-2910 | No printer (including `-no-window`) → point to Export .xlsx | P0 | Clear message |
| FR-2911 | Export `.xlsx` sheet `LAPORAN` with the same structure, portrait page setup | P0 | Sheet & orientation correct |
| FR-2912 | `.txt` download + monospace preview in the UI | P1 | Readable on screen |
| FR-2921 | **Leftover budget is used**: `extra = inch×cpi − total` is given to the Item Name column; `lineW()`/`itemW()` use the effective width so numeric columns stay right-aligned and S.Akhir is never clipped (20 cpi Letter 8×11: item 59 → 82) | P0 | No empty space on the right |
| FR-2922 | **cpi 18 & 24** available in the dropdown, `validCPI`, and the pitch note (10/12/13/15/17/18/20/24 cpi) | P1 | Accepted by server & renderer |

### 6.30 Data Explorer {#s6-30}

View `#/explorer` (Analytics group): collapsible **Filter** block above the table
header; in-place filter rows `[Column ▾] [Mode ▾] [value] [×]`; `Add filter` and
`Add contains` buttons append rows. **Opening the view shows an unfiltered
table**: draft filters (`S.filters`, persisted per archive) are separate from the
applied filters (`S.applied`, not persisted) — the table and the export always use
`S.applied`.

The join logic is chosen with the **Match** dropdown and persisted per archive
(`logic`, default `or`):

- **OR** (default) — a row matches when **at least one** filter matches. Used to
  combine several `contains` filters so more rows come back.
- **AND** — every filter must match (previous behaviour).

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-3001 | Text modes (`contains` omni space-separated tokens, order-free, `equals`, `starts with`, `ends with`, `has value`, `empty`) for text columns | P0 | Order-free tokens match |
| FR-3002 | Number modes (`= > ≥ < ≤ has value empty`) for number columns | P0 | Comparison correct |
| FR-3003 | Join logic **OR/AND** selectable; default **OR** | P0 | Mode persisted & applied |
| FR-3004 | Filters + join mode persist per archive (`U.prefsFor`) | P0 | Restored after reload |
| FR-3005 | `Reset all` → y/n modal | P0 | No misclick |
| FR-3006 | Export .xlsx button of the filtered result | P0 | Filtered download |
| FR-3007 | Result table + paging + row count | P1 | Stays responsive |
| FR-3008 | Opening the view shows an **unfiltered** table; draft (`S.filters`) ≠ applied (`S.applied`) | P0 | Opens without filters |
| FR-3009 | **Apply** (apply the draft) · **Show all** (drop applied filters) · **Reset all** (y/n modal, delete rows) | P0 | Explicit flow |
| FR-3010 | Clicking a table cell → **Add as filter** popover (text → `contains`, number → `eq`, empty cell → `empty`) then Apply immediately | P1 | Filter from data |
| FR-3011 | The .xlsx export uses the **applied** filters (`S.applied`), not the draft | P0 | Download matches the table |
| FR-3012 | **`Add contains` button** appends a `contains` row on Item Name without a dialog; rows can be stacked before Apply | P0 | Many contains at once |
| FR-3013 | API accepts `?logic=or` (repeated `f=`) — `applyFiltersAny`; without `logic` the behaviour is AND | P0 | OR & AND both correct |
| FR-3014 | The filter summary states the row count and mode (`N rows · OR · k applied`) | P2 | Operator sees the active mode |


## 7 Business Rules & Formulas {#s7}

> Summary: the source of truth for calculation. If it conflicts with the file,
> the file wins, then the document is fixed.

### 7.1 Balance identity {#s7-1}

```
Saldo Akhir = Saldo Awal
            + Receipt Hasil Produksi + Inter Org In − Inter Org Out − Issuing
            + Hasil Produksi + Koreksi Hasil Produksi
            − Pemakaian Produksi + Koreksi Pemakaian Produksi
            + Transfer Hasil Produksi + Bpb + Bpr + Adjustment
            + Spb + Tac In + Tac Out + Ship Confirm + Other
```

Columns `Spb`, `Tac Out`, `Issuing`, `Pemakaian Produksi` are already negative in
the file. `Bpr` is signed **+** (v0.6.1 correction). Holds in 1,642/1,643 rows.

### 7.2 Total P {#s7-2}

```
Total P = ceil( Saldo Akhir / pallet_fill(size) )
```

Excel `ROUNDUP` = away-from-zero. Balance ≤ 0 → 0 pallets. Rounding is per row
(kept as a working habit); the unrounded value is also shown.

### 7.3 Fill standards & allocation {#s7-3}

| Size | Dus/pallet | Pallets/row | Row allocation |
|---|---|---|---|
| 30X30 | 108 | 35 | 5% |
| 25X40 | 132 | 28 | 51% |
| 40X40 | 96 | 15 | 15% |
| 20X40 | 120 | 28 | 28% |
| 30X60 | 96 | 35 | 1% |

Total warehouse rows: **164**. Σ allocation must be 100%.

### 7.4 Capacity & occupancy {#s7-4}

```
capacity_pallets(size)  = row_allocation × pallets_per_row
capacity_dus(size)      = capacity_pallets × dus_per_pallet
occupancy_dus           = Σ saldo_akhir / Σ capacity_dus
filled_pallets          = Σ Total P
days_to_full            = (capacity_pallets − filled_pallets) / avg_HP_per_day
```

FG21: capacity 4,341.08 pallets / 535,355.04 dus; occupancy 50.33%.

### 7.5 Period vs daily averages {#s7-5}

The old Excel computed averages per item row, not per day, then used that for
"time-to-full" — ambiguous. ZIGMA shows both: per-period and per-day average
(divisor = number of days in the period).

### 7.6 Row 71 exception {#s7-6}

`K OAKWOOD CREAM 40.00X40.00 (A)` lot `42K`, FG21: `BEFORE` writes Saldo Akhir
86, correct computation 0 (transfer out). The app uses the computed value (0) and
flags this row as a mismatch.

### 7.7 Size & brand normalization {#s7-7}

- Size: `30.00X30.00` / `30X30` / `30 x 30` → `30X30`.
- Brand: `ASIA TILE *` → `A`, `PLATINUM *` → `P`. When available, deriving from the
  item code (`F1A`/`F1P`/`F2B`/`F2Q`/`F2S`) is more reliable than the `T` column.

### 7.8 Rounding {#s7-8}

- `Total P` = ceil (away-from-zero), per row.
- Averages shown at 2 decimals.
- No currency; all values are dus/pallets (integer) + decimal averages.
- Display formatting via `Intl.NumberFormat('id-ID')`.

### 7.9 KPI summary block (rows 153–160) {#s7-9}

The source of truth is the `AFTER` sheet rows 153–160. All values are computed:

```
Total Capacity (Pallet) = Σ size (row_allocation × pallets_per_row)
Filled (Pallet)         = Σ Total P over selected cells
Available Capacity (P)  = Total Capacity − Filled
Days-to-full            = Available Capacity / Avg HP
Net Inflow (P)          = Avg HP − Avg Pickup
Total Rows              = warehouse parameter (default 164)
```

Compare with the sheet: `C153=4,341.08`, `C154=2,279`, `C155=54` (computed
54.2589…), `C156=41`, `C157=2,062.08`, `C158=38.186666…` (sheet uses constant 54; the app computes 38.004458 from avgHP 54.258898), `C159=13` (computed
13.2589…), `C160=164`. Three sheet values are pasted constants; the app computes
them.

### 7.10 Avg HP & Pickup (block 161–168) {#s7-10}

This block exists only in `PERHITUNGAN` (illustration). Verbatim formulas:

```
F163..F167 = AVERAGE(Hasil Produksi) per size   ' dus
G163..G167 = F/fill(size)                       ' pallets
G168       = SUM(...)                           ' Avg HP = 54.2589…

J163..J167 = AVERAGE(Spb) per size              ' negative dus
K163..K167 = ABS(...)                           ' BUG: ABS(range)
L163..L167 = ROUNDUP(K/fill,0)                  ' BUG: L167 divisor 132 (should be 96)
L168       = SUM(...)                           ' Avg Pickup = 41
```

Neutral specification:

```
rows(size)            = valued rows with that size_key
avg_HP_dus(size)      = AVERAGE(Hasil Produksi) over rows(size)
avg_HP_pallet(size)   = avg_HP_dus(size) / fill(size)
AvgHP                 = Σ size avg_HP_pallet(size)

avg_Pickup_dus(size)    = ABS(AVERAGE(Spb)) over rows(size)
avg_Pickup_pallet(size) = ROUNDUP(avg_Pickup_dus/fill, 0)
AvgPickup               = Σ size avg_Pickup_pallet(size)
```

Rules: default basis is **per item** (as in the file); an optional **per day** basis
(divisor = number of days) is an extra view. `AVERAGE` skips empty cells but counts
0; a size with no rows contributes 0 (not an error). Bug fixes: `ABS` per value,
divisor `30X60 = 96`.

---

## 8 Non-Functional Requirements {#s8}

> Summary: offline, build, performance, a11y, contrast, security, limits,
> migration, compatibility, diagnostics.

### 8.1 Offline & portability {#s8-1}

| ID | Requirement |
|---|---|
| NFR-101 | Fully functional without internet; no telemetry/CDN |
| NFR-102 | UI assets embedded (`go:embed`); one self-contained binary |
| NFR-103 | Data defaults beside the binary when writable; falls back to an OS folder |

### 8.2 Build & binary {#s8-2}

| ID | Requirement |
|---|---|
| NFR-201 | `CGO_ENABLED=0`; static, glibc-free; Windows portable without DLLs |
| NFR-202 | Every build produces both platforms |
| NFR-203 | Build does not require Docker/Podman |
| NFR-204 | Release build does not require HTML/CSS/JS (generated committed) |
| NFR-205 | Mandatory guards: `statically linked`, `ldd` not dynamic, `CGO_ENABLED=0` |

### 8.3 Performance {#s8-3}

| ID | Target |
|---|---|
| NFR-301 | First paint 150 rows < 1 s; 1,643 rows < 2 s |
| NFR-302 | Long task during filter/sort < 50 ms |
| NFR-303 | CLS < 0.1 |
| NFR-304 | JS ≤ 30 KB gzip; CSS ≤ 18 KB gzip |
| NFR-305 | Animations use only `transform`/`opacity`/`filter`; no layout thrash |

### 8.4 Accessibility {#s8-4}

| ID | Requirement |
|---|---|
| NFR-401 | Visible focus, `focus-visible`, skip link, `aria-current` on TOC |
| NFR-402 | Focus trap on drawer/dialog; focus returns to the trigger |
| NFR-403 | `aria-live` for toasts & row counts |
| NFR-404 | Table navigation via keyboard |
| NFR-405 | Semantic tables (`scope`, `aria-sort`) |

### 8.5 Contrast & themes {#s8-5}

| ID | Requirement |
|---|---|
| NFR-501 | Text/background contrast ≥ 4.5:1; accent ≥ 3:1; visible focus |
| NFR-502 | Each theme differs ≥ 4 of 6 axes (palette, gradient, texture, typography, shape, motion) |
| NFR-503 | `prefers-reduced-motion` disables all animation |
| NFR-504 | No external fonts; system stack per theme |

### 8.6 Security {#s8-6}

| ID | Requirement |
|---|---|
| NFR-601 | Loopback bind by default; no public bind without a flag |
| NFR-602 | Check `Host`/`Origin`; token for mutations |
| NFR-603 | No secrets in logs; no internal paths in the UI |
| NFR-604 | Input sanitization & body limits |

### 8.7 Resource limits {#s8-7}

| ID | Requirement |
|---|---|
| NFR-701 | Limits on file size, rows, and import memory |
| NFR-702 | Large imports streamed where possible |
| NFR-703 | DB WAL + `busy_timeout`; single writer |

### 8.8 Migration & data safety {#s8-8}

| ID | Requirement |
|---|---|
| NFR-801 | `PRAGMA user_version`; idempotent migrations |
| NFR-802 | Automatic backup before migration; no destructive operations |
| NFR-803 | Restore test must pass |

### 8.9 Compatibility {#s8-9}

| ID | Requirement |
|---|---|
| NFR-901 | Runs on Ubuntu 20.04 (glibc 2.31) and Windows 10/11 |
| NFR-902 | Window `--app` Chrome/Edge; default-browser fallback |
| NFR-903 | Times stored in UTC; localized only for display |

### 8.10 Logging & diagnostics {#s8-10}

| ID | Requirement |
|---|---|
| NFR-1001 | `log/slog`; level via flag; rotation into the data folder |
| NFR-1002 | `/healthz` returns version, pid, token |
| NFR-1003 | `-version` prints version + build stamp |

### 8.11 Client & chart budget {#s8-11}

| ID | Target |
|---|---|
| NFR-1101 | Core JS (SPA + icons) ≤ 120 KB gzip; **ECharts ~1 MB lazy-loaded** |
| NFR-1102 | CSS ≤ 30 KB gzip |
| NFR-1103 | All assets vendored; no CDN; offline |
| NFR-1104 | `dispose()` ECharts on view teardown; no leak |
| NFR-1105 | Server-side aggregation; render-point cap; `transform/opacity` |
| NFR-1106 | Chart animation off under `prefers-reduced-motion` |

### 8.12 Workspace & unrender {#s8-12}

| ID | Target |
|---|---|
| NFR-1201 | Snippet panels hold 0 row nodes |
| NFR-1202 | Only visible panels are rendered (IntersectionObserver + `content-visibility`) |
| NFR-1203 | Virtual scroll on full panels; 60 fps |
| NFR-1204 | 3 full panels open < 2 s |
| NFR-1205 | Unrender < 50 ms; re-render < 300 ms |
| NFR-1206 | **No auto-unmount**; user action only |
| NFR-1207 | DOM indicator accurate (nodes per panel + total) |

---

## 9 Architecture & Stack {#s9}

> Summary: principles, components, folders, dependencies, HTML/CSS/JS & theme rules,
> data flow.

### 9.1 Principles {#s9-1}

- One binary; no extra runtime.
- API-first: the SPA UI uses the same JSON endpoints as future consumers.
- All numbers computed; no pasted constants.
- Theme = single source, used by PRD + app.

### 9.2 Components {#s9-2}

`importer` (read & validate), `calc` (compute), `store` (SQLite), `server` (API +
SPA render), `web` (HTML/CSS/JS + assets), `theme` (CSS/JSON).

### 9.3 Folder structure {#s9-3}

```
main.go version.go paths.go assets.go server.go handlers.go proc_*.go
importer/      xls.go xlsx.go
calc/          calc.go rekap.go normalize.go
store/         store.go backup.go
exporter/      exporter.go
web/
  index.html
  css/         themes.css app.css
  js/          kv.js icons.js themes.js sidebar.js router.js api.js ui.js
               chart.js chart-types.js debug.js app.js views/*.js
  vendor/      echarts.min.js
  assets/      logo.svg
theme/         themes.json
prd/           v0.14.2/ tools/prdgen/
testdata/      golden.json
docs/          adr/
```

### 9.4 Dependencies & versions {#s9-4}

| Dependency | Version | Purpose |
|---|---|---|
| Go | 1.27 | language & toolchain |
| `modernc.org/sqlite` | latest | pure-Go SQLite (no cgo) |
| `github.com/xuri/excelize/v2` | v2.11 | `.xlsx` + live formulas |
| `github.com/shakinm/xlsReader` | v0.9.12 | `.xls` BIFF8 |
| Apache ECharts | 5.5 | interactive charts (vendored, lazy) |
| Tabler Icons | 3.49 | outline icons (inline SVG, vendored) |

Not used: UI framework, bundler, npm, ORM, web framework, YAML, Mojo, Docker, cgo.
The UI is plain HTML/CSS/JS with no build step.

### 9.5 UI rules (HTML/CSS/JS) {#s9-5}

- App UI: plain HTML/CSS/JS (no framework, no build step).
- Assets in `web/`, embedded via `go:embed all:web`; PRD generator still `html/template`.
- No CDN; all libraries (ECharts) vendored locally.
- Theme & preferences persisted via IndexedDB KV (`web/js/kv.js`).

### 9.6 Single theme source {#s9-6}

Single source: `theme/themes.json` (manifest) + `web/css/themes.css` (tokens).
`prd/build.sh` copies `themes.css` into `prd/vX/assets/`; the app `go:embed`s the
same file. No manual duplication.

### 9.7 Data flow import → AFTER {#s9-7}

`BEFORE` → format detection → parse → drop `Total` rows → validate (columns, size,
balance identity) → store `stock_rows` → compute `Total P` & recaps → render UI →
export CSV/XLSX.

### 9.8 Error handling {#s9-8}

Importer/calc errors carry stable codes; the UI shows an Indonesian message + next
step; detailed logs go to `slog` without leaking paths to the UI.

---

## 10 Data Model {#s10}

> Summary: SQLite schema, conventions, migration, backup, retention.

### 10.1 Conventions {#s10-1}

UTC times (`created_at`, `updated_at`); integer autoincrement IDs; dus/pallet
values as integers; canonical `size_key`; `source_row` keeps the original row.

### 10.2 Table schema {#s10-2}

| Table | Main content |
|---|---|
| `archives` | folder/archive, `parent_id`, name, `auto`, `locked`, `locked_at/by`, `deleted_at`, source_file, sha256, sheet, `layout_version`, period, row_count, note, `params_snapshot`, `cell_selection` |
| `cells` | cell name, sub_io_id |
| `stock_rows` | 32 `BEFORE` columns + `size_key`, `total_pallet`, `saldo_akhir_calc`, `mismatch`; `archive_id` |
| `parameters` | key/value/unit (global) |
| `size_params` | size → dus/pallet, pallets/row, allocation % |
| `audit_log` | entity, field, old, new, actor, time |
| `exports` | import_id, cell, format, time |

### 10.3 Indexes {#s10-3}

Indexes on `stock_rows(import_id)`, `stock_rows(cell)`, `stock_rows(size_key)`,
`stock_rows(item_name)`, `audit_log(created_at)`.

### 10.4 Migration {#s10-4}

Based on `PRAGMA user_version`; each step idempotent; backup before version bumps.

### 10.5 Retention & cleanup {#s10-5}

Import history is not auto-deleted. A manual "delete import" action also deletes
related `stock_rows` (transactional).

### 10.6 Backup & restore {#s10-6}

Backup to `backups/` before migration & large imports; restore is tested and must
pass.

### 10.7 Default parameter seed {#s10-7}

Initial seed is **empty** (no hardcoded constants); values are filled manually or
from a profile. `CellSizeRows` (cell × size) is the source of Total Rows & capacity;
`RowAllocPct`, `CellRows`, and `GridTotalRows` become derived/display values.

---

## 11 API {#s11}

> Summary: `/api/v1` contract, SPA assets, errors, auth slot.

### 11.1 Conventions {#s11-1}

JSON UTF-8; ISO-8601 UTC times; integer dus/pallet values; error
`{ "error": { "code", "message" } }`.

### 11.2 Endpoint list {#s11-2}

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/v1/state` | status, version, has-data |
| POST | `/api/v1/inspect` | detect sizes & cells from a file before import (no DB write) |
| POST | `/api/v1/import` | multipart import (period, name, template `profile_id`, params) |
| POST | `/api/v1/rng/destroy-all` | destroy every tagged RNG value across archives & profiles |
| GET | `/api/v1/rows` | filter/sort/page; repeated `f=column\|mode\|value` filters + `logic=or\|and` (default AND) |
| GET | `/api/v1/summary` | KPI + per-size recap |
| GET | `/api/v1/quality` | quality report |
| GET/PUT | `/api/v1/params` | parameters |
| GET | `/api/v1/export.csv` | `AFTER` CSV |
| GET | `/api/v1/export.chart.xlsx` | chart data XLSX (numbers) |
| GET | `/api/v1/export.xlsx` | formula XLSX |
| GET | `/api/v1/audit` | audit log |
| GET | `/api/v1/cells` | cell list + row counts |
| GET/PUT | `/api/v1/archives/{id}/cells` | cell selection (compute & export) |
| GET/PUT | `/api/v1/archives/{id}/params` | parameter snapshot + profile provenance (`profile_id`/`profile_name`); PUT rejected with `403` while the archive is locked |
| GET | `/api/v1/summary?group=cell` | recap + group-by (cell/size/brand/unit) |
| GET | `/api/v1/series` | chart data (server aggregate) |
| GET | `/api/v1/rows` | panel rows (BEFORE/PERHITUNGAN/AFTER, virtual) |
| GET | `/api/v1/archives` | archive tree |
| POST | `/api/v1/archives` | create folder |
| PATCH | `/api/v1/archives/{id}` | rename / move |
| POST | `/api/v1/archives/{id}/lock` | lock |
| POST | `/api/v1/archives/{id}/unlock` | unlock |
| POST | `/api/v1/archives/{id}/duplicate` | duplicate (deep copy) |
| POST | `/api/v1/archives/{id}/restore` | restore from Trash |
| DELETE | `/api/v1/archives/{id}` | soft delete |
| GET | `/api/v1/archives/{id}/export.xlsx` | formatted XLSX export |
| GET | `/api/v1/archives/{id}/backup.zgb` | `.zgb` backup |
| GET | `/api/v1/report.txt?archive=&cell=&paper=&cpi=&lines=&start=&end=` | dot-matrix text report (per-cell blocks + KPI + grand total) |
| GET | `/api/v1/report.xlsx?archive=&cell=&sheet=` | sheet `LAPORAN`, same structure, portrait page setup; `sheet=cell` → one sheet per cell + a `TOTAL` sheet |
| GET | `/api/v1/printers` | printer list + default printer |
| POST | `/api/v1/report/print` | native print to printer (body: archive, cells, paper, cpi, lines, start, end, printer) |
| GET | `/api/v1/report.plain.xlsx?archive=&cell=&sheet=` | sheet `DATA`, 13 raw columns (bold header + freeze + autofilter); `sheet=cell` → one sheet per cell |
| GET | `/api/v1/report.pdf?archive=&cell=&paper=&cpi=&lines=&margin=&font=&orient=&dl=` | PDF report (Courier base-14, no dependency) |
| GET | `/api/v1/report.test.txt?paper=&cpi=&lines=` | 2-line synthetic print test page (no archive) |
| POST | `/api/v1/report/test-print` | print the test page (body: paper, cpi, lines, printer); no printer → 409 |
| GET | `/api/v1/explore/export.xlsx?archive=&f=...` | XLSX export of Data Explorer filter result (applied filters) |
| GET/POST | `/api/v1/backups` | list / create DB backup |
| POST | `/api/v1/restore` | restore `.zgb` / DB backup |
| GET | `/healthz` | version, pid, token |

### 11.3 Request/response example {#s11-3}

```
GET /api/v1/rows?cell=PKF-FG21&q=*GREY*40*&sort=total_pallet&dir=desc&page=1
→ { "total": 12, "rows": [ { "item_name": "...", "saldo_akhir": 329, "total_pallet": 4 } ] }
```

### 11.4 Auth slot {#s11-4}

Desktop: no auth. A middleware slot is provided so a future server mode can add
token/OIDC without changing handlers.

### 11.5 Static assets & SPA fallback {#s11-5}

Assets (`/css/*`, `/js/*`, `/vendor/*`, `/assets/*`) are served from `go:embed`.
Any non-API path not matching a file → `index.html` (SPA hash router). `/partials/*`
and `kpi.html` no longer exist.

### 11.6 Error codes {#s11-6}

| Code | Meaning |
|---|---|
| `BAD_FORMAT` | file is not `.xls`/`.xlsx` |
| `NO_BEFORE` | `BEFORE` sheet missing |
| `TOO_LARGE` | exceeds file/row limit |
| `UNKNOWN_SIZE` | unknown size |
| `PERIOD_REQUIRED` | period not filled |
| `FORBIDDEN` | invalid Host/Origin/token |

### 11.7 Versioning & deprecation {#s11-7}

Breaking changes → `/api/v2`; the old path is kept for at least one minor version.

---

## 12 UI/UX {#s12}

> Summary: design principles, layout, components, states, interaction, print,
> responsive.

### 12.1 Design principles {#s12-1}

Clear before pretty; numbers easy to compare; themes never sacrifice legibility.
Style: plain HTML/CSS/JS SPA + 12 own themes (atlas-go-style sidebar).

### 12.2 Layout & navigation {#s12-2}

Shell: left sidebar (collapsible, **nested**) + content column (topbar + view area).
Topbar: collapse button, breadcrumb, **active archive** picker, theme picker.
Sidebar: groups **Main/Data/Analytics/Administration**; nested items (Archives,
Charts, Stock Mutation Report, Data Explorer); global actions (Import/Export/Theme). Collapsed = icons + tooltip; mobile = drawer.

### 12.3 Components {#s12-3}

KPI card, table (sort/filter/paging/drawer), cell-selection chips, detail drawer,
collapsible card (section), parameter form, toast, empty/loading, theme picker,
**archive tree** (lock/trash badges, per-archive actions), **debug inspector**.

### 12.4 Empty / loading / error states {#s12-4}

- Empty: dropzone + format example.
- Loading: skeleton shimmer + progress bar (not a spinner).
- Error: Indonesian message + next step + retry button.

### 12.5 Table interaction {#s12-5}

Header click = sort; Shift+click = secondary sort; row click = drawer; right click
= context (detail, filter motif, copy TSV). Sticky header + total footer.

### 12.6 Detail drawer {#s12-6}

All movement columns (zeros hidden by default), the `Total P` formula
(e.g. `ROUNDUP(96/96)=1`), and the source row number in `BEFORE`.

### 12.7 Print {#s12-7}

`@media print`: `paper` theme, sidebar/TOC/picker hidden, only KPI + recap +
quality warnings; `@page` portrait; filter block and dropdown popups (`ckd-pop`)
hidden. The mutation report does not use the browser dialog: the server sends RAW
text to the printer (Windows PrintDlgW/DEVMODE/winspool, Linux `lpstat` + `lp`),
portrait locked.

### 12.8 Responsive {#s12-8}

Desktop: fixed sidebar + wide content. Tablet (≤760px): sidebar 62px.
Mobile (≤825px): sidebar becomes a **drawer** (hamburger + overlay + focus trap).
Tables scroll horizontally; KPI grid adapts.

### 12.9 Language & number format {#s12-9}

Indonesian UI; numbers via `Intl.NumberFormat('id-ID')`; units (dus/pallet) in the
column headers.

### 12.10 Visual assets {#s12-10}

PNG @2x diagrams (SVG source): architecture, data-flow, port-lifecycle, erd,
layer-stack, import-states, milestone, theme-grid, cover, archive-tree,
xlsx-anatomy, cell-analytics, workspace-layout. Alt text mandatory;
total < 1.5 MB; no external URLs.

### 12.11 KPI board {#s12-11}

Eight cards with the exact sheet labels (`Total Kapasitas (Pallet)` … `Total Baris`),
grouped visually: Capacity · Averages · Estimate. Cards show the rounded value; a
`dihitung` badge. KPIs follow the cell
selection and filter; a per-cell table sits below the board. Card visibility is
controlled by a single eye button in the top-right of the section header
(`👁 Show: n/total`).

### 12.12 Multi-view workspace {#s12-12}

`BEFORE` + `AFTER` panels active; `PERHITUNGAN` optional (hidden by default, toggle).
Modes: **snippet all (default)** · focus one · tiled · sheet tabs (minimize/
maximize/close/reorder). Per-panel controls: `Ringankan`/`Tampilkan`, maximize,
split. Toolbar: `Ringankan semua`, `Tampilkan semua`, `Mode tampil`.
Apply per-panel DOM indicators + a status bar.

### 12.13 Chart board {#s12-13}

A single ECharts panel + type switcher (dropdown + thumbnails), metric/group/scope
selectors, a cell×size matrix toggle, and an Export menu (PNG, PNG+data, SVG, CSV,
XLSX). Follows filter + selection + theme; fallback data table always present.

### 12.14 Cell selection {#s12-14}

Cell checkbox panel (search, select all/none/invert); "skipped" badge; impact
summary ("N cells counted, M skipped"); `Save selection` button. Separate from the
(transient) view filter.

---

### 12.15 Debug Inspector {#s12-15}

Debug mode (atlas-go parity), frontend-only. Toggle via the sidebar Debug item,
`Ctrl/Cmd+Shift+D`, or `?debug=1`; `body.zigma-debug` (crosshair); ESC exits;
persist `zigma-debug`.

- Hover: highlight box (`#dbg-box`) + info chip (selector/tag/size). Click → **copy
  JSON** (tag/id/class, rect, dataset, selected styles).
- Diagnostics panel (`#dbg-panel`): all-attributes table ("show all"), version,
  theme, route, node count, API summary, memory.
- Pass-through for `[data-debug-ui]`, sidebar, topbar, modals. Disabled on print.

---

## 13 Theme Presets {#s13}

> Summary: 14 full presets, the 6-axis rule, tokens, picker, validation, gallery.

### 13.1 temas {#s13-1}

Each theme must differ in ≥ 4 of 6 axes: palette, gradient, texture, typography,
shape, motion. The validator rejects themes that only change the accent.
Manifest: `theme/themes.json`.

### 13.2 The 12 themes {#s13-2}

| # | Theme | Mode | Trait |
|---|---|---|---|
| 1 | Nimbus Soft (default) | light | large radius, soft shadow, accent #5B6CF0 |
| 2 | Corporate Steel | light | small radius, strong borders, steel accent |
| 3 | Editorial | light | serif, radius 0, halftone |
| 4 | Terracotta Kiln | light | warm, grain, serif |
| 5 | Sage Grid | light | green, grid pattern |
| 6 | Arctic Frost | light | cool, thin borders |
| 7 | Rosé Pine Dawn | light | muted, soft contrast |
| 8 | Midnight Indigo | dark | indigo, glass, glow |
| 9 | Carbon Tech | dark | graphite, mono, small radius |
| 10 | Obsidian Lime | dark | black, lime, grain |
| 11 | Plum Velvet | dark | aubergine, luxury serif |
| 12 | Nord Fjord | dark | Nord palette, calm |

Default light = Nimbus Soft; print = Editorial.

### 13.3 Token contract {#s13-3}

```
color     --bg --bg-2 --surface --surface-2 --surface-3
text      --ink --ink-muted --ink-faint --selection
line      --line --line-strong --focus
action    --accent --accent-2 --on-accent
gradient  --grad-hero --grad-accent --grad-sheen
shadow    --shadow --shadow-lift --glow
texture   --grain --pattern --pattern-opacity
shape     --radius --radius-sm --border-w --scrollbar
type      --font-head --font-body --font-mono --tracking-head --weight-head
motion    --dur --dur-fast --ease --lift --reveal-y --sheen --aurora-speed
```

Components must never use raw colors; colors map from tema.

### 13.4 Token mapping {#s13-4}

`--color-primary` → `--accent` (via `theme/bridge.css`), `--color-base-100` → `--bg`, `--color-base-200` → `--surface`,
`--color-base-content` → `--ink`, dst.

### 13.5 Picker & persistence {#s13-5}

Topbar theme picker; switch without flash (inline script); persisted via KV
(`zigma-theme`); the `zigma:theme` event triggers a chart redraw.

### 13.6 Validation {#s13-6}

`prdgen` checks complete tokens, contrast (ink/bg ≥ 4.5, on-accent/accent ≥ 3,
focus/bg ≥ 3), and the 6-axis rule. Failure → build failure.

### 13.7 Theme Gallery {#s13-7}

Appendix E renders 30 live cards (colors, gradient, button, description) with a
"Use this theme" button.

---

## 14 Motion System {#s14}

> Summary: animation layers, tokens, catalog, guardrails, degradation, budget.

### 14.1 Layers & libraries {#s14-1}

Native CSS + View Transitions API. No external animation library (Motion/GSAP/
anime/Lottie) and no morph engine.

### 14.2 Motion tokens {#s14-2}

`--dur`, `--dur-fast`, `--ease`, `--ease-spring`, `--lift`, `--reveal-y`,
`--sheen`, `--aurora-speed`. Values differ per theme.

### 14.3 Animation catalog {#s14-3}

1 theme switch, 2 hero aurora, 3 section reveal, 4 KPI count-up, 5 table rows,
6 filter chips, 7 drawer, 8 skeleton, 9 hover sheen, 10 number change,
11 TOC indicator, 12 toast, 13 chart entrance (bars grow/line draws),
14 panel open/close (ringankan/tampilkan), 15 SPA view transition. Details in Appendix G.

### 14.4 Guardrails {#s14-4}

Only `transform`/`opacity`/`filter`; at most 2 animations at once; no parallax,
particles, cursor trail; tables > 200 rows skip per-row stagger.

### 14.5 Degradation & reduced-motion {#s14-5}

`prefers-reduced-motion` disables everything; pause when the tab is hidden; weak
devices disable aurora & sheen; no View Transitions → crossfade.

### 14.6 Performance budget {#s14-6}

JS ≤ 30 KB gzip, CSS ≤ 18 KB gzip, paint < 1 s / < 2 s, CLS < 0.1, long task < 50 ms.

---

## 15 Security & Limits {#s15}

> Summary: local threat model, request protection, import/export limits.

### 15.1 Local threat model {#s15-1}

The app serves HTTP on loopback. Threats: a foreign web page hitting local
endpoints (CSRF/DNS rebinding), malicious import files, exports executed by a
spreadsheet.

### 15.2 Host / Origin / session token {#s15-2}

Only allow `Host` `127.0.0.1`/`localhost`; reject foreign `Origin`; a random
session token (from `zigma.port`) is required for mutations.

### 15.3 Import safety {#s15-3}

Size/row/decompression-ratio limits; cell type validation; never execute formulas
from the file; read values only.

### 15.4 Export safety {#s15-4}

CSV injection sanitized (`=`, `+`, `-`, `@` get a `'` prefix); XLSX carries no
macros; file names are sanitized.

### 15.5 Resource limits {#s15-5}

See NFR-701..703.

### 15.6 Corrupt file handling {#s15-6}

Corrupt/truncated file → `BAD_FORMAT` message; never create half-written rows.

---

## 16 Build & Release {#s16}

> Summary: artifacts, commands, glibc guard, checksum, CI, no container.

### 16.1 Artifacts {#s16-1}

`bin/V<version>/zigma-go_V<version>_linux-amd64`, `…_portable.exe`, `sha256sums.txt`.

### 16.2 Build commands {#s16-2}

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -trimpath -buildvcs=false \
  -ldflags '-s -w -X main.BuildStamp=<stamp>' -o bin/...linux-amd64 .

CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build -trimpath -buildvcs=false \
  -ldflags '-H=windowsgui -s -w -X main.BuildStamp=<stamp>' -o bin/...portable.exe .
```

### 16.3 glibc guard {#s16-3}

`file` → statically linked; `ldd` → not a dynamic executable; `go version -m` →
`CGO_ENABLED=0`. Failure → build aborted.

### 16.4 Checksum {#s16-4}

`sha256sum` for each artifact; included in releases.

### 16.5 CI guard {#s16-5}

`go vet`; `go test ./...`; build both
platforms; verify the glibc guard.

### 16.6 No container {#s16-6}

No Docker/Podman for the desktop build (ADR 0002).

### 16.7 Version numbering {#s16-7}

`version.go` is the single source; any meaningful change bumps the version; tag +
GitHub Release.

---

## 17 Acceptance & Testing {#s17}

> Summary: mandatory matching numbers, test types, visual regression,
> non-functional, DoD.

### 17.1 Golden fixture {#s17-1}

Test target = the **`AFTER`** sheet. Importing `excel/mutasi.xls`: the result is
compared value-by-value with `AFTER` — 150 rows × 10 columns + the 8-KPI block
(153–160). Σ `Saldo Akhir` 269,453 dus, Σ `Total P` 2,279 pallets, capacity
4,341.08, days-to-full 38.004458… days (full computation). `PERHITUNGAN` is only an illustration, not
the target. Whole file: 1,643 data rows, Σ `Saldo Akhir` 2,159,240.

### 17.2 Unit & table-driven {#s17-2}

Parser (`Total` row, empty, missing columns, decimal comma, unicode); `ceil`; size
normalization; balance identity; division-by-zero guard.

### 17.3 API contract {#s17-3}

Every endpoint has a test; error codes stable; pagination & filters correct.

### 17.4 UI end-to-end {#s17-4}

Import → table → filter → drawer → parameters → export; basic keyboard & screen
reader.

### 17.5 Visual regression {#s17-5}

5 key themes (Cream, Grey, Onyx, Cobalt, Editorial) × 2 languages × 3 viewports.

### 17.6 Non-functional check {#s17-6}

JS/CSS sizes; theme contrast; static `ldd`; offline (no external requests);
clean reduced-motion.

### 17.7 Definition of done {#s17-7}

All P0 FRs pass; golden matches exactly; both import formats identical; XLSX export
matches after recalc; both platforms build; PRD/README/CHANGELOG updated.

### 17.8 v0.6.1 acceptance {#s17-8}

- Importing a randomly named file succeeds; a different layout is rejected with a column diff + sheet list.
- Layout registry `v1` matches golden numbers exactly; adding `v2` does not change the core.
- Locked archives cannot be changed/deleted/moved; unlock is recorded in audit.
- Deep-copy duplicates are independent; soft delete is recoverable; hard delete only from Trash.
- XLSX export: 4 sheets, live formulas, parameter dropdowns work, recalc matches golden numbers.
- `.zgb` backup → restore is identical (rows, Σ Saldo Akhir, Σ Total P); corrupt checksum rejected.

### 17.9 Multi-cell, selection & charts acceptance {#s17-9}

- Synthetic fixture `testdata/multicell.xlsx`: Σ per cell == grand total; group-by subtotals consistent.
- Importing `BEFORE` yields an identical `AFTER` (150×10 + 8 KPIs), compared by value.
- The three sheet constants (`54`, `41`, `164`) are computed; `G168`/`L168` match; Days-to-full 38.186666…; Net Inflow 13.2589… (card 13).
- Changing `fill`/allocation/`total rows` changes the 8 KPIs; reverting restores them.
- Empty selection default = all cells; skipped cells vanish from KPI and export.
- Charts match table numbers; follow filter + selection; 100% stacked correct; animation off under reduced-motion.

### 17.11 v0.6.1 acceptance {#s17-11}

- Fully offline SPA; fallback table works.
- Animated canvas heatmap; instant under reduced-motion; table fallback present.
- Combined CSV includes `Cell`.

### 17.12 v0.6.1 acceptance {#s17-12}

- `combined` vs `per-cell` export produce equal numbers; folder zip valid + sha256.
- Period trend appears with ≥2 archives; what-if changes days/net without saving.
- Cell × size heatmap correct; reduced-motion disables animation.
- Fully offline SPA; no CDN; `ldd` static.
- `go test ./...`, glibc guard, `prd/build.sh check`, CI green.

### 17.14 v0.14.2 acceptance {#s17-14}

- XLSX sheet option: `Sheet` dropdown in front of both buttons; default `All cells down`.
- `sheet=cell` → `report.xlsx` = one sheet per cell + a `TOTAL` sheet (Grand Total);
  `report.plain.xlsx` = one sheet per cell, 13 columns + freeze + autofilter.
- Excel-safe sheet names: `: \ / ? * [ ]` stripped, 31 rune cap, case-insensitively
  unique (collisions get a `-2` suffix); an empty workbook still has one sheet.

### 17.15 v0.15.0–v0.16.5 acceptance {#s17-15}

- `CellSizeRows` + `CellTotalRows` must stay consistent; an import whose size-row
  sum exceeds the total is rejected with a per-cell message.
- Tagged RNG values can be destroyed in bulk; the topbar badge equals the stored count.
- Data Explorer defaults to **OR**: two `contains` filters return the union; AND
  returns the intersection; `logic` survives a reload.
- Parameter Profile has two tabs; the *Edit* tab saves to the archive, the
  *Template* tab saves to the profile; no global value table remains.
- Import uses the template: pick a file → matrix and per-cell parameters filled →
  import → the new archive's capacity reads correctly (not 0) without retyping.
- The 20 cpi Letter 8×11 report uses 150 columns (`wide` + 23 leftover to Item
  Name); `TestSAkhirTidakTerpotong` and `TestLayoutMemakaiSisaBudget` are green;
  cpi 18/24 are accepted by `validCPI` and listed in the dropdown.
- The KPI eye button is present in the Summary header even with the archive picker;
  hiding one card changes the label to `n-1/total`.
- Archive pickers show `name · start – end` in the topbar and section dropdown.

### 17.17 v0.17.1 acceptance {#s17-17}

- The **Parameter** page (template), the **Archive** editor, and **Import** use
  the unified editor: one section, one table per cell (Total rows per size,
  dus/pallet, pallet/row), presets + `−`/`+`, lock, RNG; `render_check`
  rejects the old matrix section.
- The "Apply profile to cell" button with a parameter-less profile: NO
  "Selected profile has no parameters" error toast — the cell opens empty to
  be filled; saving still works.
- Import: check "Save parameters as a new profile" + name → the new profile
  appears in the Parameter page profile list; the imported archive opens the
  editor with those parameters (provenance filled).
- The KPI button in the Summary header shows only the eye icon; number/label
  live in the tooltip; hiding cards still works.

### 17.16 v0.17.0 acceptance {#s17-16}

- Import a new archive with a template → open the **Archives** page → the
  **Parameter** button per row → the editor opens with fields pre-filled from
  the archive snapshot (cell×size matrix, per-cell parameters, source profile
  name).
- Saving in the editor → `PUT /archives/{id}/params` sends `params` +
  `profile_id`/`profile_name`; reopening the editor returns the same values
  (snapshot "sticks"); old archives without a snapshot read as empty without
  errors.
- The **Parameter** page has no "Edit Parameter" tab: profile CRUD only
  (save as profile, update, load, clone, rename, delete), template matrix,
  "Per-cell parameters (template)", and the 32-column structure.
- Locked archive: PUT params answers `403 arsip terkunci — buka kunci dulu`
  (`TestPutParamsRejectsLocked`); the snapshot is unchanged; the editor shows
  a 🔒 badge; GET stays allowed.
- `tools/render_check.cjs`: params has no `data-tab`, the `data-params`
  button exists on the Archives page, `ArsipParams.open` is available.

### 17.13 v0.14.1 acceptance {#s17-13}

- Per-cell report: data rows → Sub Total → 8-KPI block; Grand Total is row count
  only; empty capacity → `-` + parameter note.
- Letter 8×11 + 17 cpi uses the `normal` preset (111 chars); Letter 8½×11/A4 + 17 cpi
  uses `wide` (127); 10 cpi uses `two-line` (70). No line exceeds the budget.
- Form feed between pages + repeated column header; portrait locked.
- No printer: the print button shows a message pointing to Export .xlsx.
- Explorer: order-free `contains` tokens match; two rows on different columns = AND;
  filters restore after reload; `Reset all` goes through a y/n modal.
- Eye button: `Show: n/total` label is accurate, persisted per archive, cards clean.

### 17.10 Workspace acceptance {#s17-10}

- Three full panels open < 2 s; virtual scroll 60 fps.
- Snippet = 0 row nodes (measurable); manual `Ringankan`/`Tampilkan`; **no auto-unmount**.
- DOM indicator accurate (nodes per panel + total).
- Linked filter & scroll accurate; cross-highlight corresponding rows via `source_row`.
- Re-render restores state (scroll, sort, filter, columns, open rows).
- `PERHITUNGAN` hidden by default; toggle works.

---

## 18 Milestones {#s18}

> Summary: work order and exit criteria per milestone.

### 18.1 M0 Foundation {#s18-1}

Repo, README + badges, `.gitignore`, `theme/`, `testdata/golden.json`, ADRs, `prd/`
+ `prdgen` skeleton, pin HTML/CSS/JS. Exit: repo pushed, themes validated, PRD v0.7.0
published.

### 18.2 M1 Importer {#s18-2}

`importer` for `.xls`/`.xlsx`, magic-byte detection, drop `Total` rows. Exit: both
formats give identical 1,643 rows.

### 18.3 M2 Calculation & store {#s18-3}

`calc` + `store` + DB schema + golden test. Exit: FG21 matches exactly.

### 18.4 M3 API & UI {#s18-4}

API `/api/v1`, SPA (index+js), layout + table, sidebar, themes + motion. Exit:
filtering 1,643 rows is smooth.

### 18.5 M4 Summary & export {#s18-5}

KPI, per-size recap, quality report, CSV/XLSX export. Exit: valid export.

### 18.6 M5 Parameters & audit {#s18-6}

Parameter UI, allocation validation, audit log, backup. Exit: changes recorded.

### 18.7 M6 Build & release {#s18-7}

`build.sh` for both platforms + guard + checksum; CI; tag `v0.14.2`. Exit: static
binary runs on Ubuntu 20.04.

### 18.8 Exit criteria per milestone {#s18-8}

Each milestone: `go test ./...` green, build guard (when touching build), PRD/
README/CHANGELOG updated.

### 18.9 Dependency graph {#s18-9}

M0 → M1 → M2 → M2.5 → (M3, M3.5, M4) → M4.5 → M5 → M6. M7 (Android) is separate.

### 18.10 M2.5 Archive tree {#s18-10}

`archives` schema + migration, folder/archive CRUD, lock/unlock, soft delete,
deep-copy duplicate. Exit: locked archives cannot be changed; duplicates are
independent.

### 18.11 M3.5 Multi-cell, cell selection & charts {#s18-11}

Cell filter/group-by, cell × size matrix, cell selection (compute + export), ECharts
chart system + chart picker, BEFORE+AFTER workspace with snippet/focus/tiled/tabs,
manual `Ringankan`/`Tampilkan` + DOM indicator. Exit: Σ selected cells == grand
total; charts == table numbers; 3 full panels < 2 s; manual unrender measurable.

### 18.13 M7 Mutation report, data explorer & native printing {#s18-13}

Per-cell dot-matrix renderer + paper × font presets, native RAW printing (Windows
winspool / Linux CUPS), `LAPORAN` sheet, multi-row AND filtering for the explorer,
KPI eye button. Exit: no line over the preset budget; column header repeated per
page; no printer → redirected to Export .xlsx; order-free token & AND filters pass
tests; `go test ./...` green.

### 18.12 M4.5 Formatted XLSX export & backup/restore {#s18-12}

XLSX export (4 sheets, formulas, coloring, interactive), `.zgb` + DB backup,
restore with sha256 verification. Exit: export recalc matches golden numbers;
restore is identical.

---

## 19 Risks {#s19}

> Summary: technical, data, UX, build risks and their mitigations.

### 19.1 Technical {#s19-1}

| Risk | Mitigation |
|---|---|
| Old `xlsReader` (`go 1.13`) | Pin version; golden test; BIFF parser fallback over `mscfb` |
| XLSX formulas do not recalc | `fullCalcOnLoad`; value mode; state it in the UI |

| Large binary (~20–25 MB) | Fine for offline; monitor the budget |
| ERP layout changes (`mutasiv2`) | Layout registry; reject with a diff; add a layout without core changes |
| ECharts has no built-in animation | Entry animation via rAF + `setData(..., false)`; off under reduced-motion |
| Virtual scroll miscalculates row height | Measure row height at render; paging fallback if it fails |
| ECharts leaks after swap | Explicit `destroy()` on `SPA:beforeSwap`; test ≥10 swaps |

### 19.2 Data {#s19-2}

| Risk | Mitigation |
|---|---|
| Inconsistent row (row 71) | Flag it, never stay silent |
| Dirty ERP file | Quality report + limits + clear messages |
| Duplicate item+lot | Detect & flag |

### 19.3 UX {#s19-3}

| Risk | Mitigation |
|---|---|
| Large table feels slow | Paging + virtual; no stagger above 200 rows |
| 12 temas confusing | Default `System`; picker grouped light/dark |
| Animation distracting | Reduced-motion; budget guardrails |

### 19.4 Build & distribution {#s19-4}

| Risk | Mitigation |
|---|---|
| Binary touches glibc | Mandatory guard in `build.sh` |
| WebView2 missing on Windows | Default-browser fallback |
| HTML/CSS/JS toolchain missing at build | Generated files committed |

### 19.5 Mitigation table {#s19-5}

All risks above are tracked; high risks must have a test or automated guard before
release.

---

## 20 Deferred Decisions {#s20}

> Summary: intentionally unlocked items; opened only on real need.

### 20.1 Android {#s20-1}

Options: PWA, Go→WASM PWA, WebView shell + Go core, or native. Separate phase.

### 20.2 Server & ERP Vue {#s20-2}

Knowledge only; see Appendix F. Not built in v1.

### 20.3 Trend charts {#s20-3}

`ECharts` deferred to v1.1; v1 uses inline SVG sparklines.

### 20.4 Fonts {#s20-4}

Staying on the system stack. Custom fonts revisited if theme identity demands it.

### 20.5 App language {#s20-5}

Indonesian UI in v1; English later if needed.

### 20.6 Multi-tenant {#s20-6}

Not considered until there is a real SaaS need.

### 20.7 Layout `v2` {#s20-7}

Extra columns in `mutasiv2.xls/xlsx` are registered as a new layout in the
registry; the core stays unchanged. Alternative automatic grouping formats beyond
`YYYY/MM` are also deferred.

### 20.8 Charts & trends {#s20-8}

Cross-period trend (needs ≥2 archives) = P1. ECharts has no donut/gauge; replaced by
100% stacked + threshold bar. The heatmap plugin is validated in M3.5.

### 20.10 Manual folder CRUD {#s20-10}

Create/move/delete manual folders (needs `POST /api/v1/archives`) — deferred.

### 20.11 Server-side paging {#s20-11}

Server-side table paging/sort (`?page=&sort=&dir=`) — deferred (small test data).

### 20.12 Exotic formula functions {#s20-12}

Rare functions (e.g. `DGET`, array `VLOOKUP`, nested `INDEX`) are shown
verbatim; a full evaluator is not required.

### 20.9 Row date column {#s20-9}

Per-row date filtering is deferred until layout `v2` adds a date column; currently
the period is archive metadata only. Therefore **Period in the Stock Mutation
Report is a title label only** (date pickers), not a row filter.

---

## Appendix A — 100-Improvement Map {#a}

> Summary: the 100 old suggestions mapped to priority and milestone.

### A.1 Prioritization method {#a-1}

P0 = required for v1; P1 = after core; P2 = backlog. Each item maps to an `FR`/`NFR`.

### A.2 P0 {#a-2}

Correct import (format, `Total` row, period), golden computation, table + filter +
wildcard + paging, drawer, KPI + recap, data quality, parameters + validation,
formatted XLSX export, port lifecycle, themes + contrast, request security, import
limits, dual-platform build, PRD/README/CHANGELOG, **archive tree + lock + soft
delete + duplicate**, **`.zgb` backup/restore**, **multi-cell filter/group-by +
cell selection**, **user-chosen ECharts charts**, **BEFORE+AFTER workspace + manual
ringankan + DOM indicator**.

### A.3 P1 {#a-3}

File hash, replace/append, brand recap, chips, copy TSV, keyboard nav,
negative/duplicate balance flags, quality report export, parameter presets, export
metadata, audit log, backup, view transition, theme deep link.

### A.4 P2 {#a-4}

Search highlight, occupancy threshold, what-if slider, zip all cells, print/PDF,
count-up, warning threshold, extra parameter presets.

### A.5 Milestone matrix {#a-5}

M0→foundation, M1→import, M2→calculation, M3→API/UI/themes, M4→summary/export,
M5→parameters/audit, M6→build/release.

---

## Appendix B — Golden Numbers {#b}

> Summary: mandatory matching numbers. Single source `testdata/golden.json`.

### B.1 Whole file {#b-1}

1,643 data rows; Σ `Saldo Akhir` 2,159,240; file `Total` row 2,159,154.

### B.2 Cell FG21 {#b-2}

150 rows, Σ 269,453 dus, Σ 2,279 pallets, capacity 4,341.08, time-to-full
38.004458… days (full computation).

### B.3 Tolerance {#b-3}

Default 0; no rounding tolerance.

### B.4 Exception {#b-4}

Row 71 (`K OAKWOOD CREAM`, lot `42K`): file writes 86, computation 0; the app uses
0 and flags it.

### B.5 `AFTER` target + 8 KPIs + derived {#b-5}

Test target = the `AFTER` sheet (150 rows × 10 columns + KPI block 153–160). Golden
values: Σ `Saldo Akhir` 269,453 dus · Σ `Total P` 2,279 pallets.

| KPI | Value |
|---|---|
| Total Capacity (Pallet) | 4,341.08 |
| Filled (Pallet) | 2,279 |
| Avg HP (Pallet) | 54.2589… (card 54) |
| Avg Pickup (P) | 41 |
| Available Capacity (P) | 2,062.08 |
| Days-to-full | 38.004458… |
| Net Inflow (P) | 13.2589… (card 13) |
| Total Rows | 164 (parameter) |

Derived block 161–168 (illustration): `G168 = 54.2589…`, `L168 = 41`.

---

## Appendix C — BEFORE 32-Column Data Dictionary {#c}

> Summary: meaning of each column and its sign in the balance identity.

### C.1 Identity {#c-1}

`Io Id`, `Nama Unit`, `Nama Cell`, `Io Value`, `Sub Io Id`, `At Id`, `Item Code`,
`Item Name`.

### C.2 Master {#c-2}

`M` (brand), `T` (tile type), `Ukuran` (size), `Lot Number`.

### C.3 Numbers {#c-3}

`Saldo Awal`, `Receipt Hasil Produksi`, `Inter Org In`, `Inter Org Out`, `Issuing`,
`Hasil Produksi`, `Koreksi Hasil Produksi`, `Pemakaian Produksi`,
`Koreksi Pemakaian Produksi`, `Transfer Hasil Produksi`, `Bpb`, `Bpr`, `Adjustment`,
`Spb`, `Tac In`, `Tac Out`, `Ship Confirm`, `Other`, `Saldo Akhir`.

### C.4 Signs & always-zero columns {#c-4}

Subtract: `Inter Org Out`, `Issuing`, `Pemakaian Produksi`. The rest add (`Bpr`
included as +). 11 columns are always 0 in the fixture but are still read.

---

## Appendix D — Glossary {#d}

> Summary: key terms.

| Term | Meaning |
|---|---|
| BEFORE | Raw ERP export sheet |
| AFTER | Target format of the processed result |
| Cell | Warehouse/zone (FG21…FG37) |
| Total P | Pallet count for a row |
| Fill standard | Dus per pallet per size |
| Row allocation | Percentage of warehouse rows per size |
| Golden | Reference numbers that must match |
| Single theme source | One source for theme tokens |

---

## Appendix E — Theme Gallery (12 themes) {#e}

> Summary: 14 live presets. Click "Use this theme" to try one.

[[THEME_GALLERY]]

---

## Appendix F — ERP Vue Integration {#f}

> **INFORMATIONAL — NOT IN SCOPE.** Not built in v1. Knowledge only, if ever
> needed.

### F.1 Integration models {#f-1}

API-first (Vue calls `/api/v1/*`), same-origin reverse proxy, or iframe (not
recommended).

### F.2 Prerequisites if enabled {#f-2}

Versioned API, configurable base path, auth slot, UTC times, no absolute URLs.

### F.3 Technical notes {#f-3}

SQLite is single-writer; Postgres for multi-user; HTML/CSS/JS/SPA are not used by Vue.

---

## Appendix G — Motion Catalogue {#g}

> Summary: 15 animations, duration/easing per theme, and fallbacks.

### G.1 Animation table {#g-1}

| # | Animation | Trigger | Properties |
|---|---|---|---|
| 1 | Theme switch | theme change | clip-path/crossfade |
| 2 | Hero aurora | page | transform |
| 3 | Section reveal | scroll | opacity, transform |
| 4 | KPI count-up | load | rAF |
| 5 | Table rows | render/filter | opacity, transform |
| 6 | Filter chips | add/remove | transform |
| 7 | Drawer | open | transform, opacity |
| 8 | Skeleton | loading | background-position |
| 9 | Hover sheen | hover | transform, opacity |
| 10 | Number change | update | background |
| 11 | TOC indicator | scroll | transform |
| 12 | Toast | notification | transform, opacity |
| 13 | Chart entrance | data ready | transform (rAF) |
| 14 | Panel open/close | ringankan/tampilkan | transform, opacity |
| 15 | View/route transition | navigation | View Transitions |

### G.2 Duration/easing per theme {#g-2}

Follows each theme's `--dur`, `--dur-fast`, `--ease` tokens (Cream 600ms, Grey
180ms, Editorial 120ms, Carbon 150ms, etc.).

### G.3 Fallbacks {#g-3}

No View Transitions → crossfade; reduced-motion → instant.

---

## Appendix H — ADR Summary {#h}

> Summary: binding architecture decisions.

### H.1 Plain HTML/CSS/JS SPA {#h-1}

See `docs/adr/0005-ui-plain-html-css-js.md`.

### H.2 No Docker/Podman {#h-2}

See `docs/adr/0002-no-docker-static-build.md`.

### H.3 No Mojo {#h-3}

See `docs/adr/0003-no-mojo.md`.

### H.4 No shadcn {#h-4}

See `docs/adr/0004-no-shadcn.md`.

---

## Appendix I — Diagram Index {#i}

> Summary: list of PNG images and their SVG sources.

### I.1 List {#i-1}

| Image | Source | Used in |
|---|---|---|
| architecture | architecture.svg | §9 |
| data-flow | data-flow.svg | §9.7 |
| port-lifecycle | port-lifecycle.svg | §6.9 |
| erd | erd.svg | §10.2 |
| layer-stack | layer-stack.svg | §13/§14 |
| import-states | import-states.svg | §6.1/§12.4 |
| milestone | milestone.svg | §18 |
| theme-grid | theme-grid.svg | §13.2 |
| cover | cover.svg | page 1 |
| archive-tree | archive-tree.svg | §6.16 |
| xlsx-anatomy | xlsx-anatomy.svg | §6.7 |
| cell-analytics | cell-analytics.svg | §6.18/§6.20 |
| workspace-layout | workspace-layout.svg | §6.21/§12.12 |

**Figures.** SVG sources in `img/src/`, PNGs in `img/`.

![ZIGMA cover](img/cover.png)

![ZIGMA architecture](img/architecture.png)

![Data flow BEFORE to AFTER](img/data-flow.png)

![Port lifecycle](img/port-lifecycle.png)

![Entity relationship](img/erd.png)

![UI layer stack](img/layer-stack.png)

![Import state machine](img/import-states.png)

![Milestones](img/milestone.png)

![12 temas presets](img/theme-grid.png)

![Archive tree](img/archive-tree.png)

![XLSX export anatomy](img/xlsx-anatomy.png)

![Per-cell analytics](img/cell-analytics.png)

![Workspace layout](img/workspace-layout.png)

### I.2 Format {#i-2}

PNG @2x, transparent background where suitable, total < 1.5 MB, no external URLs.