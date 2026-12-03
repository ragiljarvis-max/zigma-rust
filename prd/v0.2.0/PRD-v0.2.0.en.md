# ZIGMA — Product Requirements Document v0.2.0 {#top}

> **ZIGMA** — **Z**one **I**nventory **G**udang (warehouse): **M**utation &
> **A**nalytics. Ceramic warehouse stock & mutation reporting app. Import the
> `BEFORE` sheet from the ERP export, produce `AFTER` + capacity summary. This
> document is the product source of truth for the rebuild from scratch; the old
> version (v0.5.0) is not used.

---

## 1 Document Control {#s1}

> Summary: document identity, relationship to the app version, conventions, and
> binding change rules.

### 1.1 Status & version {#s1-1}

| Item | Value |
|---|---|
| Document | ZIGMA PRD |
| PRD version | `v0.2.0` (Draft) |
| Date | 2026-10-21 |
| Status | Draft for review |
| Related app version | `0.1.0` (unreleased) |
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
- The English version `PRD-v0.2.0.en.*` uses identical anchors.
- Decimal numbers use Indonesian format (comma), e.g. `4.341,08`.
- Heading anchors are explicit `{#sX-Y}` so they stay stable across languages.
- Requirements carry IDs `FR-...` and `NFR-...`.
- Golden numbers always reference `testdata/golden.json`.

### 1.5 Audience {#s1-5}

Developers (Go/HTMX/templ), warehouse operators (acceptance testing), warehouse
admins, and decision makers who approve scope.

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
| `BEFORE` | Raw stock/mutation export for all cells |
| `PERHITUNGAN` | Manual operator work for one cell |
| `AFTER` | Final ready-to-send result (export target format) |

Old flow: `BEFORE` → filter 1 cell → map columns → compute `Total P` → summary →
`AFTER`. ZIGMA mimics this flow for all 13 cells, without manual work.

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
lock/unlock, duplicate, soft delete), **`.zgb` backup/restore**, 14 themes, motion
system, PRD ID/EN + HTML.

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
(only on an official request). Trend charts (`uPlot`) deferred to v1.1.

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

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-601 | Parameters in DB: fill/pallet, pallets/row, allocation %, total rows | P0 | Not hardcoded |
| FR-602 | Edit via UI, validate Σ allocation = 100% | P0 | Warning otherwise |
| FR-603 | Parameter presets (e.g. 164 rows, expansion 200) | P2 | Selectable |
| FR-604 | Reset to default; changes recorded in audit | P1 | Full history |
| FR-605 | Division-by-zero guard | P0 | No crash |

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
| FR-709 | Formatted XLSX: sheets `AFTER`/`PARAMETER`/`RINGKASAN`/`KUALITAS` | P0 | 4 sheets present |
| FR-710 | Coloring: header, borders, banded rows, negative numbers red, mismatch highlighted | P0 | Mirrors `AFTER` look |
| FR-711 | Interactive: freeze panes, autofilter/table, data-validation dropdowns, conditional formatting, hyperlinks, formula-cell comments, sheet protection with parameter cells unlocked | P0 | Works in Excel/WPS |
| FR-712 | Defined names pointing at the `PARAMETER` block for `SUMIF`/`AVERAGEIF`/`ROUNDUP` | P0 | Live, in-sync formulas |
| FR-713 | Total row at the bottom + per-size recap on the `RINGKASAN` sheet | P1 | Numbers consistent |

### 6.8 API {#s6-8}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-801 | Every UI action has a JSON endpoint `/api/v1/*` | P0 | UI can be split off |
| FR-802 | HTML partials for HTMX | P0 | No manual JSON→DOM |
| FR-803 | Versioned, consistent error codes | P0 | §11 |
| FR-804 | Empty auth slot (desktop = no-auth) | P1 | Pluggable middleware |

