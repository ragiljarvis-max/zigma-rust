<div align="center">

# ZIGMA-rust

**Z**ona **I**nventori **G**udang: **M**utasi & **A**nalitik — port **Rust** dari ZIGMA-go

Aplikasi laporan stok & mutasi gudang keramik — import `BEFORE`, jadi `AFTER`.
Backend Go (`zigma-go`) sudah sepenuhnya digantikan backend Rust di `src/*.rs`;
UI web (`web/`) dipertahankan apa adanya.

[![Version](https://img.shields.io/badge/version-v2.0.0-blue?style=for-the-badge)](CHANGELOG.md)
[![License](https://img.shields.io/badge/license-MIT-green?style=for-the-badge)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.94-DEA584?style=for-the-badge&logo=rust&logoColor=white)](Cargo.toml)
[![Platform](https://img.shields.io/badge/platform-linux--amd64%20%7C%20windows--amd64-blue?style=for-the-badge)](#build)
[![glibc floor](https://img.shields.io/badge/glibc%20floor-%E2%89%A42.31-9b5de5?style=for-the-badge)](#build)
[![Tests](https://img.shields.io/badge/tests-86%2B%20passed-brightgreen?style=for-the-badge)](#verifikasi-cepat)

[![axum](https://img.shields.io/badge/axum-0.8-aa344d?style=flat-square)](Cargo.toml)
[![tokio](https://img.shields.io/badge/tokio-1-orange?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)
[![rusqlite](https://img.shields.io/badge/rusqlite-bundled%20SQLite-003B57?style=flat-square&logo=sqlite&logoColor=white)](Cargo.toml)
[![calamine](https://img.shields.io/badge/calamine-0.26-217346?style=flat-square)](Cargo.toml)
[![rust_xlsxwriter](https://img.shields.io/badge/rust__xlsxwriter-0.79-217346?style=flat-square)](Cargo.toml)
[![rust-embed](https://img.shields.io/badge/rust--embed-8-DEA584?style=flat-square)](Cargo.toml)

</div>

---

## Apa itu ZIGMA

ZIGMA menggantikan kerja manual Excel untuk laporan stok & mutasi gudang keramik.
Operator cukup meng-import satu file ekspor ERP (sheet `BEFORE`), ZIGMA menghitung
mutasi (Saldo Awal → Saldo Akhir), `Total P` (pallet), kapasitas gudang, okupansi,
dan estimasi penuh — lalu mengekspor `AFTER` dalam CSV/XLSX dengan formula hidup.

- **Offline penuh** — tanpa telemetry, tanpa cloud, tanpa CDN.
- **Single binary** — aset UI ter-embed (`rust-embed` dari `web/`).
- **Lantai glibc rendah** — binary Linux di-link pakai `zig cc` (target
  `x86_64-linux-gnu.2.31`), lantai glibc terukur ≤ 2.31 → jalan di Ubuntu 20.04.
  Dijaga oleh gate `tools/glibc_floor.py` di `build.sh`.
- **Portable** — `.exe` Windows dibangun `subsystem=windows` (tanpa jendela console),
  data di samping binary bila writable.

## Port Go → Rust (v2.0.0)

| Paket Go lama | Modul Rust baru |
| --- | --- |
| `main.go`, `server.go`, `ui.go` | `src/main.rs`, `src/server.rs` (axum + tokio) |
| `store/` (SQLite) | `src/store.rs` (rusqlite `bundled`) |
| `importer/`, `calc/`, `exporter/` | `src/importer.rs`, `src/calc.rs`, `src/exporter.rs` |
| `handlers.go`, `handlers_report.go` | `src/server.rs`, `src/report.rs` |
| `report.go`, `report_pdf.go`, `escp2.go`, `print_*.go` | `src/report.rs`, `src/pdf.rs`, `src/escp2.rs`, `src/print.rs` |
| `paths.go`, `portinfo.go`, `portowner_*.go`, `idletrack.go` | `src/paths.rs`, `src/portinfo.rs`, `src/portowner.rs`, `src/idletrack.rs` |
| `assets.go`, `appicon.go`, `about.go`, `version.go` | `src/assets.rs`, `src/about.rs`, `src/version.rs` |

Lihat [`UPSTREAM.md`](UPSTREAM.md) untuk commit upstream yang jadi basis port.

## Tech stack

- **axum 0.8** — HTTP router + multipart (upload import)
- **tokio 1** — runtime async (server, signal, fs)
- **rusqlite 0.37 (`bundled`)** — SQLite dikompilasi dari sumber, tanpa libsqlite3 sistem
- **calamine 0.26** — pembaca `.xlsx` (import sheet `BEFORE`)
- **rust_xlsxwriter 0.79** — penulis `.xlsx` berformula hidup
- **rust-embed 8** — aset `web/` di-embed ke binary

## Cara build

```sh
bash build.sh                 # Linux amd64 (glibc ≤ 2.31) + Windows portable exe
SKIP_WINDOWS=1 bash build.sh  # Linux saja
```

`build.sh`:

1. membaca `VERSION` dari `Cargo.toml`;
2. **Linux** — `cargo build --release --target x86_64-unknown-linux-gnu` dengan
   `CC` = `.cargo/zcc231-rs` dan linker `~/tools/bin/zcc231` (`zig cc -target
   x86_64-linux-gnu.2.31`), lalu `CARGO_NET_OFFLINE=true` bila `vendor/` ada;
   binary disalin ke `bin/V<versi>/zigma-rust_V<versi>_linux-amd64`;
3. **gate glibc** — `python3 tools/glibc_floor.py --max 2.31 <binary>`; build
   **GAGAL** bila lantai glibc binary > 2.31;
4. **Windows** — `cargo build --release --target x86_64-pc-windows-gnu` memakai
   `zig cc` sebagai linker (wrapper `.cargo/zig-cc-windows`, fallback `rust-lld`)
   + `-C link-args=-Wl,--subsystem,windows` agar tanpa jendela console; `.exe`
   disalin ke `bin/V<versi>/zigma-rust_V<versi>_portable.exe`;
5. membuat `bin/V<versi>/sha256sums.txt` dan mencetak `-version` binary Linux.

Prasyarat host build: `rustc`/`cargo` 1.94 (target `x86_64-unknown-linux-gnu` +
`x86_64-pc-windows-gnu` terpasang), `zig` 0.17.1 di `~/tools/zig-x86_64-linux-*/`,
wrapper `~/tools/bin/zcc231`. Tanpa Docker/Podman.

**Lantai glibc & toolchain Windows** (sekali setup, tanpa sudo — host ini tidak
punya binutils `ar` maupun mingw gcc):

```sh
mkdir -p ~/tools/root
# Linux: `ar` diambil dari `zig ar` (lihat .cargo/linux-shim/ar).
#
# Windows: binutils + CRT + gcc cross mingw diekstrak ke ~/tools/root
# (contoh noble; ambil dari http://archive.ubuntu.com/ubuntu/<path>, lalu
#  `dpkg-deb -x <file>.deb ~/tools/root`):
#   pool/universe/m/mingw-w64/mingw-w64-x86_64-dev_11.0.1-3build1_all.deb
#   pool/universe/b/binutils-mingw-w64/binutils-mingw-w64-x86-64_<ver>_amd64.deb
#   pool/universe/g/gcc-mingw-w64/gcc-mingw-w64-x86-64-posix_<ver>_amd64.deb
# lib host yang dibutuhkan cc1 cross-gcc (noble/main):
#   libisl23, libgmp10, libmpfr6, libmpc3
# header C umum mingw — paket mingw-w64-common TIDAK ada di repo noble, ambil
# dari Debian bookworm/main dan ekstrak ke ~/tools/root juga.
# Cek hasil ekstraksi:
ls ~/tools/root/usr/bin/x86_64-w64-mingw32-dlltool \
   ~/tools/root/usr/share/mingw-w64/include/stdarg.h
```

`build.sh` memakai wrapper di `.cargo/`: `zcc231-rs` (CC Linux, membuang
`--target` triple Rust yang tak dikenal zig), `x86_64-w64-mingw32-gcc` (linker
driver Windows → gcc-13-posix + `-B` jalur lib), `linux-shim/ar` (`zig ar` untuk
cc-rs) dan `win-shim/{ar,dlltool,windres}` (binutils mingw untuk rustc/cc-rs).

## Cara menjalankan

```sh
# artefak build (versioned). Jangan jalankan binary lama/tercampur.
./bin/V2.0.0/zigma-rust_V2.0.0_linux-amd64              # Linux (glibc ≤ 2.31)
./bin/V2.0.0/zigma-rust_V2.0.0_linux-amd64 --no-window  # mode server saja
./bin/V2.0.0/zigma-rust_V2.0.0_linux-amd64 -version     # cetak versi + build stamp
bin/V2.0.0/zigma-rust_V2.0.0_portable.exe               # Windows: buka jendela (subsystem GUI)
```

- **Double-click `.exe`** (Windows) → membuka jendela aplikasi; data di samping
  binary bila direktorinya writable.
- **`--no-window`** → mode server tanpa jendela/browser (untuk remote/SSH).
- Flag CLI: `-port` (default `40111`), `-host` (default `127.0.0.1`), `-data`,
  `-db`, `-import <file>`, `-period-start`, `-period-end`, `-idle <dur>`,
  `-no-window`, `-version`.

## Port & akses jaringan

- Port default **40111**; bind `127.0.0.1` + IP Tailscale (bukan `0.0.0.0`).
- **Port tidak pernah pindah otomatis.** Bila port dipakai instance ZIGMA sendiri
  (zombie), proses itu dihentikan lalu bind ulang; bila pemiliknya proses lain,
  ZIGMA menyebut nama + PID lalu meminta persetujuan untuk mematikannya.
- Auto-stop **idle 3 jam** (tanpa autostart). Detail: [`docs/network.md`](docs/network.md).
- Helper shell: `./scripts/install-shell.sh` → fungsi `zigma` (start/status/stop/...).

## Verifikasi cepat

```sh
cargo test                    # 86 test (unit + kontras + rumus + CSV + handler)
node tools/render_check.cjs   # render 12 view SPA (tanpa browser)
```

> `cargo test` polos gagal di host ini ("failed to find tool ar" — tak ada
> binutils `ar`). Gunakan `bash build.sh test`, yang memakai wrapper yang sama
> dengan build Linux (`zig ar` + `zcc231-rs`).

## Struktur direktori

```
src/            # backend Rust penuh (store, importer, calc, server, report, ...)
web/            # UI SPA (tidak berubah; di-embed via rust-embed)
assets/         # ikon aplikasi
scripts/        # helper shell (install-shell.sh)
tools/          # gate glibc (glibc_floor.py) + verifikasi artefak (check_artifacts.py) + render_check.cjs
testdata/       # golden.json + fixture multicell.xlsx
docs/           # dokumen domain + ADR
prd/            # PRD ID/EN + generator
excel/          # fixture mutasi.xls (jangan diubah)
theme/          # manifest 12 tema
build.sh        # build Linux glibc≤2.31 + Windows portable exe + gate + checksum
.cargo/         # wrapper zig cc (Linux glibc 2.31, Windows GUI, shim dlltool)
CHANGELOG.md    # catatan perubahan (entri v2.0.0 di paling atas)
UPSTREAM.md     # pelacakan commit upstream zigma-go yang jadi basis port
```

## Lisensi

MIT.
