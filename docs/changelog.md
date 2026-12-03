# Changelog

Format mengikuti [Keep a Changelog](https://keepachangelog.com/), penomoran versi berurutan.
Bahasa dokumen: Indonesia.

---
## [1.18.0] — 2026-11-30

### Ditambahkan
- **Wiki Rumus** (`#/wiki`): tombol baru "Wiki Rumus" di footer sidebar (di bawah
  Tombol Tentang) membuka halaman dokumentasi seluruh formula perhitungan ZIGMA —
  19 rumus (identitas saldo, mismatch, normalisasi ukuran/brand, Total P, total &
  alokasi baris, kapasitas, used rows, AvgHP, AvgPickup, Net, estimasi hari,
  okupansi, pangsa ukuran, periode, parameter per-cell, validasi, what-if, RNG),
  tiap kartu memuat rumus + fungsi sumber di paket `calc`/`handlers.go`. Ada
  pencarian dan navigasi per grup.

## [0.17.2] — 2026-11-20

### Diperbaiki
- Rekap **"Total baris per cell × ukuran" untuk SEMUA cell** kembali terlihat
  di editor terpadu (`U.cellParamsEditor`): tabel per cell + rekap matriks
  antar-cell (baris=cell, kolom=ukuran + Σ + Total baris cell) di section yang
  sama; nilai saling mengikuti antar tabel.

### Diubah
- Import: opsi profil baru jadi **"+ Profil baru…" di dropdown `#imp-prof`**
  (input nama inline; checkbox `imp-save-prof` dihapus) — profil dibuat dari
  isi editor saat import, snapshot arsip memakainya. Pola sama di editor
  Arsip ("Profil sumber").
- Model data dikonfirmasi konsisten: 1 Parameter = 1 Profil = 1 Section.

## [0.17.1] — 2026-11-20

### Diperbaiki
- "Profil terpilih belum punya parameter" tidak memblokir lagi —
  `paramsFromProfile()` membaca `profil.CellProfiles[cell]` (bukan nilai global
  yang sudah dihapus sejak 0.16.5); profil tanpa nilai untuk cell tetap bisa
  diisi manual.

### Diubah
- Editor parameter jadi **satu section terpadu** (Parameter, editor Arsip,
  Import): satu tabel per cell memuat Total baris per ukuran + dus/pallet +
  pallet/baris (`U.cellParamsEditor` menggantikan `U.cellSizeRowsEditor`).
- Tombol KPI (Ringkasan) jadi **ikon mata saja** (label + counter pindah ke
  tooltip).
- Import: opsi **"Simpan parameter sebagai profil baru"** — profil dibuat
  dulu, id-nya dikirim sebagai `profile_id` import (snapshot + provenance).

## [0.17.0] — 2026-11-20

### Ditambahkan
- **Editor parameter arsip di halaman Arsip** (tombol `Parameter` per baris,
  modul `web/js/arsip-params.js`) — parameter "nancap" di arsip: field
  terisi dari snapshot, simpan `PUT /archives/{id}/params` + provenance.
- **Halaman Parameter jadi CRUD profil saja** (tab "Edit Parameter" dihapus,
  prefs `tab` tidak dipakai).

### Diubah
- Arsip terkunci menolak `PUT /archives/{id}/params` dengan `403` (konsisten
  seleksi cell & delete).

## [0.14.2] — 2026-11-02

### Ditambahkan
- **Opsi sheet XLSX** — dropdown `Sheet` di depan kedua tombol XLSX:
  **Semua cell turun** (default, satu sheet) atau **1 cell = 1 sheet**
  (`sheet=cell`). `Export .xlsx` mode per-cell memecah workbook per cell dan
  menambah sheet `TOTAL` (Arsip/Periode + Grand Total) di akhir; `XLSX Plain`
  mode per-cell memberi satu sheet per cell dengan 13 kolom + header bold +
  freeze + autofilter. Nama sheet aman Excel: `: \ / ? * [ ]` dibuang, cap 31
  rune, unik case-insensitive (tabrakan → sufiks `-2`); workbook tanpa baris
  tetap punya satu sheet. Prefs `xlsx_sheet`.

## [0.14.1] — 2026-11-02

### Ditambahkan
- **Laporan 9 kolom** — kolom `Cell` dibuang dari baris data (hanya judul blok
  `CELL: xxx`) supaya nama item ±42 char tidak terpotong: `Item Name · M · Lot ·
  S.Awal · HP · Spb · T.in · T.Out · S.Akhir`; `numw 8`, `mW 3`, `lotW 7`,
  `itemW = total − 66`. Preset baru `elite` 90 (item 24); `compact` 99 → 96
  (item 30); `dua-baris` 70 (baris 1 = item 59 + M 3 + Lot 6; baris 2 = 6 angka
  @10 + 5 pemisah = 65 rata kanan ke kolom 70).
- **Margin rapat + cpi 12/13/15** — lebar cetak Letter 8×11 = 7,5", Letter
  8½×11 = 8,0", A4 = 7,77" (0,25" per sisi tak bisa dicetak); cpi
  10/12/13/15/17/20 (default 17); keterangan cpi di UI (cpi besar = huruf
  kecil/rapat/kolom banyak; pitch printer harus sama, jangan PS/proportional).
- **Header kolom di halaman pertama** (`cur = title + hdr`), halaman dipisah
  `\f\n`, dan `Sub Total` memakai prefix identik baris data (angka sejajar
  kolom yang sama — tak geser lagi).
- **Tombol Test** di sebelah Print — halaman uji 2 baris sintetis + Sub Total +
  KPI + Grand Total; endpoint `GET /api/v1/report.test.txt` +
  `POST /api/v1/report/test-print`; tak butuh arsip; tanpa printer → 409.
- **Export .pdf** — writer PDF minimal tanpa dependensi (Courier base-14),
  `fontSize = lebar cetak/(0,6 × jumlah kolom)`, margin 0,05–1,5", font 4–24 pt
  (0 = otomatis), orientasi portrait/landscape, ukuran pt 576×792 / 612×792 /
  595,3×841,9, footer nomor halaman; pratinjau modal + iframe `.pdf-prev` (56 vh)
  + kontrol Font/Margin/Orientasi (reload debounce 250 ms) + tombol **Unduh .pdf**
  ber-konfirmasi; prefs `pdf_font`/`pdf_margin`/`pdf_orient`.
- **Dua tombol XLSX** — `Export .xlsx` (sheet `LAPORAN` berhias: blok + KPI +
  Grand Total) & `XLSX Plain` (sheet `DATA`, 13 kolom `Src · Cell · Item Name ·
  M · Lot · Ukuran · S.Awal · HP · Spb · T.in · T.Out · S.Akhir · Total P`,
  header bold + freeze + autofilter); endpoint `/api/v1/report.plain.xlsx`.
- **Nama file `Mutasi_<cell terpilih>_<dd-mm-yy>[_plain].<ext>`** — 1 cell → nama
  cell, 2–3 → `A+B`, ≥4 → `n-cell`, tak dipilih → `semua-cell`; satu helper untuk
  4 endpoint.

### Diubah
- **Cetak lewat modal konfirmasi y/n** — menampilkan printer, kertas, cpi, garis
  tabel, dan jumlah cell sebelum `POST /report/print`; portrait terkunci hanya
  untuk cetak RAW (PDF boleh landscape).
- **Konflik port: force kill tanpa prompt** — `askKill` dihapus, pemegang port
  langsung dihentikan (SIGTERM → 3 s → SIGKILL / `taskkill /T /F`);
  `dialog_unix.go` + `dialog_windows.go` dihapus, `isSystemProcess` pindah ke
  `proc_windows.go` (session 0/SYSTEM/PID ≤ 4) & `proc_unix.go` (PID ≤ 4);
  `-no-window` non-TTY tak mandek.
- **Eksplorasi Data: buka unfiltered → Apply** — draf filter (`S.filters`, persist
  per arsip) terpisah dari filter yang berlaku (`S.applied`, tak dipersist);
  tombol **Apply** · **Tampilkan semua** · **Reset semua** (modal y/n, hapus
  baris); klik sel tabel → popover "Tambahkan sebagai filter" (teks → `contains`,
  angka → `eq`, sel kosong → `empty`) lalu langsung Apply; Export `.xlsx` memakai
  filter yang berlaku.
- `sanitize()` diperkuat — membuang `: * ? " < > |`, cap 48 char; header
  `Content-Disposition` memakai `filename=` + `filename*=` UTF-8; `dl=0` inline
  (pratinjau) / `dl=1` attachment (unduh).
- `U.modal` menerima `opts.width` (mis. pratinjau PDF `min(1000px,96vw)`).

## [0.14.0] — 2026-11-02

### Ditambahkan
- **Laporan Mutasi Stock Per Cell** (`#/report`, grup Analitik) — laporan cetak
  dot-matrix: blok per cell (baris data → `Sub Total` → blok KPI cell), Grand Total
  hanya jumlah baris. Kolom `Cell · Item Name · M · Lot · S.Awal · HP · Spb ·
  T.in · T.Out · S.Akhir`, header boleh wrap; KPI cell ber-UOM penuh, angka integer,
  kapasitas belum diisi tampil `-` + “parameter belum diisi”.
- **Cetak printer native** — Windows winspool RAW (`OpenPrinter`/`StartDocPrinter`/
  `WritePrinter` + DEVMODE kertas & portrait), Linux CUPS (`lpstat` + `lp -o media=`).
  Portrait terkunci; form feed + header kolom diulang tiap halaman (60 baris).
  Tanpa printer (termasuk `-no-window`) → arahkan Export .xlsx.
- **Preset kertas × font** — Letter 8×11 (default) / Letter 8½×11 / A4 × 10/17/20 cpi
  (default 17). Renderer auto-fit preset `wide` 127, `normal` 111, `compact` 99,
  `dua-baris` 70 karakter; garis tabel default mati + toggle.
- **Eksplorasi Data** (`#/explorer`, grup Analitik) — blok Filter collapsible di atas
  header tabel, baris `[Kolom][Cara][nilai][×]` diedit di tempat, semua baris AND,
  persist per arsip, `Reset semua` via modal y/n, Export .xlsx hasil filter.
- **Tombol mata KPI** — satu tombol `👁 Tampilkan: n/total` di pojok kanan section
  Ringkasan; dropdown checkbox per KPI + `Semua`/`Kosongkan`; kartu KPI tetap bersih.
- **Filter multi-kolom di API** — `?f=kolom|mode|nilai` berulang (mode teks & angka,
  token `mengandung` urutan bebas); dipakai tabel & export.

### Diubah
- `filterRows` menerima aturan `f` berulang; endpoint baru `GET /api/v1/report.txt`,
  `GET /api/v1/report.xlsx`, `GET /api/v1/printers`, `POST /api/v1/report/print`,
  `GET /api/v1/explore/export.xlsx`.
- `U.checkDropdown` menerima `opts.btnText` (teks tombol khusus, mis. `n/total`).

## [0.13.0] — 2026-11-02

### Ditambahkan
- **Total baris per cell × ukuran (matriks)** — `CellSizeRows[cell][ukuran]`
  menyimpan baris fisik; satu cell boleh campuran ukuran. Bisa diisi saat import
  dan diedit setelah import. `Total Baris` = Σ matriks; alokasi %, total per cell,
  dan grid total jadi turunan.
- **KPI ber-satuan eksplisit** — nilai kapasitas/pallet memakai satuan `(Pallet)`,
  estimasi penuh `(Hari)`, total baris `(baris)`. Okupansi `(%)` tersedia di gear.
- Kapasitas belum diketahui → `Tersedia`, `Okupansi`, `Estimasi Penuh` tampil `-`
  dengan catatan “parameter belum diisi”.

### Diubah
- Hardcode kapasitas dibuang: seed profil default kosong, import tanpa profil
  memakai ukuran file dengan nilai 0, inspect file hanya menandai kanonik/non-standar.
- Scope cell eksak: kapasitas mengikuti matriks cell terpilih.
- Editor parameter: input alokasi % dihapus, diganti editor matriks cell × ukuran.

---
## [0.12.0] — 2026-10-27

### Dihapus
- Fitur rumus: hover rumus, tooltip, dan salin lokasi cell/rumus dari tabel
  (Data & Mutasi, Workspace, Ringkasan). Klik sel tetap menyorot seleksi saja.
- Daftar ukuran parameter hardcode: tabel parameter arsip kini kosong sampai
  arsip/file dipilih; 1 ukuran = 1 baris, diambil murni dari isi file.

### Diubah
- Port default **40110 → 40111**. Bila port dipakai proses lain, ZIGMA bertanya
  (dialog native Windows / prompt y/n terminal) sebelum mematikan; proses sistem
  ditolak otomatis. Port tidak pernah berpindah otomatis.
- Parameter arsip tanpa hardcode: `ParamsFor` tidak lagi menulis default ke
  snapshot saat dibaca; import tanpa param/profil memakai ukuran file saja.
- Scroll horizontal Workspace dibatasi di dalam tabel — panel & halaman tetap.

---
## [0.11.0] — 2026-10-26

Catatan: changelog rinci sejak v0.6.0 ada di `CHANGELOG.md` (root). Entri di bawah
adalah ringkas untuk berkas docs ini.

### Ditambahkan
- Multi-arsip aktif (dropdown checkbox di topbar) + picker arsip per section.
- `POST /api/v1/inspect` — ukuran terdeteksi dari file sebelum import.
- Jendela native Windows (WebView2) + ikon taskbar; translate Chromium mati.
- Rekap per ukuran 13 kolom (baris data, alokasi baris, pallet/baris, baris terpakai).

### Diubah
- Ukuran diambil dari `Item Name`; rekap menghitung semua ukuran (bukan 5 saja).
- Okupansi berbasis dus (`DusTotal / CapacityDus`), sesuai `N159`.
- Port tetap: tidak pindah port otomatis; bunuh instance ZIGMA sendiri lalu rebind.
- Sidebar: badge arsip dihapus, collapse/expand dianimasikan.
- Seleksi cell jadi dropdown di dalam tabel dan **menentukan** hitung + export.

### Diperbaiki
- `docs/rumus.md` §4.2: `M155 = L155*15`; bug `H155`/`H158` di file dicatat.

---
## [0.5.0] — 2026-10-21

### Ditambahkan
- **UI diimplementasikan ulang dari preview v2** — mengikuti tampilan shadcn zinc OKLCH asli (token warna dari `refs/shadcn-ui`), section collapsible dengan chevron, glow subtle, drawer detail baris, chips filter aktif yang bisa dilepas satu-satu, animasi count-up (anime.js), ripple klik, stagger masuk baris & kartu KPI. Semua menghormati `prefers-reduced-motion`.
- **anime.js di-vendor lokal** (`server/web/anime.min.js`, v3.2.2) — tidak lagi bergantung pada CDN; binary tetap jalan 100% offline.
- **Containerfile + build.sh (podman)** — build reproducible di Ubuntu 20.04 (focal, glibc 2.31). Cross-compile `linux-amd64` (statis) + `windows-amd64` (portable `-H=windowsgui`). Output ke `~/zigma/bin/{linux-amd64,windows-amd64}/`.
- **Import manual tetap** — aplikasi tidak memuat Excel otomatis saat start; state kosong ditampilkan bila belum import.

### Diubah
- `server/web/app.js` dan `server/web/index.html` diganti total mengikuti preview/v2, tapi data kini diambil dari backend Go (`/api/status`, `/api/rows`, `/api/summary`, `/api/parameters`); parameter disimpan lewat `PUT /api/parameters`.
- `server/web/styles.css` sudah identik dengan preview/v2 (zinc OKLCH).
- Versi dinaikkan ke 0.5.0.

---
## [0.4.0] — 2026-10-21

### Ditambahkan
- **Aplikasi dibuka dulu, Excel di-import manual.** `zigma-go` sekarang menjalankan server web dan membuka UI di browser (`http://localhost:8080`); tidak ada import otomatis saat start. Halaman UI menyediakan dropzone import (tarik-lepas/pilih file), KPI ringkasan, filter per kolom, pencarian omni wildcard `*`, urutan kolom (klik judul), dan export CSV.
- **Flag `-import <file>`** — import manual dari terminal; dipakai bareng `-no-window` untuk mode skrip (mis. cron): `zigma-go -import excel/mutasi.xls -no-window`.
- **Flag `-db <path>`** — lokasi file SQLite (default `zigma.db` di folder kerja).
- **API JSON** — `GET /api/status`, `POST /api/import` (multipart `file`), `GET /api/rows` (filter/sort/paging), `GET /api/export.csv`.
- **Parser `.xls` lawas (OLE2/BIFF8)** memakai `github.com/shakinm/xlsReader` (pure Go, tanpa cgo) — file export ERP `.xls` bisa dibaca utuh, termasuk sheet `BEFORE` 32 kolom.
- Struktur baru: `importer/` (deteksi format + baca sheet `BEFORE`), `store/` (perhitungan + SQLite), `server/` (UI + API), aset UI di-embed (`server/web`).

### Diperbaiki (bug → versi)
| Bug | Gejala di versi sebelumnya | Perbaikan | Diperbaiki di |
|---|---|---|---|
| Import paksa saat start | Binary langsung keluar dengan `Catatan: Gagal import: gagal membuka file Excel: unsupported workbook file format`, tidak ada UI sama sekali | Import dipindah ke manual (UI + flag `-import`); start hanya menyiapkan server | v0.4.0 |
| Deteksi format hanya dari ekstensi | File `.xls` lawas (atau file yang salahdinamai `.xlsx`) ditolak excelize dengan `unsupported workbook file format` | Format dideteksi dari magic bytes: OLE2 `D0 CF 11 E0` → `.xls`, ZIP `PK` → `.xlsx` | v0.4.0 |
| Parser `.xls` kustom salah header | `importer/xlsparser.go` menolak file `.xls` asli karena mengecek header `0x09 0x00` (BIFF mentah), padahal file `.xls` modern berformat OLE2 | Parser `.xls` diganti `xlsReader` (OLE2/BIFF8); berkas `xlsparser.go` dihapus | v0.4.0 |
| Pemetaan kolom `BEFORE` tidak sinkron | `importer/importer.go` menggeser kolom angka satu posisi (menganggap kolom `Tag No` tidak ada) → saldo/pallet salah | Satu pemetaan tunggal di `store.BuildRows` mengikuti header aktual 32 kolom (`Tag No` = kolom ke-9) | v0.4.0 |
| `UkuranKey` tidak pernah diisi | `Total P` selalu memakai standar isi default 108 dus/pallet | `UkuranKey` diisi dari kolom `Ukuran` lalu dinormalkan (`30.00X30.00` → `30X30`) | v0.4.0 |
| Tanda `Bpr` salah pada rumus saldo | Σ Saldo Akhir = 2.158.962 dus dan 2 baris tidak cocok dengan file sumber | File membuktikan `Bpr` **menambah** saldo (baris 557: 422 − 93 − 96 + 96 = 329 ✓). Setelah diperbaiki Σ = **2.159.154 dus** = sama dengan baris `Total` di file; sisa 1 baris tidak cocok (baris 71, bug ERP yang sudah terdokumentasi) | v0.4.0 |
| Baris `Total` ikut ter-import | Grand total file ikut terhitung sebagai data | Baris `Total` dibuang saat import (1 baris pada fixture) | v0.4.0 |
| Verifikasi angka manual | Angka fixture dicek satu per satu | Otomatis: cell `PKF-FG21` → 150 baris, Σ Saldo Akhir **269.453 dus**, Σ Total P **2.279 pallet** (sesuai [pemahaman-excel.md §7](pemahaman-excel.md)) | v0.4.0 |

### Diubah
- `docs/pemahaman-excel.md` §2.2/§6.1 dan `docs/rumus.md` §3 dikoreksi: tanda `Bpr` pada identitas saldo adalah `+` (bukan `−`), dan identitas saldo terpenuhi di 1642 dari 1643 baris data (pengecualian: baris 71).
- Binary statis dibangun ulang: `bin/V0.4.0/zigma-go-V0.4.0-linux-amd64` (CGO_ENABLED=0, bebas dependensi glibc) dan `bin/V0.4.0/zigma-go-V0.4.0-windows-amd64.exe`.

## [0.3.0] — 2026-10-21

### Diubah
- Binary static V0.3.0 built dengan CGO_ENABLED=0 untuk glibc 2.31 kompatibilitas
- **Fix: importFromExcel auto-detect .xls vs .xlsx** — sebelumnya hardcoded path excel/mutasi.xlsx gagal pada file .xls, sekarang mendeteksi ekstensi otomatis
- **Fix: xlsparser header validation** — perubahan dari 0x09 0x00 ke 0xD0 0xCF (OLE2 format) agar compatible dengan file .xls standar Excel
- **Fix: static binary glibc compatibility** — CGO_ENABLED=0 + -ldflags '-extldflags "-static"' menghasilkan binary bebas glibc dependency untuk Ubuntu 20.04 (glibc 2.31)
- Catatan: upgrade version ke v0.3.0

## [0.0.1] — 2026-10-20

### Ditambahkan
- Fixture Excel: excel/LAPORAN STOCK 1-17 OKT (CONTOH).xls (export ERP periode 1–17 Okt, 3 sheet: BEFORE, PERHITUNGAN, AFTER).
- docs/pemahaman-excel.md — struktur workbook, 32 kolom BEFORE, pemetaan BEFORE→PERHITUNGAN→AFTER, persebaran 13 cell, angka kunci cell PKF-FG21, daftar masalah kualitas data.
- docs/rumus.md — 377 formula diekstrak apa adanya: Total P = ROUNDUP(Saldo Akhir / standar isi, 0), blok ringkasan 152–160, blok rata-rata 161–168, blok standar isi 170–176, parameter tersirat (164 baris, 35/28 pallet per baris, alokasi 5/51/15/28/1%), 8 bug rumus + spesifikasi implementasi Go.
- docs/nama-project.md — kandidat nama project dari motif keramik + akronim.
- docs/rules.md — aturan repo (fixture tidak boleh diubah, dokumen ikut perubahan, build dua platform, verifikasi angka).
- README.md — ringkasan project, alur kerja lama vs baru, stack, indeks dokumen.

### Diketahui (temuan analisis)
- BEFORE baris 71 (K OAKWOOD CREAM 40.00X40.00 (A) lot 42K) tidak konsisten: Saldo Akhir tertulis 86, hitungan benar 0; berdampak ke baris Total (2.159.154 vs 2.159.240).
- 11 dari 17 kolom gerakan selalu 0 pada file contoh; angka produksi berasal dari Receipt Hasil Produksi, bukan kolom Hasil Produksi.
- PERHITUNGAN memakai konstanta manual (54, 41, 164, 31) dan range baris hardcoded per ukuran.

---