### 6.9 Port & lifecycle {#s6-9}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-901 | Default port `40110`, `-port` flag, must be 5 digits (10000–65535) | P0 | Illegal port rejected |
| FR-902 | Reuse a healthy ZIGMA instance (`/healthz` token match) | P0 | Second process opens the old window then exits |
| FR-903 | Kill stale ZIGMA process: PID + executable path + start time | P0 | Other processes never killed |
| FR-904 | 5-digit port fallback (`40111…40199`, then random) | P0 | Still runs |
| FR-905 | `data/zigma.port` + `data/zigma.lock` (flock) | P1 | Reuse & audit |
| FR-906 | Default bind `127.0.0.1`; `-host` explicit | P0 | Never binds 0.0.0.0 without a flag |

### 6.10 Themes {#s6-10}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1001 | Picker with 14 presets + `System`, keyboard, `aria-pressed`, persist | P0 | Per §13 |
| FR-1002 | Deep link `?theme=<slug>` + anti-flash boot script | P0 | No flash |
| FR-1003 | Single `theme/` source for PRD and app | P0 | No manual duplication |
| FR-1004 | `Paper` forced on print, not in picker | P0 | Clean print |
| FR-1005 | Theme Gallery in the PRD (Appendix E) | P1 | 14 live cards |

### 6.11 Motion {#s6-11}

| ID | Requirement | Prio | Acceptance |
|---|---|---|---|
| FR-1101 | 12-animation catalog per §14 | P1 | Works & smooth |
| FR-1102 | KPI count-up (rAF), `id-ID` format | P2 | Final number still correct |
| FR-1103 | HTMX morph swap (idiomorph) preserves focus/scroll | P1 | Focus not lost |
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

---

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
the file. `Bpr` is signed **+** (v0.4.0 correction). Holds in 1,642/1,643 rows.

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
| 40X40 | 96 | 35 | 15% |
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
| NFR-204 | Release build does not require `templ` (generated committed) |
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

---

## 9 Architecture & Stack {#s9}

> Summary: principles, components, folders, dependencies, templ & theme rules,
> data flow.

### 9.1 Principles {#s9-1}

- One binary; no extra runtime.
- API-first: the HTMX UI uses the same JSON endpoints as future consumers.
- All numbers computed; no pasted constants.
- Theme = single source, used by PRD + app.

### 9.2 Components {#s9-2}

`importer` (read & validate), `calc` (compute), `store` (SQLite), `server` (API +
HTMX render), `web` (templ + assets), `theme` (CSS/JSON).

### 9.3 Folder structure {#s9-3}

```
main.go version.go paths.go assets.go db.go routes.go
importer/   xls.go xlsx.go import.go
calc/       calc.go rekap.go
store.go
web/        layout.templ components/ partials/ *_templ.go assets/
theme/      tokens.css themes.css print.css motion.css themes.json
prd/        v0.2.0/ tools/prdgen/
testdata/   golden.json
docs/       adr/
```

### 9.4 Dependencies & versions {#s9-4}

| Dependency | Version | Role |
|---|---|---|
| Go | 1.27 | language & toolchain |
| `modernc.org/sqlite` | latest | pure-Go SQLite (no cgo) |
| `github.com/xuri/excelize/v2` | v2.11 | `.xlsx` + formula writing |
| `github.com/shakinm/xlsReader` | v0.9.12 | `.xls` BIFF8 |
| `github.com/a-h/templ` | v0.3.1070 | UI templating |
| Pico CSS | v2 | base CSS (vendored) |
| HTMX | v2 | server-driven UI (vendored) |
| idiomorph | 0.8.0 | morph swap (vendored) |
| auto-animate | 0.10.0 | list animation (vendored) |

Not used: ORM, web framework, YAML, Mojo, Docker, cgo.

### 9.5 templ rules {#s9-5}

- `templ` is only for the app UI; the PRD generator stays on `html/template`.
- `*_templ.go` is committed; the release build never calls `templ`.
- `templ fmt` is mandatory; CI checks `templ generate` + `git diff --exit-code`.
- The templ version is pinned; never `@latest`.

### 9.6 Theme single source {#s9-6}

