# Plan v0.12.0 — hapus fitur rumus, parameter arsip tanpa hardcode, port 40111 + dialog, scroll workspace

Status: **SELESAI** — commit `dfc15ce`, build `bin/V0.12.0/`.
Acuan: `docs/rules.md`. PRD: `prd/v0.12.0/`.

---

## 1. Ringkasan permintaan

| # | Permintaan | Ringkas |
|---|---|---|
| 1 | Fitur rumus dihapus | Hapus hover rumus, tooltip, salin lokasi cell dari Data & Mutasi, Workspace, Ringkasan; klik sel hanya menyorot |
| 2 | Scroll horizontal Workspace | Tabel lebar scroll di dalam panel, tidak meluber ke halaman |
| 3 | Port default 40111 + dialog persetujuan | Port tidak pernah pindah otomatis; proses lain → tanya dulu; proses sistem ditolak |
| 4 | Parameter arsip tanpa hardcode | 1 ukuran = 1 baris dari isi file; tabel kosong sampai arsip/file dipilih; `ParamsFor` tidak menulis default ke snapshot |

---

## 2. Yang dikerjakan

### 2.1 Scroll horizontal Workspace

`web/css/app.css`:

- `#w-panels`, `.panel .body`, `.grid > *` → `min-width:0`.
- `.panel .body{overflow:hidden}`, `.panel .body > .tblwrap{max-height:340px}`.
- Scroll horizontal kini di dalam `.tblwrap`.

### 2.2 Hapus fitur rumus (hover + salin lokasi)

- `web/js/views/data.js` — buang `loadFx`, `showRowTip`/`showCellTip`/`moveTip`/`hideTip`, `tipEl`, referensi `S.fx`, `has-fx`; klik sel hanya `cell-sel`.
- `web/js/views/workspace.js` — buang `loadFx`, `S.fx`, `S.loadedFx`.
- `web/js/views/summary.js` — buang `fxOn`, `loadFx`, `attachFx`, tombol mata `sec-eye`, referensi `S.fx`.
- `web/js/ui.js` — buang `FX_AFTER`, `U.fxField/fxCol/a1/fxMatch`, `U.tip`, `U.copyCell`.
- `web/css/app.css` — hapus `.fx-tip*`, `.sec-eye*`, `.fx-cell*`, `tr.has-fx`.
- `mismatch` class di workspace **dipertahankan**.
- Endpoint `GET /api/v1/archives/{id}/formulas` **tetap hidup** (debug/export).

### 2.3 Parameter arsip tanpa hardcode

- `web/js/views/params.js` — buang `CANON` + `mergeSizes`; `paintArsip` memakai `res.sizes` (server, `{size,standard}`), 1 ukuran = 1 baris; badge `baru` dari `standard`; placeholder "Belum ada arsip/file" untuk tabel kosong.
- `web/js/views/import.js` — hapus `paintParams` (jalur profil pre-file); `applyProfile` pakai `resetParams` bila tanpa inspect.
- `handlers.go` — `getParams` kirim `sizes` berobjek `{size, standard}` via `calc.IsCanonicalSize`; `importParams(r, wb)` fallback dari `wb.Rows` via `calc.SizeOf` (kanonik diberi nilai standar, sisanya 0).
- `calc/rekap.go` — export `IsCanonicalSize`.
- `store/params.go` — `ParamsFor` mengembalikan Params kosong tanpa menulis default ke snapshot (baca-tanpa-tulis).

### 2.4 Port default 40111 + dialog persetujuan

- `main.go` — `defaultPort = 40111`; `bindAll` panggil `askKill(port, owner)` sebelum terminate+retry (3×, 250 ms).
- `dialog_unix.go` (baru) — prompt y/n via stdin; **non-TTY menolak langsung** tanpa prompt.
- `dialog_windows.go` (baru) — `MessageBoxW` y/n + guard `isSystemProcess` (session 0 / SYSTEM ditolak otomatis).
- `portowner_unix.go` / `portowner_windows.go` (baru) — deteksi PID + nama pemilik port LISTEN (`/proc/net/tcp{,6}` / `GetExtendedTcpTable`).
- Fix `windows.QueryFullProcessImageName` (kembalikan error, bukan 3-nilai) → cross-build Windows berhasil.
- Port **tidak pernah** berpindah otomatis; hanya zombie ZIGMA sendiri yang dibunuh tanpa dialog.

---

## 3. Verifikasi (semua LULUS)

1. `go build ./...`, `go vet ./...` — hijau.
2. `go test ./...` — golden FG21 tetap: 269.453 / 4.341,08 / 535.355,04.
3. `node --check` semua view JS + `node tools/render_check.cjs` — 12 view OK.
4. `./build.sh` → `bin/V0.12.0/` linux statis 18M + portable.exe 19M + `sha256sums.txt`, glibc guard OK, versi `ZIGMA-go v0.12.0`.
5. PRD — `./prd/build.sh v0.12.0 check` → 12 tema, 2 bahasa, 237 heading.
6. Grep sisa `U.tip|copyCell|fxOn|attachFx|mergeSizes|CANON|paintParams\(` → nol.

## 4. Belum diuji manual

- `-no-window` stdin non-TTY → menolak prompt (logika ada, mesin tanpa browser/CI alur sudah lewat kode).
- Smoke-test API `-import` runtime (golden sudah lewat `go test`).

---

## 5. Dokumen & rilis

- `version.go` → `0.12.0`; `CHANGELOG.md` + `docs/changelog.md` entri v0.12.0 (bagian Dihapus).
- `README.md` — badge 0.12.0, path `bin/V0.12.0/`, port 40111 + dialog.
- `docs/network.md`, `docs/rules.md`, `scripts/zigma` — 40110 → 40111.
- `prd/v0.12.0/` — baru (copy v0.11.0, edit paritas 237 heading), `prd/README.md` baris versioning.
- Commit: `dfc15ce` (semua file, termasuk 4 untracked + `prd/v0.12.0/`). Belum push.
