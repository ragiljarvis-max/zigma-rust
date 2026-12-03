# HANDOFF — zigma-rust (port ZIGMA-go → Rust)

## Konteks owner (WAJIB dibaca)
- Sumber asli: `~/projects/zigma` (Go, v1.18.0). **READ-ONLY referensi — JANGAN SENTUH.**
- Repo kerja: `~/projects/zigma-rust` (clone bersih tanpa .git; sudah `git init`, branch `main`).
- web/ frontend (HTML/CSS/JS ~6.5k LOC) DIPERTAHANKAN UTUH apa adanya — inilah kunci "UI 100% mirip".
  Jangan ubah perilaku frontend; backend Rust wajib melayani kontrak API + path aset yang PERSIS sama.
- Target artefak:
  1. Linux amd64 single binary, **glibc maksimal 2.31**, double-click → buka jendela browser `--app`.
  2. Windows amd64 **portable exe** (`-H=windowsgui`, tanpa jendela cmd), double-click → buka jendela.
- GitHub: buat repo baru `zigma-rust` di akun **ragiljarvis-max**, init, commit, push, upload bin ke Release.

## Target versi
- App versi awal port: **v2.0.0** (port mayor Go→Rust). Konstanta di `src/version.rs`
  (`APP_VERSION = "2.0.0"`, `APP_NAME = "zigma-rust"`, `AppVersionString()` → `ZIGMA-rust v2.0.0`).
- build.sh membaca versi dari `Cargo.toml` `version = "2.0.0"` — JAGA dua lokasi sinkron.

## Definisi SELESAI (owner certifies, bukan self-report)
- `cargo build --release` sukses (offline/vendored bila memungkinkan).
- `cargo test` hijau untuk unit test yang dibawa (setidaknya versi, path, filter, calc, store).
- `bash build.sh` menghasilkan:
  - `bin/V2.0.0/zigma-rust_V2.0.0_linux-amd64` → lolos gate glibc ≤ 2.31 (`tools/glibc_floor.py --max 2.31`).
  - `bin/V2.0.0/zigma-rust_V2.0.0_portable.exe` (windowsgui).
  - `sha256sums.txt`.
- Binary Linux `--version` mencetak `ZIGMA-rust v2.0.0`.
- Smoke test: jalankan binary (`--no-window`), `curl /api/v1/about` + `/` (index ter-embed) balas 200.
- Repo GitHub `ragiljarvis-max/zigma-rust` ter-push + Release `v2.0.0` berisi 2 bin + checksum.

## Peta port (Go → Rust)
Backend Go yang WAJIB diport (hapus semua `.go` di akhir; web/ + CHANGELOG.md + docs/ + refs/ + LICENSE dipakai):
- `main.go` → CLI flag (`-port/-host/-data/-db/-import/-period-start/-period-end/-no-window/-idle/-version`),
  default port 40111 (5 digit, 10000–65535), idle auto-stop 3 jam, reuse instance via portinfo,
  bindAll multi-host + pemaksa ambil port (SIGTERM→3s→SIGKILL / taskkill /T /F, hindari proses sistem).
- `paths.go`, `portinfo.go`, `portowner_unix.go`, `portowner_windows.go`, `proc_unix.go`, `proc_windows.go`
  → `src/paths.rs`, `src/portinfo.rs`, `src/portowner.rs` (cfg unix/windows).
- `server.go`, `handlers.go`, `handlers_report.go` → `src/server.rs`, `src/handlers*.rs`.
  Router pakai axum 0.8 (ada di registry). WAJIB 1:1 rute + method + path param + query param.
- `store/*.go` (SQLite) → `src/store*.rs` pakai `rusqlite` (bundled feature, STATIS).
- `excel/`, `importer/`, `exporter/` → `src/excel*`, baca pakai `calamine`, tulis pakai `rust_xlsxwriter`.
- `report.go`, `report_pdf.go`, `escp2.go` → `src/report*.rs` (PDF minimal writer sendiri, ESC/P2 print).
- `print_unix.go`, `print_windows.go` → `src/print.rs` (cfg).
- `window_windows.go`, `ui.go` → `src/launch.rs` buka jendela: urutan
  `google-chrome`/`google-chrome-stable`/`chromium`/`chromium-browser` (argumen `--app` lengkap
  seperti skill go-single-binary-webapp), lalu `firefox --new-window -profile <data>/ff-profile`,
  lalu `xdg-open`; Windows: `cmd /c start` / default browser. `std::process::Command` saja,
  TANPA dependency webview.