`theme/` is copied by `prd/build.sh` into `prd/vX/assets/`; the app `go:embed`s the
same files. No manual duplication.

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
| `archives` | folder/archive, `parent_id`, name, `auto`, `locked`, `locked_at/by`, `deleted_at`, source_file, sha256, sheet, `layout_version`, period, row_count, note, `params_snapshot` |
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

Initial seed from §7.3; editable via the UI; recorded in audit.

---

## 11 API {#s11}

> Summary: `/api/v1` contract, HTMX partials, errors, auth slot.

### 11.1 Conventions {#s11-1}

JSON UTF-8; ISO-8601 UTC times; integer dus/pallet values; error
`{ "error": { "code", "message" } }`.

### 11.2 Endpoint list {#s11-2}

| Method | Path | Purpose |
|---|---|---|
| GET | `/api/v1/state` | status, version, has-data |
| POST | `/api/v1/import` | multipart import (period, mode) |
| GET | `/api/v1/rows` | filter/sort/page |
| GET | `/api/v1/summary` | KPI + per-size recap |
| GET | `/api/v1/quality` | quality report |
| GET/PUT | `/api/v1/params` | parameters |
| GET | `/api/v1/export.csv` | `AFTER` CSV |
| GET | `/api/v1/export.xlsx` | formula XLSX |
| GET | `/api/v1/audit` | audit log |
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

### 11.5 HTMX partials {#s11-5}

`/partials/rows`, `/partials/summary`, `/partials/quality`, `/partials/params`
return HTML; used by HTMX with `hx-get` and idiomorph.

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
Style: Pico CSS + our own tokens, not imitating shadcn.

### 12.2 Layout & navigation {#s12-2}

Topbar (active cell, search, theme), sidebar (Archives, Dashboard, Data, Summary,
Quality, Parameters, Export, Trash, Audit), content area.

### 12.3 Components {#s12-3}

KPI card, table (paging/virtual), filter bar + chips, detail drawer, quality
banner, parameter form, toast, empty state, theme picker, **archive tree**
(lock/trash badges, context menu, breadcrumb, search).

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
quality warnings.

### 12.8 Responsive {#s12-8}

Desktop 3 columns; tablet 2; mobile 1 with a drawer. The PRD TOC becomes a drawer
on mobile.

### 12.9 Language & number format {#s12-9}

Indonesian UI; numbers via `Intl.NumberFormat('id-ID')`; units (dus/pallet) in the
column headers.

### 12.10 Visual assets {#s12-10}

PNG @2x diagrams (SVG source): architecture, data-flow, port-lifecycle, erd,
layer-stack, import-states, milestone, theme-grid, cover. Alt text mandatory;
total < 1.5 MB; no external URLs.

---

## 13 Theme Presets {#s13}

> Summary: 14 full presets, the 6-axis rule, tokens, picker, validation, gallery.

### 13.1 Manifest & 6-axis rule {#s13-1}

Each theme must differ in ≥ 4 of 6 axes: palette, gradient, texture, typography,
shape, motion. The validator rejects themes that only change the accent.
Manifest: `theme/themes.json`.

### 13.2 The 14 themes {#s13-2}

| # | Theme | Mode | Character |
|---|---|---|---|
| 1 | Cream | light | ivory + terracotta, serif, grain |
| 2 | Grey | light | zinc + cobalt, thin lines, sharp |
| 3 | Terracotta | light | clay, sunset, warm |
| 4 | Sage | light | kiln green, grid pattern |
| 5 | Rose | light | porcelain blush, rounded, soft lift |
| 6 | Arctic | light | ice, frosted, cool |
| 7 | Lilac | light | porcelain violet, display serif, shimmer |
| 8 | Editorial | light | newspaper, radius 0, halftone |
| 9 | Onyx | dark | charcoal + lime neon, grain |
| 10 | Cobalt | dark | deep glaze, aurora, glass |
| 11 | Amber | dark | ember, slab, warm glow |
| 12 | Forest | dark | deep green, organic pattern |
| 13 | Plum | dark | aubergine, luxury serif |
| 14 | Carbon | dark | graphite, condensed, technical |

