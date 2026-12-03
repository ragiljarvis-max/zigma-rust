<div align="center">

# ZIGMA

**Z**ona **I**nventori **G**udang: **M**utasi & **A**nalitik

Aplikasi laporan stok & mutasi gudang keramik — import `BEFORE`, jadi `AFTER`.

[![Version](https://img.shields.io/badge/version-1.18.0-blue?style=for-the-badge)](CHANGELOG.md)
[![PRD](https://img.shields.io/badge/PRD-v0.17.1-blue?style=for-the-badge)](prd/v0.17.1/PRD-v0.17.1.id.html)
[![Go](https://img.shields.io/badge/Go-1.27-00ADD8?style=for-the-badge&logo=go&logoColor=white)](go.mod)
[![ECharts](https://img.shields.io/badge/ECharts-5.5-aa344d?style=for-the-badge)](web/vendor/echarts.min.js)
[![Icons](https://img.shields.io/badge/Icons-Tabler%20outline-206bc4?style=for-the-badge)](web/js/icons.js)

[![Linux](https://img.shields.io/badge/Linux-glibc--free-important?style=flat-square&logo=linux&logoColor=white)](#build)
[![Windows](https://img.shields.io/badge/Windows-portable-0078D6?style=flat-square&logo=windows&logoColor=white)](#build)
[![SQLite](https://img.shields.io/badge/SQLite-modernc-003B57?style=flat-square&logo=sqlite&logoColor=white)](https://pkg.go.dev/modernc.org/sqlite)
[![Themes](https://img.shields.io/badge/Themes-12-9b5de5?style=flat-square)](theme/themes.json)
[![Lang](https://img.shields.io/badge/Lang-ID%20%2F%20EN-lightgrey?style=flat-square)](prd/v0.6.1/)
[![License](https://img.shields.io/badge/License-MIT-green?style=flat-square)](#lisensi)

</div>

---

## Apa itu ZIGMA

ZIGMA menggantikan kerja manual Excel untuk laporan stok & mutasi gudang keramik.
Operator cukup meng-import satu file ekspor ERP (sheet `BEFORE`), ZIGMA menghitung
mutasi (Saldo Awal → Saldo Akhir), `Total P` (pallet), kapasitas gudang, okupansi,
dan estimasi penuh — lalu mengekspor `AFTER` dalam CSV/XLSX dengan formula hidup.

- **Offline penuh** — tanpa telemetry, tanpa cloud, tanpa CDN.
- **Single binary** — aset UI ter-embed (`go:embed`).
- **glibc-free** — `CGO_ENABLED=0`, statis, jalan di Ubuntu 20.04 (glibc 2.31).
- **Portable** — Windows `-H=windowsgui`, data di samping binary bila writable.

## Fitur inti

- Import `.xls` (OLE2/BIFF8) dan `.xlsx` (ZIP), deteksi dari magic bytes.
- **Import tidak bergantung nama file**: file unduhan ERP yang namanya acak tetap
  dibaca; data ditemukan lewat struktur (`BEFORE` / header 32 kolom).
- Registry layout `v1` (32 kolom sekarang) siap menerima `v2` tanpa ubah inti.
- Hitung identitas saldo penuh + `Total P = ceil(Saldo Akhir / isi pallet)`.
- Tabel: filter per kolom, sort multi-kolom, pencarian wildcard `*`, drawer detail.
- Ringkasan per cell & per ukuran: kapasitas, okupansi, estimasi penuh.
- **Total baris per cell × ukuran** (matriks) — diisi manual saat import &
  bisa diedit setelah import dari halaman Arsip (tombol "Parameter" per arsip;
  snapshot parameter "nancap" di arsip); satu cell boleh campuran ukuran.
  `Total Baris`, alokasi %, dan kapasitas diturunkan dari matriks ini.
- Laporan kualitas data: baris tidak cocok, duplikat, saldo negatif.
- 8 KPI resmi (persis blok `AFTER`): Total Kapasitas, Terisi, Rata-Rata HP,
  Rata-Rata Pengambilan, Kapasitas Tersedia, Estimasi Penuh, Pemasukan Bersih,
  Total Baris — semuanya dihitung, dapat di-adjust lewat parameter.
- **Multi-cell**: filter, group-by (`Cell/Ukuran/Merek/Unit`), matriks cell×ukuran;
  **seleksi cell** menentukan mana yang dihitung & diexport (default: semua).
- **Grafik Apache ECharts** dengan switcher (dropdown + thumbnail), real-time, dan
  export lengkap (PNG, PNG+tabel angka, SVG, CSV, XLSX) — ikut filter + seleksi.
- **Workspace multi-view** `BEFORE` + `AFTER` (PERHITUNGAN opsional): snippet/
  focus/tiled/sheet tabs, linked filter & scroll, tombol ringankan manual +
  indikator DOM.
- **Laporan Mutasi Stock Per Cell** (`#/report`) — dot-matrix per cell: baris data →
  Sub Total → blok KPI cell, Grand Total hanya jumlah baris; **9 kolom** (kolom
  `Cell` hanya di judul blok), margin rapat Letter 8×11 = 7,5" / 8½×11 = 8,0" /
  A4 = 7,77" × font 10/12/13/15/17/20 cpi (default 17) dengan preset auto-fit
  (`wide` 127 → `dua-baris` 70); garis tabel opsional; header kolom di halaman
  pertama + diulang tiap halaman; **cetak printer native** (Windows winspool RAW +
  DEVMODE, Linux CUPS `lpstat` + `lp`) lewat modal konfirmasi y/n, portrait
  terkunci; tombol **Test** (halaman uji tanpa arsip); **Export .pdf** (writer
  Courier tanpa dependensi, pratinjau + opsi font/margin/orientasi) dan **dua
  tombol XLSX** (`LAPORAN` berhias + `DATA` plain 13 kolom) dengan opsi sheet
  "semua cell turun" / "1 cell = 1 sheet"; nama file
  `Mutasi_<cell>_<dd-mm-yy>.ext`.
- **Eksplorasi Data** (`#/explorer`) — blok Filter collapsible, baris
  `[Kolom][Cara][nilai][×]` diedit di tempat, semua baris AND (mode teks & angka);
  buka = tabel tanpa filter, **Apply** / **Tampilkan semua** / **Reset semua**
  (modal y/n); klik sel tabel → "Tambahkan sebagai filter" lalu Apply; Export
  `.xlsx` memakai filter yang berlaku.
- **Tombol mata KPI** — satu tombol `👁 Tampilkan: n/total` di pojok kanan section
  Ringkasan; kartu KPI tetap bersih.
- **Archive tree**: grup otomatis `YYYY/MM` + folder manual, lock/unlock,
  duplikat deep copy, soft delete ke Sampah.
- **Export XLSX berformat** (sheet `AFTER`/`PARAMETER`/`RINGKASAN`/`KUALITAS`)
  dengan formula hidup, coloring, interaktif; mode `combined` / `per-cell sheet` /
  folder zip (MANIFEST sha256).
- **Backup/restore `.zgb`** + backup DB penuh, verifikasi sha256.
- SQLite autosave, backup, dan audit log.
- 12 preset tema, angka format `id-ID`.
- Port lifecycle: port tetap; reuse/bunuh instance ZIGMA sendiri; proses lain → persetujuan dulu.
- **Wiki Rumus** (`#/wiki`, tombol "Wiki Rumus" di bawah Tentang) — dokumentasi
  lengkap semua formula perhitungan ZIGMA (identitas saldo, mismatch, normalisasi
  ukuran/brand, Total P, total & alokasi baris, kapasitas, used rows, AvgHP,
  AvgPickup, Net, estimasi hari, okupansi, pangsa ukuran, periode, parameter
  per-cell, validasi, what-if, RNG) lengkap dengan rumus + referensi fungsi
  sumber; ada pencarian dan navigasi per grup.

## Cara menjalankan

```sh
# jalankan artefak build (versioned). Jangan jalankan binary lama/tercampur.
./bin/V1.18.0/zigma-go_V1.18.0_linux-amd64            # Linux (statis, glibc-free)
./bin/V1.18.0/zigma-go_V1.18.0_linux-amd64 -no-window # server saja
./bin/V1.18.0/zigma-go_V1.18.0_linux-amd64 -version   # cetak versi + build stamp
./bin/V1.18.0/zigma-go_V1.18.0_portable.exe           # Windows: jendela native (WebView2)

# atau build lokal: ./build.sh  (menghasilkan bin/V<versi>/...)
```

> **Penting:** badge versi di UI (topbar/sidebar) diambil dari server; bila
> menampilkan versi lama, berarti yang berjalan adalah binary lama — jalankan
> artefak terbaru dari `bin/V<versi>/`.

Status: **M0–M6, UI SPA (gaya atlas-go)** — importer, kalkulasi + 8 KPI, archive tree,
seleksi cell, chart **Apache ECharts** (switcher + thumbnail, export lengkap),
workspace multi-view, export XLSX (combined/per-cell/folder), backup/restore `.zgb`,
what-if, sidebar collapsible, **12 tema**, persistensi KV, debug inspector,
**laporan mutasi dot-matrix + cetak printer native**, **eksplorasi data multi-filter**.
Lihat PRD §1.7.

Flag: `-port` (default `40111`), `-host` (default `127.0.0.1`), `-data`, `-db`,
`-import <file>`, `-no-window`, `-version`.


## Port & akses jaringan

- Port default **40111**; bind `127.0.0.1` + IP Tailscale (bukan `0.0.0.0`).
- **Port tidak pernah pindah otomatis.** Bila port dipakai instance ZIGMA sendiri
  (zombie), proses itu dihentikan lalu bind ulang (3×, 250 ms); bila pemiliknya
  proses lain, ZIGMA menyebut nama + PID lalu meminta persetujuan untuk
  mematikannya (dialog native Windows / prompt y/n terminal). Ditolak → keluar.
  Proses sistem (session 0 / SYSTEM) ditolak tanpa dialog; `-no-window` di stdin
  non-terminal langsung menolak. Ghost ZIGMA lama sendiri dibunuh tanpa dialog.
- Lokal: <http://localhost:40111> · Tailscale: `http://<tailscale-ip>:40111`
- Remote: `ssh -L 40111:127.0.0.1:40111 <user>@rhel-prod-01` lalu buka lokal.
- Auto-stop **idle 3 jam** (tanpa autostart). Detail: [`docs/network.md`](docs/network.md).

```sh
./scripts/install-shell.sh   # pasang fungsi `zigma` (zsh/bash; fish opsional)
zigma                        # menu interaktif
zigma start | status | stop | restart | logs | kill-port | url | ssh
```

## Tentang

Kredit pembuat tampil lewat tombol **Tentang** di dasar sidebar (popup, hanya
tombol Close). Kredit bersifat integrity: bersumber dari server
(`GET /api/v1/about`) dan dijaga agar tidak dihapus/diubah.

## Verifikasi cepat

```sh
go test ./...                  # unit + kontras tema + rumus + CSV
node tools/render_check.cjs    # render 12 view SPA (tanpa browser)
```

## Build

```sh
./build.sh
```

Menghasilkan dua artefak (setiap build wajib dua platform):

- `bin/V<versi>/zigma-go_V<versi>_linux-amd64` — statis, bebas glibc
- `bin/V<versi>/zigma-go_V<versi>_portable.exe` — portable, tanpa jendela cmd

Tanpa Docker/Podman. Build langsung `CGO_ENABLED=0`. Lihat [ADR 0002](docs/adr/0002-no-docker-static-build.md).

## Struktur repo

```
prd/            # PRD ID/EN (MD + HTML) + generator + tema aset
theme/          # manifest 12 tema (PRD + aplikasi)
testdata/       # golden.json — satu sumber angka emas
docs/           # dokumen domain + ADR
excel/          # fixture mutasi.xls (jangan diubah)
```

## Dokumentasi

- [PRD v0.5.0 (Indonesia)](prd/v0.6.1/PRD-v0.5.0.id.html) · [English](prd/v0.6.1/PRD-v0.5.0.en.html)
- [Cara build PRD](prd/README.md) · [CHANGELOG](CHANGELOG.md)
- [Pemahaman Excel](docs/pemahaman-excel.md) · [Rumus](docs/rumus.md)
- [ADR](docs/adr/)

### Aturan dokumentasi

**Setiap perubahan wajib memperbarui:** `PRD` (naik versi), `README` bila menyentuh
fitur/struktur/badge, dan `CHANGELOG.md`. Bug → patch, fitur → minor, perilaku
breaking → minor + catatan migrasi. Versi PRD dan versi aplikasi berdiri sendiri.

**Badge versi wajib mengikuti `version.go`:** badge aplikasi di `README.md` dan
badge di UI (topbar/sidebar, diisi server dari `/api/v1/state`) harus sama dengan
`AppVersion`. CI menolak bila badge `README.md` ≠ `version.go`.

## Lisensi

MIT.