- `filters.go`, `idletrack.go`, `about.go`, `version.go`, `assets.go`, `appicon.go` → modul Rust padanan.
- Aset web di-embed: `rust-embed` (ada di registry) pada folder `web/`, serve di `/`.

## Rute API yang wajib ada (dari handlers.go, JANGAN ubah kontrak)
GET/POST /api/v1/archives, POST /api/v1/import, POST /api/v1/inspect,
GET /api/v1/archives/{id}, /rows, /before, /summary, /cells, PUT /cells,
POST /lock, /unlock, /duplicate, /restore, /hard-delete, PATCH /archives/{id},
GET /archives/{id}/backup.zgb, POST /api/v1/restore, GET/POST /api/v1/backups,
DELETE /api/v1/archives/{id}, GET /api/v1/export.xlsx|.zip|.csv|.chart.xlsx,
GET /api/v1/explore/export.xlsx, GET /api/v1/report.txt|.xlsx|.plain.xlsx|.pdf|.test.txt,
GET /api/v1/printers, POST /api/v1/report/print, POST /api/v1/report/test-print,
GET/PUT /api/v1/archives/{id}/params, GET/PUT /api/v1/archives/{id}/prefs,
GET /api/v1/archives/{id}/formulas, GET/POST /api/v1/param-profiles,
PATCH/DELETE /api/v1/param-profiles/{id}, POST /api/v1/param-profiles/{id}/clone,
POST /api/v1/rng/destroy-all, GET /api/v1/about, GET /api/v1/layout, GET /api/v1/audit,
GET /api/v1/series.

## Rencana FASE
- FASE 1 — scaffold Rust: Cargo.toml (axum, tokio, rusqlite bundled, calamine, rust_xlsxwriter,
  rust-embed, serde, serde_json, chrono, anyhow, thiserror, once_cell, rand, uuid, flate2, zip,
  base64, regex, walkdir, dirs, tempfile), `src/version.rs`, embed web/, `--version` jalan,
  server axum hidup + serve index + `/api/v1/about`, `cargo test` minimal, commit.
- FASE 2 — store SQLite + importer: skema + migrasi setara store/*.go, import Excel (calamine),
  inspeksi file, arsip CRUD, backup .zgb. Test store. Commit.
- FASE 3 — handlers inti + kalkulasi: archives/rows/before/summary/cells/params/prefs/formulas,
  filters, calc/rng/rekap/period, param-profiles, series/audit/layout. Commit.
- FASE 4 — report + export + print: report.txt/.xlsx/.plain.xlsx/.pdf, export.xlsx/.zip/.csv/.chart.xlsx,
  explore/export.xlsx, printers, print + test-print, escp2. Commit.
- FASE 5 — launcher jendela + portowner + idle + reuse instance + CLI import mode. Commit.
- FASE 6 — build.sh (zig cc glibc2.31 + windows gnu windowsgui), tools/glibc_floor.py,
  hapus semua .go sisa, README.md (badge versi v2.0.0, platform, glibc floor, cara build/jalankan,
  struktur dir, teknologi), UPSTREAM.md (upstream zigma-go, commit pinned), repo metadata
  `gh repo edit` (deskripsi + topics), push, Release v2.0.0 + upload 2 bin + sha256.

## Pitfalls / aturan
- SATU agent per repo: cek 0 proses spectre lain sebelum mulai.
- Offline build: vendor crate sekalian (`cargo vendor`) saat jaringan hidup, commit `vendor/` +
  `.cargo/config.toml` (source replacement) + `Cargo.lock`. build.sh wajib `--offline` setelah vendor.
- Windows target pakai `x86_64-pc-windows-gnu` (sudah terpasang) + linker mingw bila tersedia;
  bila mingw tak ada, pakai zig cc target windows-gnu atau rust-lld; JANGAN menggugurkan target
  Windows — deliverable wajib.
- glibc floor gate WAJIB lolos ≤ 2.31 (pakai zcc231 zig cc, contoh di ~/projects/terrazzo/rust/build.sh).
- JANGAN hapus folder `bin/V<versi lama>/` bila ada; buat folder baru saja.
- Jangan tambah fitur baru di luar port (scope = paritas 1:1). Jangan ubah web/frontend.
- Version bump wajib: setiap perbaikan setelah v2.0.0 naik patch/minor di version.rs + Cargo.toml.
- Bila spectre mati provider, orchestrator lanjutkan kerja langsung (deliverable > aturan delegasi).