`System` = Cream (light) / Onyx (dark). `Paper` is print-only.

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

Components must never use raw colors. Pico is mapped to tokens in each theme.

### 13.4 Pico mapping {#s13-4}

`--pico-primary` ← `--accent`, `--pico-background-color` ← `--bg`,
`--pico-color` ← `--ink`, `--pico-card-background-color` ← `--surface`,
`--pico-border-color` ← `--line`, etc.

### 13.5 Picker & persistence {#s13-5}

Topbar button → popover with 14 swatches + `System`; keyboard, `aria-pressed`,
Esc, focus returns; persist `localStorage('zigma-theme')`; `?theme=` override;
inline anti-flash boot script.

### 13.6 Validation {#s13-6}

`prdgen` checks complete tokens, contrast (ink/bg ≥ 4.5, on-accent/accent ≥ 3,
focus/bg ≥ 3), and the 6-axis rule. Failure → build failure.

### 13.7 Theme Gallery {#s13-7}

Appendix E renders 14 live cards (colors, gradient, button, description) with a
"Use this theme" button.

---

## 14 Motion System {#s14}

> Summary: animation layers, tokens, catalog, guardrails, degradation, budget.

### 14.1 Layers & libraries {#s14-1}

Native CSS + the View Transitions API as the base; `idiomorph` (morph swap) and
auto-animate (lists) for HTMX interaction. No Motion/GSAP/anime/Lottie.

### 14.2 Motion tokens {#s14-2}

`--dur`, `--dur-fast`, `--ease`, `--ease-spring`, `--lift`, `--reveal-y`,
`--sheen`, `--aurora-speed`. Values differ per theme.

### 14.3 12-animation catalog {#s14-3}

1 theme switch, 2 hero aurora, 3 section reveal, 4 KPI count-up, 5 table rows,
6 filter chips, 7 drawer, 8 skeleton, 9 hover sheen, 10 number change,
11 TOC indicator, 12 toast. Details in Appendix G.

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

`templ generate` + `git diff --exit-code`; `go vet`; `go test ./...`; build both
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

Import `excel/mutasi.xls`: 1,643 data rows, Σ `Saldo Akhir` 2,159,240. Cell FG21:
150 rows, Σ 269,453, Σ 2,279 pallets, capacity 4,341.08, time-to-full
38.186666… days.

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

### 17.8 v0.2.0 acceptance {#s17-8}

- Importing a randomly named file succeeds; a different layout is rejected with a column diff + sheet list.
- Layout registry `v1` matches golden numbers exactly; adding `v2` does not change the core.
- Locked archives cannot be changed/deleted/moved; unlock is recorded in audit.
- Deep-copy duplicates are independent; soft delete is recoverable; hard delete only from Trash.
- XLSX export: 4 sheets, live formulas, parameter dropdowns work, recalc matches golden numbers.
- `.zgb` backup → restore is identical (rows, Σ Saldo Akhir, Σ Total P); corrupt checksum rejected.

---

## 18 Milestones {#s18}

> Summary: work order and exit criteria per milestone.

### 18.1 M0 Foundation {#s18-1}

Repo, README + badges, `.gitignore`, `theme/`, `testdata/golden.json`, ADRs, `prd/`
+ `prdgen` skeleton, pin templ. Exit: repo pushed, themes validated, PRD v0.2.0
published.

### 18.2 M1 Importer {#s18-2}

`importer` for `.xls`/`.xlsx`, magic-byte detection, drop `Total` rows. Exit: both
formats give identical 1,643 rows.

### 18.3 M2 Calculation & store {#s18-3}

`calc` + `store` + DB schema + golden test. Exit: FG21 matches exactly.

### 18.4 M3 API & UI {#s18-4}

API `/api/v1`, HTMX partials, layout + table (templ), themes + motion. Exit:
filtering 1,643 rows is smooth.

### 18.5 M4 Summary & export {#s18-5}

KPI, per-size recap, quality report, CSV/XLSX export. Exit: valid export.

### 18.6 M5 Parameters & audit {#s18-6}

Parameter UI, allocation validation, audit log, backup. Exit: changes recorded.

### 18.7 M6 Build & release {#s18-7}

`build.sh` for both platforms + guard + checksum; CI; tag `v0.2.0`. Exit: static
binary runs on Ubuntu 20.04.

### 18.8 Exit criteria per milestone {#s18-8}

Each milestone: `go test ./...` green, build guard (when touching build), PRD/
README/CHANGELOG updated.

### 18.9 Dependency graph {#s18-9}

M0 → M1 → M2 → M2.5 → (M3, M4) → M4.5 → M5 → M6. M7 (Android) is separate.

### 18.10 M2.5 Archive tree {#s18-10}

`archives` schema + migration, folder/archive CRUD, lock/unlock, soft delete,
deep-copy duplicate. Exit: locked archives cannot be changed; duplicates are
independent.

### 18.11 M4.5 Formatted XLSX export & backup/restore {#s18-11}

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
| Stale generated `_templ.go` | CI `git diff --exit-code` |
| Large binary (~20–25 MB) | Fine for offline; monitor the budget |
| ERP layout changes (`mutasiv2`) | Layout registry; reject with a diff; add a layout without core changes |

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
| 14 themes confusing | Default `System`; picker grouped light/dark |
| Animation distracting | Reduced-motion; budget guardrails |

### 19.4 Build & distribution {#s19-4}

| Risk | Mitigation |
|---|---|
| Binary touches glibc | Mandatory guard in `build.sh` |
| WebView2 missing on Windows | Default-browser fallback |
| `templ` toolchain missing at build | Generated files committed |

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

`uPlot` deferred to v1.1; v1 uses inline SVG sparklines.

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
delete + duplicate**, **`.zgb` backup/restore**.

### A.3 P1 {#a-3}

File hash, replace/append, brand recap, chips, copy TSV, keyboard nav,
negative/duplicate balance flags, quality report export, parameter presets, export
metadata, audit log, backup, morph swap, theme deep link.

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
38.186666… days.

### B.3 Tolerance {#b-3}

Default 0; no rounding tolerance.

### B.4 Exception {#b-4}

Row 71 (`K OAKWOOD CREAM`, lot `42K`): file writes 86, computation 0; the app uses
0 and flags it.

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

## Appendix E — Theme Gallery {#e}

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

SQLite is single-writer; Postgres for multi-user; `templ`/HTMX are not used by Vue.

---

## Appendix G — Motion Catalogue {#g}

> Summary: 12 animations, duration/easing per theme, and fallbacks.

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

### G.2 Duration/easing per theme {#g-2}

Follows each theme's `--dur`, `--dur-fast`, `--ease` tokens (Cream 600ms, Grey
180ms, Editorial 120ms, Carbon 150ms, etc.).

### G.3 Fallbacks {#g-3}

No View Transitions → crossfade; reduced-motion → instant.

---

## Appendix H — ADR Summary {#h}

> Summary: binding architecture decisions.

### H.1 Pico + HTMX + templ {#h-1}

See `docs/adr/0001-ui-pico-htmx-templ.md`.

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

**Figures.** SVG sources in `img/src/`, PNGs in `img/`.

![ZIGMA cover](img/cover.png)

![ZIGMA architecture](img/architecture.png)

![Data flow BEFORE to AFTER](img/data-flow.png)

![Port lifecycle](img/port-lifecycle.png)

![Entity relationship](img/erd.png)

![UI layer stack](img/layer-stack.png)

![Import state machine](img/import-states.png)

![Milestones](img/milestone.png)

![14 theme presets](img/theme-grid.png)

![Archive tree](img/archive-tree.png)

![XLSX export anatomy](img/xlsx-anatomy.png)

### I.2 Format {#i-2}

PNG @2x, transparent background where suitable, total < 1.5 MB, no external URLs.