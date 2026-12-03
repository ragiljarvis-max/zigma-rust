# ZIGMA — Product Requirements Document v0.17.1 {#top}

> **ZIGMA** — **Z**ona **I**nventori **G**udang: **M**utasi & **A**nalitik.
> Aplikasi laporan stok & mutasi gudang keramik. Import sheet `BEFORE` dari
> ekspor ERP, hasilkan `AFTER` + ringkasan kapasitas. Dokumen ini adalah sumber
> kebenaran produk untuk rebuild dari nol; versi lama diarsipkan; v0.17.1 adalah acuan aktif.

---

## 1 Document Control {#s1}

> Ringkasan: identitas dokumen, hubungan dengan versi aplikasi, konvensi, dan
> aturan perubahan yang mengikat.

### 1.1 Status & versi {#s1-1}

| Item | Nilai |
|---|---|
| Nama dokumen | PRD ZIGMA |
| Versi PRD | `v0.17.1` |
| Tanggal | 2026-11-20 |
| Status | Aktif |
| Versi aplikasi terkait | `0.17.1` |
| Pemilik | Ragil Satrio |

### 1.2 Hubungan versi PRD & aplikasi {#s1-2}

Versi PRD dan versi aplikasi berdiri sendiri. PRD naik versi setiap kali dokumen
berubah; aplikasi naik versi setiap kali perangkat lunak berubah. PRD boleh
`v0.1.1` sementara aplikasi masih `0.1.0`, dan sebaliknya.

### 1.3 Ruang lingkup dokumen {#s1-3}

Dokumen ini menggabungkan kebutuhan produk dan spesifikasi teknis dalam satu
dokumen gemuk (bukan PRD + SPEC terpisah): aturan bisnis, model data, kontrak
API, sistem tema, motion, keamanan, build, dan acceptance.

### 1.4 Konvensi penulisan {#s1-4}

- Bahasa Indonesia untuk dokumen ini; istilah teknis boleh Inggris.
- Versi English `PRD-v0.17.1.en.*` memakai anchor identik.
- Angka desimal format Indonesia (koma), mis. `4.341,08`.
- Anchor heading ditulis eksplisit `{#sX-Y}` agar stabil di kedua bahasa.
- Requirement diberi ID `FR-...` dan `NFR-...`.
- Angka emas selalu merujuk `testdata/golden.json`.

### 1.5 Audiens {#s1-5}

Pengembang (Go/SPA/HTML/CSS/JS), operator gudang (uji terima), admin gudang, dan
pemangku keputusan yang menyetujui scope.

### 1.7 Status implementasi {#s1-7}

Aplikasi `0.17.1`. Papan status resmi: **Done** (terkirim & teruji) dan **Todo**.

**Done — v0.11.0**

| # | Item | Bukti |
|---|---|---|
| R1 | **Multi-arsip aktif**: dropdown checkbox di topbar, tersinkron antar tab | `router.js` `App.setActive`, `app.js` topbar |
| R2 | **Picker arsip per section** di header section (dari set aktif) | `Z.sectionPicker`, `App.archiveFor` |
| R3 | **`POST /api/v1/inspect`** — ukuran/cell terdeteksi dari file sebelum import | `handlers.go` `inspectFile`, `views/import.js` |
| R4 | Tabel parameter Import mengikuti ukuran file (badge `baru` utk non-standar) | `paintParamsFromFile` |
| R5 | **Rekap per ukuran 13 kolom** + Σ tabel = total (semua ukuran dihitung) | `calc/rekap.go`, `views/summary.js` |
| R6 | Ukuran bersumber **Item Name** (`30.00X30.00` → `30X30`), `Ukuran` fallback | `calc.SizeOf` |
| R7 | **Parameter arsip terpisah** dari profil + tombol cepat 28/35 pallet/baris | `views/params.js` `paintArsip` |
| R8 | **Total baris per cell**: dropdown cell + auto-eliminasi cell terpakai | `U.cellRowsEditor` `options` |
| R9 | **Data & Mutasi**: dropdown cell multi = seleksi persisten + filter tabel | `views/data.js`, `PUT /cells` |
| R10 | **Workspace**: hanya `.tblwrap` scroll horizontal (`table.dt.wide`) | `app.css`, `views/workspace.js` |
| R11 | **Animasi transisi section** (stagger `--tx-i`), hormat `prefers-reduced-motion` | `Router.animate`, `@keyframes z-sec-in` |
| R12 | **Sidebar**: badge arsip dihapus; collapse/expand animasi `max-width`+`opacity` | `sidebar.js`, `--side-label-w` |
| R13 | **Windows native window** WebView2 + ikon taskbar ZIGMA; translate mati | `window_windows.go`, `appicon.go` |
| R14 | **Port tetap**: bunuh zombie ZIGMA sendiri, rebind 3×; tanpa pesan: pemilik port | `main.go` `bindAll` |
| D1 | Okupansi = dus-based (`DusTotal/CapacityDus` = `N159`), override dihapus | `calc/rekap.go`, `handlers.go` |
| D2 | Fix `docs/rumus.md` §4.2: `M155 = L155*15`; bug `H155`/`H158` didokumentasikan | `docs/rumus.md` |

**Done — v0.12.0**

| # | Item | Bukti |
|---|---|---|
| D3 | **Fitur rumus dihapus**: hover/tooltip & salin lokasi dari tiga tabel (Data & Mutasi, Workspace, Ringkasan); klik sel hanya menyorot | `views/data.js`, `workspace.js`, `summary.js`, `ui.js` |
| D4 | **Parameter arsip tanpa hardcode**: tabel mengikuti `res.sizes`, kosong sampai arsip/file dipilih, 1 ukuran = 1 baris; `ParamsFor` tidak menulis default ke snapshot; import memakai ukuran file saja | `views/params.js`, `import.js`, `store/params.go`, `handlers.go` |
| D5 | **Port default 40111**; pemegang port dihentikan **paksa** tanpa dialog (SIGTERM → 3 s → SIGKILL / `taskkill /T /F`, v0.14.1); proses sistem/session-0 tidak pernah dimatikan | `main.go`, `proc_*.go`, `portowner_*.go` |
| D6 | **Scroll horizontal Workspace** dibatasi di dalam `.tblwrap` (`min-width:0`, `overflow:hidden`) — panel & halaman tetap | `web/css/app.css` |

**Done — v0.13.0**

| # | Item | Bukti |
|---|---|---|
| D7 | **Matriks total baris per cell × ukuran** (`CellSizeRows`) — boleh campuran ukuran, diisi saat import & diedit setelah import; `Total Baris`/alokasi/kapasitas jadi turunan | `calc/calc.go`, `calc/rekap.go`, `U.cellSizeRowsEditor` |
| D8 | **KPI ber-satuan eksplisit** — `(Pallet)`, `(Hari)`, `(baris)`, `%`; kapasitas belum diketahui → `Tersedia`/`Okupansi`/`Estimasi Penuh` tampil `-` | `views/summary.js`, `app.css` |
| D9 | **Hardcode kapasitas dibuang** — seed profil default kosong, import tanpa profil nilai 0, inspect hanya menandai kanonik/non-standar | `store/store.go`, `store/params.go`, `handlers.go` |
| D10 | **Scope cell eksak** — kapasitas mengikuti matriks cell terpilih, bukan % global | `handlers.go` `summaryScope`, `calc/calc.go` `ScopeCells` |

**Done — v0.14.0**

| # | Item | Bukti |
|---|---|---|
| D11 | **Laporan Mutasi Stock Per Cell** (`#/report`) — blok per cell: baris data → Sub Total → blok KPI cell; Grand Total hanya jumlah baris; header kolom boleh wrap | `report.go` `renderReport`, `views/report.js` |
| D12 | **Cetak native dot-matrix** — Windows winspool RAW (DEVMODE kertas + portrait), Linux CUPS `lp -o media=`; tanpa printer → arahkan Export .xlsx; portrait terkunci; form feed + header kolom diulang tiap halaman | `print_windows.go`, `print_unix.go`, `handlers_report.go` |
| D13 | **Preset kertas × font** — Letter 8×11 / 8½×11 / A4 × 10/17/20 cpi (default 17); auto-fit preset `wide`(127)/`normal`(111)/`compact`(99)/`dua-baris`(70); garis tabel default mati + toggle | `report.go` `pickLayout` |
| D14 | **Eksplorasi Data** (`#/explorer`) — blok Filter collapsible, baris `[Kolom][Cara][nilai][×]` editable di tempat, semua baris AND, persist per arsip, `Reset semua` via modal y/n, Export .xlsx hasil filter | `views/explorer.js`, `filters.go` |
| D15 | **Tombol mata KPI** — satu tombol `👁 Tampilkan: n/total` di pojok kanan section Ringkasan; dropdown checkbox + Semua/Kosongkan; kartu KPI tetap bersih | `views/summary.js`, `ui.js` `U.checkDropdown` `btnText` |
| D16 | **Filter multi-kolom di API** — `?f=kolom|mode|nilai` berulang (mode teks & angka, token urutan bebas); dipakai tabel & export | `filters.go`, `handlers.go` `filterRows` |

**Done — v0.14.1**

| # | Item | Bukti |
|---|---|---|
| D17 | **Laporan 9 kolom** — kolom `Cell` dibuang dari baris data (hanya judul blok `CELL: xxx`); `numw 8`, `mW 3`, `lotW 7`, `itemW = total − 66`; preset `wide` 127 (item 61), `normal` 111 (item 45), `compact` 99→96 (item 30), `elite` 90 (item 24), `dua-baris` 70 (baris 1 item 59 + M 3 + Lot 6; baris 2 = 6 angka @10 = 65 rata kanan ke kolom 70) | `report.go` `reportLayouts` |
| D18 | **Margin rapat + cpi 12/13/15** — Letter 8×11 = 7,5", Letter 8½×11 = 8,0", A4 = 7,77"; cpi 10/12/13/15/17/20 (default 17); keterangan cpi di UI (cpi besar = huruf kecil/rapat/kolom banyak) | `report.go` `reportPapers`, `views/report.js` |
| D19 | **Header kolom halaman 1 + `Sub Total` sejajar** — `cur = title + hdr`; halaman dipisah `\f\n`; `subTotalLine` = `rowLine("Sub Total","","",sub)` | `report.go` `renderReport` |
| D20 | **Tombol Test print** — `GET /api/v1/report.test.txt` + `POST /api/v1/report/test-print` (2 baris sintetis + Sub Total + KPI + Grand Total, tanpa arsip); tanpa printer → 409 | `report.go` `buildTestBlocks`, `handlers_report.go` |
| D21 | **Guard y/n cetak** — modal konfirmasi (printer, kertas, cpi, garis, cell) sebelum `POST /report/print`; portrait terkunci hanya untuk cetak RAW | `views/report.js` `print` |
| D22 | **Force kill port** — `askKill` + `dialog_unix.go`/`dialog_windows.go` dihapus; langsung `terminate()`; `isSystemProcess` pindah ke `proc_windows.go` (session 0/SYSTEM/PID ≤ 4) & `proc_unix.go` (PID ≤ 4); `-no-window` tak mandek | `main.go` `bindAll`, `proc_*.go` |
| D23 | **Eksplorasi unfiltered → Apply** — buka = tabel tanpa filter; `S.filters` (draf, persist) vs `S.applied` (berlaku); tombol Apply · Tampilkan semua · Reset semua (y/n); klik sel → popover "Tambahkan sebagai filter" (contains/eq/empty) lalu Apply | `views/explorer.js` |
| D24 | **Export .pdf** — writer PDF minimal tanpa dependensi (Courier base-14), `fontSize = lebar cetak/(0,6×kolom)`, margin 0,05–1,5", font 4–24 pt (0 = auto), orientasi portrait/landscape, ukuran pt 576×792/612×792/595,3×841,9, footer nomor halaman; pratinjau modal + iframe `.pdf-prev` + kontrol Font/Margin/Orientasi (debounce 250 ms) + Unduh .pdf ber-konfirmasi | `report_pdf.go`, `views/report.js` |
| D25 | **Dua tombol XLSX** — `Export .xlsx` (sheet `LAPORAN` berhias) & `XLSX Plain` (sheet `DATA`, 13 kolom, header bold + freeze + autofilter); endpoint `/api/v1/report.plain.xlsx` | `exporter/report.go` `BuildReportPlain` |
| D26 | **Nama file `Mutasi_<cell>_<dd-mm-yy>[_plain].<ext>`** — satu helper untuk 4 endpoint; `sanitize()` diperkuat (`: * ? " < > |` dibuang, cap 48 char) + `filename*=` UTF-8; `dl=0` inline / `dl=1` attachment | `handlers_report.go` `reportFileName`, `setDownload` |

**Done — v0.14.2**

| # | Item | Bukti |
|---|---|---|
| D27 | **Opsi sheet XLSX** — dropdown `Sheet` (prefs `xlsx_sheet`) di depan kedua tombol XLSX: `Semua cell turun` (satu sheet) atau `1 cell = 1 sheet`; `exporter.BuildReport`/`BuildReportPlain` dapat flag `PerSheet`; `sheetName()` sanitize + cap 31 + dedupe case-insensitive; `LAPORAN` per-cell menambah sheet `TOTAL`; 0 blok/baris → fallback satu sheet | `exporter/report.go`, `handlers_report.go`, `views/report.js` |

**Done — v0.15.0**

| # | Item | Bukti |
|---|---|---|
| E1 | **Total baris per cell wajib** — matriks `CellSizeRows` per cell×ukuran; Σ ukuran tidak boleh melebihi `CellTotalRows`; server menolak total kosong/0 bila ada baris ukuran | `calc/rng.go` `ValidateCellSizeRows`, `handlers.go` |
| E2 | **Provenance RNG** — field RNG ditandai `RNGFields`; tombol topbar menghapus semua nilai RNG (`POST /rng/destroy-all`) + badge jumlah | `calc/rng.go`, `app.js`, `handlers.go` |
| E3 | **Preset + tombol tambah** — dropdown cepat dus/pallet & pallet/baris per field, tombol `−`/`+` clamp ≥ 0, memilih preset hanya menimpa field itu | `PRESETS`, `views/params.js`, `views/import.js` |
| E4 | **Profil per cell** (`CellProfiles`) menimpa nilai per ukuran untuk cell tersebut | `calc/rng.go` `ForCell` |
| E5 | **ESC/P2 condensed** untuk cetak RAW (SI/DC2) — huruf jalur printer lebih kecil tanpa mengubah teks, XLSX, atau PDF | `escp2.go` |
| E6 | **Hari periode diturunkan** dari rentang tanggal (inklusif) dan tidak diketik | `U.periodDays`, `views/import.js` |

**Done — v0.16.0**

| # | Item | Bukti |
|---|---|---|
| E7 | **Polish UI menyeluruh** — ritme vertikal, label field, tinggi tombol seragam, zebra tabel, KPI lebih rapat, `.preset-slot`, badge RNG | `web/css/app.css` |
| E8 | **Animasi dibatasi** — hormat `prefers-reduced-motion`, dilewati bila kartu > 8, tanpa reflow paksa | `router.js` `Router.animate` |
| E9 | **Fallback perangkat lemah** — `prefers-reduced-transparency` mematikan `backdrop-filter`; `scrollbar-gutter:stable` mencegah lompatan | `app.css` |

**Done — v0.16.1..v0.16.3**

| # | Item | Bukti |
|---|---|---|
| E10 | **Topbar `is not defined`** diperbaiki; hari periode tampil di sebelah periode akhir | `app.js`, `views/import.js` |
| E11 | **RNG baris mengisi total cell**; RNG per cell tersedia di form import | `views/import.js`, `U.cellSizeRowsEditor` |
| E12 | **Halaman Profil Parameter tidak error** — semua penulisan elemen dijaga (`if (el)`), `S.archiveSizes` diisi | `views/params.js` |
| E13 | **Total baris per cell diturunkan dari Σ ukuran** saat import + quick dropdown & profil per cell | `calc/rng.go` `NormalizeCellTotals`, `views/import.js` |

**Done — v0.16.4**

| # | Item | Bukti |
|---|---|---|
| E14 | **Snapshot "Parameter arsip" dihapus** dari UI; nilai lama diteruskan apa adanya | `views/params.js` |
| E15 | **Import dipisah tiga section** (nilai global, total baris cell×ukuran, parameter per cell) + quick dropdown & `−`/`+` | `views/import.js` |
| E16 | **S.Akhir tidak terpotong** — margin kanan 2 karakter; **Item Name di-wrap** ke baris lanjutan, angka tetap di baris pertama | `report.go` `reportRightMargin`, `rowLines` |

**Done — v0.16.5**

| # | Item | Bukti |
|---|---|---|
| E17 | **Eksplorasi Data OR** — dropdown `Cocokkan` (salah satu OR / semua AND) + tombol `Tambah contains`; `?logic=or` ditangani `applyFiltersAny` | `views/explorer.js`, `filters.go`, `handlers.go` |
| E18 | **Profil Parameter dua tab** — *Template Parameter* (inject saat import) & *Edit Parameter* (arsip tersimpan); tab aktif diingat per arsip | `views/params.js` |
| E19 | **Parameter nilai global dihapus dari UI** — sumber nilai hanya dus/pallet + pallet/baris per cell dan matriks cell×ukuran | `views/params.js`, `views/import.js` |
| E20 | **Laporan memakai seluruh lebar kertas** — sisa `inch×cpi − total` dialihkan ke Item Name (20 cpi Letter 8×11: 59 → 82 karakter); `lineW()`/`itemW()` ikut lebar efektif | `report.go` `reportLayout.extra` |
| E21 | **cpi 18 & 24** pada dropdown font, `validCPI`, dan catatan pitch | `report.go`, `views/report.js` |
| E22 | **Tombol mata KPI kembali** — `wireHeaders()` dipanggil setelah `sectionPicker` yang mengosongkan `.right` | `views/summary.js` |
| E23 | **Label arsip = rentang tanggal** `period_start – period_end` di topbar, dropdown section, dan `Z.archiveSelect`; dropdown 400px | `app.js` |

**Done — v0.17.1**

| # | Item | Bukti |
|---|---|---|
| E27 | **Editor parameter terpadu — satu section** di halaman Parameter (template), editor Arsip, dan Import: satu tabel per cell memuat Total baris per ukuran + dus/pallet + pallet/baris (preset cepat, tombol `−`/`+`, lock per cell, RNG baris+parameter) | `ui.js` `U.cellParamsEditor` |
| E28 | **"Profil terpilih belum punya parameter" tidak memblokir** — `paramsFromProfile()` membaca `profil.CellProfiles[cell]` (bukan nilai global yang sudah dihapus); profil tanpa nilai untuk cell tetap bisa diisi manual | `arsip-params.js`, `views/params.js`, `views/import.js` |
| E29 | **Import bisa menyimpan parameter sebagai profil baru** — profil dibuat dulu (POST /param-profiles), id-nya dikirim sebagai `profile_id` import | `views/import.js` |
| E30 | **Tombol KPI ikon mata saja** — tanpa label/counter; keterangan di tooltip (`iconOnly`) | `views/summary.js`, `ui.js` |

**Done — v0.17.0**

| # | Item | Bukti |
|---|---|---|
| E24 | **Editor parameter arsip di halaman Arsip** — tombol `Parameter` per baris arsip membuka modul `web/js/arsip-params.js`: matriks total baris per cell × ukuran (lock per baris, RNG, hapus), parameter per cell (terapkan profil ke satu/semua cell, RNG, hapus override), provenance profil sumber; simpan `PUT /archives/{id}/params`; field terisi dari snapshot arsip | `views/archives.js`, `arsip-params.js` |
| E25 | **Halaman Parameter CRUD-only** — tab "Edit Parameter" beserta kode editor arsip dihapus; prefs key `tab` tidak dipakai; tersisa CRUD profil + matriks template + parameter per cell (template) + struktur 32 kolom | `views/params.js` |
| E26 | **Arsip terkunci menolak PUT params** — `403 arsip terkunci — buka kunci dulu`, konsisten seleksi cell & delete; editor menampilkan badge 🔒 | `handlers.go`, `params_api_test.go` |

**Todo**

| # | Item | Catatan |
|---|---|---|
| T1 | CRUD folder manual | `POST/PATCH /api/v1/archives` |
| T2 | Paging/sort server-side | `?page=&sort=&dir=` |
| T3 | PWA/Android | fase 2 |
| T4 | Tanda tangan build | minisign/SBOM |
| T5 | `/partials/*` → 404 eksplisit | sisa rute lama |
| T6 | Filter baris per tanggal | menunggu layout v2 |
| T7 | Rumus fungsi eksotis (DGET/array) | tampil apa adanya |
| T8 | Ikon exe via resource .syso (windres) | kini runtime `LoadImageW` |

### 1.6 Riwayat revisi & aturan perubahan {#s1-6}

Setiap perubahan wajib memperbarui tiga hal:

1. **PRD** — naik versi (`prd/vX.Y.Z/`); versi lama tidak dihapus.
2. **README** — bila menyentuh fitur, struktur repo, cara build, atau badge.
3. **CHANGELOG.md** — entri di `[Unreleased]`, dipindah saat rilis.

Klasifikasi: bug/hotfix → patch; fitur → minor; perubahan breaking → minor +
catatan migrasi. Tiap milestone selesai → commit, push, dan (bila rilis) tag +
GitHub Release.

---

## 2 Ringkasan Produk {#s2}

> Ringkasan: apa yang ZIGMA lakukan, masalah yang dihapus, dan nilai utamanya.

### 2.1 Nama & akronim {#s2-1}

```
Z  Zona
I  Inventori
G  Gudang
M  Mutasi
A  Analitik
```

Nama diambil dari motif keramik di dalam Excel (`K ZIGMA CREAM`, `K ZIGMA GREY`).
Binary: `zigma-go`. Modul: `github.com/ragiljarvis-max/zigma-go`.

### 2.2 Masalah {#s2-2}

- Laporan dibuat manual di Excel: 377 formula, range baris hardcoded per ukuran.
- Konstanta tempelan (`54`, `41`, `164`, `31`) tidak ikut berubah saat data berubah.
- Data ERP kotor: baris `Total` ikut terhitung, ada baris tidak konsisten, duplikat.
- Tidak ada audit: siapa mengubah parameter, kapan, dari file apa.
- Tidak ada cara cepat menyaring satu cell atau menilai okupansi gudang.

### 2.3 Solusi {#s2-3}

Operator meng-import satu file ekspor ERP. Aplikasi membaca sheet `BEFORE`,
membersihkan data, menghitung mutasi dan `Total P`, menampilkan ringkasan
kapasitas/okupansi, lalu mengekspor `AFTER` dengan formula hidup.

### 2.4 Nilai unik {#s2-4}

- **Satu sumber angka** untuk setiap perhitungan; tanpa konstanta tempelan.
- **Export formula hidup** (bukan angka ketikan) mengikuti `AFTER`.
- **Offline & portable** — satu binary, tanpa cloud, tanpa CDN.
- **Audit & kualitas data** bawaan: baris bermasalah ditandai, bukan disembunyikan.
- **12 preset tema**, satu sumber untuk aplikasi dan dokumen PRD.

### 2.5 Tagline {#s2-5}

> Import `BEFORE`, jadi `AFTER`.

---

## 3 Latar & Bukti {#s3}

> Ringkasan: fakta yang dihitung ulang dari fixture; dasar semua aturan.

### 3.1 Fixture & sumber {#s3-1}

| Item | Nilai |
|---|---|
| File | `excel/mutasi.xls` (jangan diubah/dinamai ulang) |
| Format | OLE2 / BIFF8 (`.xls` lama), code page 1252 |
| Sheet sumber | `BEFORE` |
| Kolom | 32 |
| Baris data | 1.643 (+ 1 baris `Total` yang dibuang) |
| Cell | 13 (FG21…FG37) |
| Item unik | 678 (317 varian motif) |
| Periode | 1–17 Oktober 2026 |

Aplikasi menemukan data lewat **nama sheet `BEFORE`**, bukan nama file. Format
dideteksi dari magic bytes (`D0 CF 11 E0` = OLE2, `PK` = ZIP).

### 3.2 Struktur workbook {#s3-2}

| Sheet | Peran |
|---|---|
| `BEFORE` | Ekspor mentah stok/mutasi seluruh cell — **input** |
| `PERHITUNGAN` | **Penjelasan** pemetaan kolom + asal 8 KPI + blok rata-rata 161–168 (bukan target uji) |
| `AFTER` | **Target output wajib** (A1:J160) — dibandingkan nilai-per-nilai |

Alur: `BEFORE` → petakan kolom → hitung `Total P` → ringkasan → `AFTER`.
Import `BEFORE` **harus menghasilkan `AFTER` identik**: 150 baris × 10 kolom +
blok 8 KPI (baris 153–160). `PERHITUNGAN` dipakai manusia sebagai gambaran,
bukan acuan aplikasi. Blok rata-rata `161–168` hanya ada di `PERHITUNGAN`; aplikasi
menghitungnya untuk mengisi KPI `Rata-Rata HP`/`Rata-Rata Pengambilan`.

### 3.3 Angka kunci fixture {#s3-3}

Seluruh file: Σ `Saldo Akhir` data = **2.159.240**; baris `Total` menulis
2.159.154 (beda 86 karena satu baris bug ERP). Cell `PKF-FG21`: 150 baris,
Σ `Saldo Akhir` **269.453** dus, Σ `Total P` **2.279** pallet. Angka lengkap di
`testdata/golden.json`.

### 3.4 Masalah Excel lama {#s3-4}

1. `IF(0,0,...)` — kondisi selalu salah, sisa saklar lama.
2. `ABS(J163:J167)` — rentang, bergantung implicit intersection.
3. `L167` memakai divisor salah (`132` untuk 30X60, seharusnya `96`).
4. Konstanta tempelan `C155`, `C156`, `C160`, `F157` bukan formula.
5. Range baris hardcoded per ukuran → basi begitu urutan berubah.
6. `Total P` membulatkan per baris → jumlah pallet sedikit melebihi kapasitas riil.

### 3.5 Pelajaran yang diadopsi {#s3-5}

- Kelompokkan per **nilai ukuran**, bukan posisi baris.
- Hitung semua indikator dari data + parameter; tanpa angka tempelan.
- Tandai baris yang identitas saldonya tidak cocok; jangan diam.
- Export harus berisi formula, bukan nilai mati.

---

## 4 Persona & Alur Kerja {#s4}

> Ringkasan: siapa memakai, untuk apa, dan alur utama/alternatifnya.

### 4.1 Operator gudang {#s4-1}

Meng-import file harian/mingguan, memeriksa laporan kualitas, menyaring
cell/ukuran, dan mengirimkan hasil `AFTER`. Butuh cepat, jelas, sedikit klik.

### 4.2 Admin / atasan {#s4-2}

Membaca rekap per cell/ukuran/merek: okupansi, kapasitas tersisa, estimasi penuh,
dan tren pengambilan. Butuh ringkasan yang bisa dicetak/diekspor.

### 4.3 Alur utama {#s4-3}

1. Buka aplikasi → halaman kosong menyediakan dropzone import.
2. Pilih file, isi periode (manual), konfirmasi.
3. Aplikasi memparse, memvalidasi, menampilkan ringkasan + peringatan kualitas.
4. Operator menyaring cell/ukuran, memeriksa drawer detail, memperbaiki parameter.
5. Export CSV/XLSX; hasil mengikuti layout `AFTER`.

### 4.4 Alur import ulang {#s4-4}

Import file baru dengan periode sama → tawaran **replace** (data periode itu
diganti) atau **append** (periode baru). Riwayat import tidak dihapus.

### 4.5 Alur koreksi & audit {#s4-5}

Setiap perubahan parameter tercatat di `audit_log` (siapa/apa/kapan/nilai
lama/baru). Hitung ulang otomatis; ringkasan dan export selalu sinkron.

---

## 5 Scope {#s5}

> Ringkasan: apa yang dikerjakan v1, apa yang tidak, dan mengapa.

### 5.1 In scope v1 {#s5-1}

Windows portable + Linux statis (glibc-free), offline, import `.xls`/`.xlsx`
(nama file bebas), kalkulasi, tabel + filter, ringkasan, kualitas data, parameter,
export CSV/XLSX berformat, audit, autosave, **archive tree** (folder + arsip,
lock/unlock, duplikat, soft delete), **backup/restore `.zgb`**, **multi-cell +
seleksi cell (hitung & export)**, **grafik ECharts (user pilih jenis)**,
**workspace BEFORE+AFTER (PERHITUNGAN opsional)**, **laporan mutasi stock per
cell (dot-matrix, cetak native)**, **eksplorasi data (filter multi-baris)**,
**tombol mata KPI**, 12 tema, motion system, PRD ID/EN + HTML.

### 5.2 Out of scope {#s5-2}

- Deployment server/domain, reverse proxy, TLS.
- Multi-user, login, peran, multi-tenant.
- Integrasi ERP (Vue) — lihat Lampiran F (informational).
- Aplikasi Android native (fase terpisah).
- Edit data `BEFORE` di dalam aplikasi (hanya baca + parameter).

### 5.3 Non-goals {#s5-3}

ZIGMA bukan ERP, bukan pengganti Excel untuk mengedit, bukan alat kolaborasi
real-time, bukan penyimpanan cloud. Ia satu langkah kerja: import → hitung → ekspor.

### 5.4 Platform {#s5-4}

| Platform | Artefak | Catatan |
|---|---|---|
| Linux amd64 | `zigma-go_V<v>_linux-amd64` | statis, bebas glibc, jalan di Ubuntu 20.04 |
| Windows amd64 | `zigma-go_V<v>_portable.exe` | `-H=windowsgui`, tanpa jendela cmd |

Window desktop memakai Chrome/Edge `--app`; fallback browser default.

### 5.5 Fase / roadmap {#s5-5}

Fase 1 desktop (v1) → fase 2 Android (PWA/WebView/native) → fase 3 server & ERP
(hanya bila ada permintaan resmi). Grafik tren (`ECharts`) ditunda ke v1.1.

---

## 6 Functional Requirements {#s6}

> Ringkasan: kebutuhan fungsional dengan ID, prioritas, acceptance.
> Prioritas: P0 wajib v1, P1 setelah core, P2 backlog.

### 6.1 Import {#s6-1}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-101 | Import manual via UI/dropzone dan flag `-import` | P0 | Tidak ada import otomatis saat start |
| FR-102 | Dukung `.xls` OLE2/BIFF8 dan `.xlsx` ZIP | P0 | Kedua format hasil identik |
| FR-103 | Deteksi format dari magic bytes, bukan ekstensi | P0 | File salah ekstensi tetap benar |
| FR-104 | Temukan data via sheet `BEFORE`; bila tak ada, pindai semua sheet | P0 | Nama file & sheet bebas |
| FR-105 | Buang baris `Total`/kosong | P0 | 1.643 baris data dari fixture |
| FR-106 | Periode diisi manual, disimpan sebagai metadata | P0 | Tampil di ringkasan & export |
| FR-107 | Hash file (SHA-256) + waktu import | P1 | Tersimpan di `archives` |
| FR-108 | Mode replace/append saat periode sama | P1 | Data tidak ganda |
| FR-109 | Pesan bila sheet `BEFORE` tidak ada; sebut sheet tersedia | P0 | Pesan jelas |
| FR-110 | Laporkan baris dengan jumlah kolom ≠ 32 | P1 | Masuk laporan kualitas |
| FR-111 | Nama file/folder bebas (hasil unduhan ERP acak) | P0 | Import sukses tanpa melihat nama |
| FR-112 | Deteksi struktur: jumlah kolom 32 + urutan kolom kunci benar | P0 | Layout benar diterima |
| FR-113 | Registry layout: `v1` = 32 kolom sekarang; `v2` menyusul tanpa ubah inti | P0 | `layout_version` tersimpan |
| FR-114 | Tolak layout tak dikenal + tampilkan diff (hilang/ekstra/urutan) dan daftar sheet | P0 | Pesan menuntun |
| FR-115 | Peta kolom manual (fallback) untuk file menyimpang | P2 | Bisa dipetakan |
| FR-116 | **Template parameter** dipilih di form import; matriks `CellSizeRows` + `CellTotalRows` + `CellProfiles` terisi dari template | P0 | Matriks terisi tanpa ketik ulang |
| FR-117 | Section import dipisah: **Total baris per cell × ukuran** dan **Parameter per cell** (tanpa tabel nilai global) | P0 | Dua section terpisah |
| FR-118 | Tiap field dus/pallet & pallet/baris punya dropdown preset + tombol `−`/`+` (clamp ≥ 0) | P1 | Input cepat tanpa salah ketik |
| FR-119 | Hari periode diturunkan dari rentang tanggal (inklusif), input read-only | P0 | 17 hari untuk 2026-10-12..2026-10-28 |

### 6.2 Kalkulasi {#s6-2}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-201 | Identitas saldo penuh (semua kolom bertanda) | P0 | 1.642/1.643 cocok; baris 71 ditandai |
| FR-202 | `Total P = ceil(Saldo Akhir / isi pallet)` | P0 | Σ 2.279 pallet untuk FG21 |
| FR-203 | Normalisasi ukuran (`30.00X30.00`→`30X30`) | P0 | 5 ukuran kanonik |
| FR-204 | Derivasi merek dari kode/kolom `M` (`A`/`P`) | P1 | Rekap per merek |
| FR-205 | Tampilkan juga saldo/isi tanpa pembulatan | P1 | Info di drawer |
| FR-206 | Rata-rata per periode dan per hari | P0 | Tidak meniru ambigu Excel |
| FR-207 | Total P = 0 untuk saldo ≤ 0 | P0 | Tidak ada pallet negatif |
| FR-208 | Tandai ukuran tak dikenal, jangan hasilkan 0 senyap | P0 | Error jelas |

### 6.3 Tabel & pencarian {#s6-3}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-301 | Filter per kolom (termasuk `!=`, rentang) | P0 | Hasil & agregat ikut filter |
| FR-302 | Sort multi-kolom (Shift+klik) | P1 | Urutan tetap setelah reload |
| FR-303 | Pencarian omni wildcard `*` (mis. `*GREY*40.00X40*`) | P0 | Cocok lintas kolom |
| FR-304 | Paging/segmented agar DOM ringan di 1.643 baris | P0 | Tetap responsif |
| FR-305 | Chips filter aktif, dilepas satu per satu | P1 | State jelas |
| FR-306 | Drawer detail baris + nomor baris sumber | P0 | Audit balik ke file |
| FR-307 | Copy sel/baris sebagai TSV | P1 | Paste ke Excel rapi |
| FR-308 | Navigasi keyboard tabel | P1 | Panah + Enter |
| FR-309 | Highlight hasil pencarian | P2 | Mark di hasil |

### 6.4 Ringkasan & KPI {#s6-4}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-401 | KPI: terisi, kapasitas, tersedia, estimasi penuh, okupansi | P0 | Sesuai angka emas |
| FR-402 | Rekap per ukuran (pallet, dus, share, alokasi baris) | P0 | Sesuai `golden.json` |
| FR-403 | Rekap per merek (A/P) | P1 | Tabel terpisah |
| FR-404 | KPI mengikuti filter tabel | P0 | Konsisten |
| FR-405 | Ambang okupansi konfigurabel + strip peringatan | P2 | Warna + teks |
| FR-406 | What-if slider (rata2 HP / pengambilan) | P2 | Estimasi real-time |
| FR-408 | Satu tombol mata `👁 Tampilkan: n/total` di pojok kanan section Ringkasan; isi dropdown = checkbox per KPI + `Semua`/`Kosongkan`; persist per arsip | P0 | Kartu KPI tetap bersih tanpa mata per kartu |

### 6.5 Kualitas data {#s6-5}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-501 | Daftar baris identitas saldo tidak cocok + selisih | P0 | Baris 71 tampil |
| FR-502 | Deteksi duplikat `Item+Lot` (dalam & lintas cell) | P1 | Peringatan |
| FR-503 | Peringatan saldo hasil hitungan negatif | P1 | Ditandai |
| FR-504 | Ringkasan dampak: "N baris beda, total selisih X dus" | P0 | Satu kalimat |
| FR-505 | Export laporan kualitas (CSV) | P1 | Dilampirkan ke laporan |
| FR-506 | Tombol "hanya tampilkan yang beda" | P1 | Filter cepat |

### 6.6 Parameter {#s6-6}

Parameter bersifat **per cell** dan **per arsip**; tidak ada lagi nilai global
yang berlaku untuk semua cell. Nilai efektif satu cell = `CellProfiles[cell]`
(dus/pallet & pallet/baris per ukuran); cell tanpa entri dihitung kapasitas 0
sampai diisi. Parameter **nancap di arsip**: setelah arsip diimport, snapshot
parameternya tersimpan dan diedit langsung dari halaman **Arsip** (tombol
**Parameter** per baris → modul `arsip-params.js`). Halaman **Parameter**
adalah CRUD template/profil saja: buat, muat, update, clone, rename, hapus.
Editor parameter **terpadu satu section** (`U.cellParamsEditor`): satu tabel
per cell memuat Total baris per ukuran + dus/pallet + pallet/baris dalam satu
tempat; menerapkan profil membaca `CellProfiles[cell]` dari profil — profil
tanpa nilai untuk cell tidak memblokir (field dibiarkan kosong untuk diisi).

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-601 | Snapshot parameter per arsip (`archives.params_snapshot`) | P0 | Dua arsip dapat berbeda nilai |
| FR-602 | Edit parameter arsip via UI dari halaman **Arsip** (tombol Parameter per baris, editor `arsip-params.js`); audit mencatat `archive:<id>` | P0 | Field terisi dari snapshot arsip |
| FR-603 | **Profil (template) parameter**: simpan, update, muat, clone, rename, hapus | P0 | Semua aksi tersedia |
| FR-604 | Timestamp profil (`created_at`, `updated_at`) ditampilkan | P1 | Terlihat di daftar |
| FR-605 | Arsip baru memakai template terpilih; matriks cell×ukuran & parameter per cell terisi dari template | P0 | Nilai terpakai saat import |
| FR-606 | Profil dihapus → arsip tetap valid (snapshot) + indikator **Profile Terhapus** | P0 | Arsip tidak error |
| FR-607 | Duplicate/restore/backup menyalin snapshot parameter | P0 | Nilai identik |
| FR-608 | Validasi pembagian nol, Σ alokasi, total baris per cell, dan nilai negatif | P0 | Tidak crash, ada peringatan |
| FR-609 | **Halaman Parameter CRUD-only** — tanpa tab editor arsip; editor parameter arsip hidup di halaman Arsip (`ArsipParams.open`) | P0 | Tab "Edit Parameter" tidak ada lagi |
| FR-615 | **Editor terpadu satu section** (`U.cellParamsEditor`): satu tabel per cell = Total baris per ukuran + dus/pallet + pallet/baris; preset cepat + tombol `−`/`+`; lock per cell; RNG cell/semua (baris + parameter); dipakai di Parameter (template), editor Arsip, dan Import | P0 | Tidak ada lagi dua section terpisah |
| FR-616 | **Menerapkan profil ke cell membaca `CellProfiles[cell]` profil**; profil tanpa nilai untuk cell TIDAK ditolak — field kosong untuk diisi; toast informatif saja | P0 | "Terapkan profil" selalu berhasil membuka cell |
| FR-617 | **Import: simpan parameter sebagai profil baru** — centang + nama → `POST /param-profiles` sebelum import, id jadi `profile_id` import (snapshot + provenance terisi) | P1 | Profil baru muncul di daftar profil |
| FR-618 | **Tombol KPI ikon mata saja** (tanpa label/counter, tooltip boleh) | P1 | Header Ringkasan hanya ikon |
| FR-610 | **Nilai global dihapus dari UI** — tidak ada tabel dus/pallet & pallet/baris per ukuran yang berlaku ke semua cell | P0 | Tidak ada input global |
| FR-611 | `CellProfiles[cell]` menimpa nilai per ukuran untuk cell tersebut; kosong = cell belum diisi | P0 | `ForCell` dipakai kalkulasi |
| FR-612 | Validasi server: Σ baris ukuran ≤ `CellTotalRows`, nilai tidak negatif, nama cell wajib | P0 | Simpan ditolak dengan pesan |
| FR-613 | Provenance RNG: field hasil acak ditandai, bisa dihapus massal dari topbar | P1 | Badge jumlah RNG akurat |
| FR-614 | **Arsip terkunci menolak `PUT /archives/{id}/params`** dengan `403 arsip terkunci — buka kunci dulu`; editor menampilkan badge 🔒 | P0 | Snapshot tidak berubah saat terkunci |

### 6.7 Export {#s6-7}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-701 | CSV mengikuti layout `AFTER` | P0 | Header & urutan kolom benar |
| FR-702 | XLSX dengan formula hidup (`ROUNDUP`, `SUMIF`, `AVERAGEIF`) | P0 | Formula terlihat di Excel |
| FR-703 | `fullCalcOnLoad` + mode "formula"/"nilai" | P0 | Bisa dipilih |
| FR-704 | Metadata: cell, periode, waktu generate, versi | P1 | Baris atas `AFTER` |
| FR-705 | Validasi baca-ulang hasil export sebelum simpan | P0 | Angka sama |
| FR-706 | Nama file berperiode `AFTER_FG21_2026-10-01_2026-10-17.xlsx` | P1 | Pola konsisten |
| FR-707 | Export semua cell sekaligus (zip) | P2 | Arsip bulanan |
| FR-708 | Cetak/PDF ringkasan via `@media print` | P2 | Layout bersih |
| FR-709 | XLSX berformat: sheet `BEFORE`/`AFTER`/`PARAMETER`/`RINGKASAN`/`KUALITAS` | P0 | 5 sheet tersedia |
| FR-711 | Export **wajib** menyertakan `BEFORE` (data mentah sumber) | P0 | Sheet `BEFORE` ada, 26 kolom |
| FR-710 | Coloring: header, border, banded rows, angka negatif merah, mismatch disorot | P0 | Tampilan mirip `AFTER` |
| FR-711 | Interaktif: freeze panes, autofilter/table, dropdown data validation, conditional formatting, hyperlink, komentar sel formula, proteksi sheet dengan sel parameter dibuka | P0 | Berfungsi di Excel/WPS |
| FR-712 | Defined names menunjuk blok `PARAMETER` untuk `SUMIF`/`AVERAGEIF`/`ROUNDUP` | P0 | Formula hidup & sinkron |
| FR-713 | Baris total di bawah + rekap per ukuran di sheet `RINGKASAN` | P1 | Angka konsisten |
| FR-714 | Export `per-cell sheet`: satu sheet `AFTER_<CELL>` per cell terpilih | P0 | Angka sama dengan `combined` |
| FR-715 | Export folder (zip): XLSX per arsip anak + `MANIFEST.txt` (sha256) | P1 | Zip valid |

### 6.8 API {#s6-8}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-801 | Semua aksi UI punya endpoint JSON `/api/v1/*` | P0 | UI bisa dipisah |
| FR-802 | SPA mengonsumsi endpoint JSON `/api/v1` | P0 | Tanpa render manual per kejadian |
| FR-803 | Versioned, kode error konsisten | P0 | §11 |
| FR-804 | Auth slot kosong (desktop = no-auth) | P1 | Middleware pluggable |

### 6.9 Port & lifecycle {#s6-9}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-901 | Default port `40111`, flag `-port`, wajib 5 digit (10000–65535) | P0 | Port ilegal ditolak |
| FR-902 | Reuse instance ZIGMA sehat (`/healthz` token cocok) | P0 | Proses kedua buka window lama lalu keluar |
| FR-903 | Bunuh proses ZIGMA basi: PID + path executable + start time | P0 | Proses lain tidak pernah dibunuh |
| FR-904 | Bila port dipakai proses lain: sebut nama+PID lalu **hentikan paksa** — SIGTERM → tunggu 3 s → SIGKILL (Unix) / `taskkill /T /F` (Windows); **tanpa dialog & tanpa prompt**; proses sistem (PID ≤ 4, session 0 / SYSTEM / LocalService / NetworkService) tidak pernah dimatikan; `-no-window` tak mandek | P0 | Port tidak pernah pindah; proses sistem aman |
| FR-905 | `data/zigma.port` + `data/zigma.lock` (flock) | P1 | Reuse & audit |
| FR-906 | Bind default `127.0.0.1`; `-host` eksplisit | P0 | Tidak bind 0.0.0.0 tanpa flag |

### 6.10 Tema {#s6-10}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1001 | Picker 12 preset, keyboard, persist (KV) | P0 | Sesuai §13 |
| FR-1002 | Deep link `?theme=<slug>` + boot script anti-flash | P0 | Tidak flash |
| FR-1003 | Satu sumber `theme/` untuk PRD dan aplikasi | P0 | Tidak ada duplikasi manual |
| FR-1004 | `Paper` dipaksa saat cetak, tidak di picker | P0 | Print bersih |
| FR-1005 | Theme Gallery di PRD (Lampiran E) | P1 | 12 kartu live |

### 6.11 Motion {#s6-11}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1101 | Katalog 12 animasi sesuai §14 | P1 | Berfungsi & halus |
| FR-1102 | Count-up KPI (rAF), format `id-ID` | P2 | Angka akhir tetap benar |
| FR-1103 | View transition SPA (transisi view) jaga fokus/scroll | P1 | Fokus tidak hilang |
| FR-1104 | View Transitions untuk tema/halaman, fallback crossfade | P2 | Tidak ada lompatan |

### 6.12 Keamanan HTTP lokal {#s6-12}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1201 | Cek header `Host` (anti DNS rebinding) | P0 | Host asing ditolak |
| FR-1202 | Token sesi untuk `POST/PUT/DELETE` | P0 | Mutasi tanpa token ditolak |
| FR-1203 | Tolak `Origin` asing | P0 | 403 |
| FR-1204 | Batas ukuran body request | P0 | 413 bila lebih |

### 6.13 Batas import {#s6-13}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1301 | Batas ukuran file (mis. 64 MB) & jumlah baris (mis. 200.000) | P0 | Ditolak dengan pesan |
| FR-1302 | Proteksi zip bomb `.xlsx` (rasio dekompresi) | P0 | Ditolak |
| FR-1303 | Sanitasi CSV injection (`=`, `+`, `-`, `@`) saat export | P0 | Prefix `'` |

### 6.14 Error & pesan {#s6-14}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1401 | Bahasa Indonesia, menyebut file & langkah berikutnya | P0 | Tidak ada pesan mentah |
| FR-1402 | Kode error stabil untuk API | P0 | §11.6 |
| FR-1403 | Tidak membocorkan path internal di UI | P1 | Aman |

### 6.15 Autosave & audit {#s6-15}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1501 | Hasil hitung + parameter tersimpan; buka lagi tanpa import ulang | P0 | Data tampil |
| FR-1502 | Audit log edit parameter (siapa/apa/kapan/lama/baru) | P1 | Tabel `audit_log` |
| FR-1503 | Backup DB sebelum migrasi/import besar | P1 | File backup ada |

### 6.16 Archive tree {#s6-16}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1601 | Pohon arsip hybrid: grup otomatis `YYYY/MM` + folder manual | P0 | Tampil di panel arsip |
| FR-1602 | Dua jenis node: `folder` (auto/manual) dan `archive` | P0 | Struktur jelas |
| FR-1603 | Buat, rename, pindah node (`parent_id`) | P0 | Perubahan tersimpan |
| FR-1604 | Lock arsip/folder; folder mewarisi ke anak | P0 | Anak ikut terkunci |
| FR-1605 | Unlock butuh konfirmasi + tercatat audit | P0 | Riwayat ada |
| FR-1606 | Duplikat = deep copy baris + snapshot parameter; hasil unlocked | P0 | Duplikat independen |
| FR-1607 | Soft delete ke Sampah | P0 | Masuk Sampah |
| FR-1608 | Restore dari Sampah; hard delete terpisah | P0 | Bisa dikembalikan |
| FR-1609 | Locked tidak bisa diubah/dihapus/dipindah | P0 | Ditolak dengan pesan |
| FR-1610 | Cell disimpan sebagai field + filter, bukan folder | P0 | Tidak ada folder per cell |
| FR-1611 | Arsip baru otomatis masuk grup `YYYY/MM` dari periode | P0 | Penempatan otomatis |
| FR-1612 | Pencarian/filter arsip (nama, periode, cell, hash) | P1 | Hasil akurat |
| FR-1613 | Semua operasi arsip tercatat di `audit_log` | P1 | Riwayat lengkap |

### 6.17 Backup & restore {#s6-17}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-1901 | Export laporan `.xlsx` berformat (per arsip/folder) | P0 | Sesuai §6.7 |
| FR-1902 | Backup arsip/folder `.zgb` (zip: `archive.json` + `rows.csv` + sha256) | P0 | File terbentuk |
| FR-1903 | Backup DB penuh + manifest (versi skema, waktu) | P0 | Tersimpan di `backups/` |
| FR-1904 | Restore dari `.zgb`; konflik → rename/skip/overwrite | P0 | Pilihan dihormati |
| FR-1905 | Restore DB penuh butuh restart + safety backup dulu | P0 | Aman |
| FR-1906 | Verifikasi sha256 saat restore; checksum rusak ditolak | P0 | Ditolak |
| FR-1907 | Arsip terkunci boleh di-export/backup (read-only) | P0 | Berhasil |
| FR-1908 | Audit semua operasi backup/restore | P1 | Riwayat ada |

### 6.18 Multi-cell analytics {#s6-18}

Nama Cell (kolom `C` `BEFORE`) adalah dimensi kelas satu. Fixture hanya berisi satu
cell (`PKF-FG21`); import nyata akan membawa banyak cell dan harus difilter,
digrafikkan, dan dikelompokkan.

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2001 | Filter cell multi-select (checkbox, cari, pilih semua/kosongkan/balik) | P0 | Tabel & agregat ikut filter |
| FR-2002 | Group-by `Cell | Ukuran | Merek | Unit` dengan subtotal | P0 | Subtotal == Σ baris |
| FR-2003 | Baris grup collapsible | P1 | Rapi di 13+ cell |
| FR-2004 | Rekap per cell (pallet, dus, baris, share) | P0 | Sesuai data |
| FR-2005 | Matriks cell × ukuran (pallet/dus/share) | P0 | Total konsisten |
| FR-2006 | Daftar cell + jumlah baris + penanda "cell baru" | P0 | Cell baru diterima |
| FR-2007 | Normalisasi `PKF-FG21` → unit `PKF`, cell `FG21` | P1 | Group-by unit benar |
| FR-2008 | Master `cells` mengisi dropdown (bukan whitelist penolak) | P0 | Cell tak dikenal tetap masuk |

### 6.19 Seleksi cell (hitung & export) {#s6-19}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2010 | Seleksi cell persisten per arsip (`cell_selection`) | P0 | Tersimpan |
| FR-2011 | Default: bila kosong → **semua cell** ikut dihitung | P0 | Perilaku default benar |
| FR-2012 | Cell terlewat dikeluarkan dari KPI/rekap/okupansi/estimasi/export | P0 | Server hitung ulang |
| FR-2013 | Seleksi berbeda dari filter tampilan (dua lapis) | P0 | Tidak saling mengganggu |
| FR-2014 | Arsip terkunci → seleksi beku sampai unlock | P0 | Ditolak saat locked |
| FR-2015 | Perubahan seleksi tercatat di audit | P1 | Riwayat ada |

### 6.20 Grafik (Apache ECharts) {#s6-20}

Semua grafik memakai **Apache ECharts** (vendored, lazy-load). Switcher tipe
(dropdown + thumbnail SVG statis) dengan **13 jenis**. Grafik reaktif (mengikuti
filter + seleksi + what-if + tema) dan diexport lengkap dengan angkanya.

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2101 | 13 jenis: bar, grouped bar, stacked bar, line, area, stepped, scatter, pie/donut, radar, heatmap, treemap, funnel, gauge | P0 | Dapat dipilih |
| FR-2102 | Switcher dropdown + **thumbnail SVG statis**; semua tipe boleh dipilih | P0 | Ganti tipe < 300 ms |
| FR-2103 | Reaktif: `setOption` diff + `universalTransition`; ikut filter/seleksi/what-if | P0 | Sinkron dengan tabel |
| FR-2104 | Persist tipe **per-arsip** (`zigma-chart-type:<id>`) | P0 | Pulih setelah reload |
| FR-2105 | Warna dari token tema (12 preset); ikut ganti tema | P0 | Ikut ganti |
| FR-2106 | Legend, tooltip, sumbu berlabel + satuan | P0 | Informatif |
| FR-2107 | Tabel data fallback + `aria-label` + fokus keyboard | P0 | A11y lolos |
| FR-2108 | `ResizeObserver` + `dispose()` saat view dilepas (anti bocor) | P0 | Tidak bocor |
| FR-2109 | Heatmap cell × ukuran (`group=cell&by=size`) | P0 | Benar |
| FR-2110 | Tren lintas periode (`scope=trend`) | P0 | Butuh ≥2 arsip |
| FR-2111 | What-if slider avgHP/pengambilan | P1 | Tidak mengubah data |
| FR-2112 | Export **PNG** | P0 | File benar |
| FR-2113 | Export **PNG + tabel angka + metadata** | P0 | Angka benar |
| FR-2114 | Export **SVG** (renderer SVG) | P1 | File benar |
| FR-2115 | Export **CSV** angka | P0 | Angka benar |
| FR-2116 | Export **XLSX** angka via endpoint Go `/api/v1/export.chart.xlsx` | P0 | File benar |
| FR-2117 | `prefers-reduced-motion` → animasi mati | P0 | Instan |

### 6.21 Workspace multi-view {#s6-21}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2101 | Default mode **Sheet Tabs** | P0 | Terbuka langsung dalam tabs |
| FR-2102 | Urutan tab `BEFORE` → `PERHITUNGAN` → `AFTER`; tab awal `BEFORE` | P0 | Urutan & default benar |
| FR-2103 | `PERHITUNGAN` selalu dimuat (tanpa toggle) | P0 | Tab selalu berisi |
| FR-2104 | Mode lain (snippet/focus/tiled) tetap tersedia | P1 | Bisa dipilih |
| FR-2105 | Mode & tab terakhir dipersistenkan | P1 | Bertahan setelah reload |
| FR-2106 | Klik sel hanya menyorot seleksi (`cell-sel`) — **tanpa** tooltip rumus/salin lokasi (dihapus v0.12) | P0 | Sorot muncul, tidak ada salin |

### 6.22 Ringkasan KPI (blok `AFTER` 153–160) {#s6-22}

Delapan KPI persis label sheet. Semua **dihitung** dari data + parameter (tidak ada
konstanta tempelan). Kartu menampilkan nilai terbulat seperti `AFTER`.

| ID | KPI | Prio | Acceptance |
|---|---|---|---|
| FR-407a | Total Kapasitas (Pallet) | P0 | 4.341,08 untuk FG21 |
| FR-407b | Terisi (Pallet) | P0 | 2.279 untuk FG21 |
| FR-407c | Rata - Rata HP (Pallet) | P0 | 54,2589… (kartu 54) |
| FR-407d | Rata - Rata Pengambilan (P) | P0 | 41 |
| FR-407e | Kapasitas Tersedia (P) | P0 | 2.062,08 |
| FR-407f | Estimasi Penuh (Hari) | P0 | 38,186666… |
| FR-407g | Pemasukan Bersih (P) | P0 | 13,2589… (kartu 13) |
| FR-407h | Total Baris | P0 | Parameter (164), dapat di-adjust |
| FR-407i | KPI per cell + agregat; ikut seleksi + filter | P0 | Konsisten |

---

### 6.23 Navigasi sidebar {#s6-23}

Sidebar collapsible ala atlas-go, dengan sub-item **nested 1 level**.

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2301 | Collapse 236↔62px; collapsed = ikon saja, expanded = ikon + label | P0 | `aria-expanded` |
| FR-2302 | Grup + item **collapsible**, persist (`zigma-side-groups`, `zigma-side-expanded`) | P0 | Pulih reload |
| FR-2303 | **Sub-item nested 1 level** (Arsip ▸ Daftar/Sampah; Grafik ▸ Semua/Tren/Heatmap) | P0 | Expand/collapse |
| FR-2304 | Collapsed + item beranak → sub-item tampil sebagai **flyout** (fixed) | P1 | Tidak terpotong |
| FR-2305 | Tooltip float (fixed) saat collapsed/terpotong | P0 | Muncul tepat |
| FR-2306 | Penanda aktif: bar aksen + `aria-current="page"` | P0 | Akurat |
| FR-2307 | Badge hitung (Arsip, Sampah) | P1 | Angka benar |
| FR-2308 | Keyboard ↑/↓/Home/End/Enter/←→ | P1 | Navigasi penuh |
| FR-2309 | Cari item sidebar | P2 | Filter cepat |
| FR-2310 | Pin favorit ke atas | P2 | Persist |
| FR-2311 | Resize lebar (drag) + persist | P2 | Tersimpan |
| FR-2312 | **Drawer mobile** (≤825px): hamburger + overlay + focus trap + ESC | P0 | Berfungsi |

---

### 6.24 Rumus sel (ekstraksi, tanpa UI hover) {#s6-24}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2401 | Ekstraksi rumus `.xls` (BIFF8) dan `.xlsx` | P0 | 377/377 sel fixture terbaca |
| FR-2402 | Rumus disimpan per arsip (`row_formulas`) | P0 | Tersedia setelah import |
| FR-2403 | Hover **baris** menampilkan maks 6 rumus + sisa — **dihapus v0.12** | – | Tidak ada tooltip |
| FR-2404 | Hover **sel** menampilkan rumus sel tersebut — **dihapus v0.12** | – | Tidak ada tooltip |
| FR-2405 | Sel tak terdukung ditandai jujur (bukan ditebak) | P0 | Teks "(tidak didukung)" |
| FR-2406 | Akurasi diuji terhadap nilai cache Excel | P0 | Selisih 0 pada fixture |
| FR-2407 | Ekstraksi rumus tetap ada (`GET /archives/{id}/formulas`, debug/export) | P0 | Endpoint hidup |

### 6.25 Tentang & integritas kredit {#s6-25}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2501 | Tombol **Tentang** di dasar sidebar | P0 | Terlihat, ikon saat collapsed |
| FR-2502 | Popup menampilkan 2 baris: `Ragil - WHSP PK`, `Obi - WHFG PK` | P0 | Teks persis |
| FR-2503 | Popup hanya ditutup tombol **Close** | P0 | ESC/backdrop tidak menutup |
| FR-2504 | Kredit bersifat integrity: tidak boleh dihapus/diubah | P0 | Guard memulihkan + toast |
| FR-2505 | Sumber kredit di server (`/api/v1/about`), bukan HTML mentah | P0 | Teks tidak ada di index.html |

### 6.26 Database hub & import multi-format {#s6-26}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2601 | Menu **Database** berdiri sendiri paling atas sidebar | P0 | Terlihat sebelum grup Utama |
| FR-2602 | Halaman Database memuat pintasan Import & Export | P0 | Dua kartu berfungsi |
| FR-2603 | Import menerima `.csv`, `.xls`, `.xlsx` dengan struktur 32 kolom | P0 | Ketiganya berhasil |
| FR-2604 | Delimiter CSV dideteksi otomatis dan dilaporkan | P0 | `,` `;` tab terdeteksi |
| FR-2605 | Header/urutan kolom wajib sama (tidak peka huruf) | P0 | Error `UNKNOWN_LAYOUT` jelas |
| FR-2606 | Tabel struktur 32 kolom tampil di UI + tombol salin | P1 | `GET /api/v1/layout` |

### 6.27 Glow & aksesibilitas visual {#s6-27}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2701 | Glow memakai token tema (`--accent`, `--ink`) bukan warna tetap | P0 | 12 tema konsisten |
| FR-2702 | Alpha glow berbeda untuk tema terang/gelap | P0 | `--glow-a` .38/.58 |
| FR-2703 | Teks pada baris/sel terpilih tetap `--ink` | P0 | kontras ≥ 4.5 |
| FR-2704 | Tema gelap memakai dark gray, bukan hitam pekat | P0 | relLum `--bg` ≥ 0.0045 |
| FR-2705 | Regresi kontras dicegah lewat test | P0 | `theme_contrast_test.go` |

### 6.28 Ringkasan & KPI interaktif {#s6-28}

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2801 | KPI dapat disembunyikan/ditampilkan lewat gear | P0 | Preferensi per arsip |
| FR-2807 | Tombol mata **wajib tetap ada** walau pemilih arsip per section dirender; urutan `sectionPicker` lalu `wireHeaders` tidak boleh mengosongkan host tombol | P0 | Tombol tampil setelah arsip dipilih |
| FR-2802 | Pembulatan tiap KPI: ceil/floor/0/1/2 desimal | P0 | Dropdown di card |
| FR-2803 | Scope cell multi (checkbox) untuk Ringkasan & Grafik | P0 | `?cell=a,b` |
| FR-2804 | Toggle mode rumus per section — **dihapus v0.12** | – | Tidak ada ikon mata |
| FR-2805 | Klik sel menyalin rumus/lokasi — **dihapus v0.12**; klik hanya menyorot | P0 | Sorot, tanpa toast salin |
| FR-2806 | Export XLSX memuat kolom Nama Cell (paling kiri) | P0 | Sheet AFTER kolom A |

### 6.29 Laporan Mutasi Stock Per Cell {#s6-29}

Laporan cetak dot-matrix per cell (`#/report`, grup Analitik). Judul
**Laporan Mutasi Stock Per Cell**; pilihan: Arsip + Cell terpilih + Periode
(date picker — **label saja**, data baris tidak punya tanggal).

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-2901 | Kolom `Item Name · M · Lot · S.Awal · HP · Spb · T.in · T.Out · S.Akhir` (9 kolom — kolom `Cell` hanya di judul blok `CELL: xxx`); header boleh wrap | P0 | Urutan & label persis |
| FR-2902 | **Blok per cell**: baris data → `Sub Total` → blok KPI cell | P0 | Struktur berulang tiap cell |
| FR-2903 | KPI cell: Total Kapasitas (Pallet), Terisi (Pallet), Rata - Rata HP (Pallet), Rata - Rata Pengambilan (Pallet), Kapasitas Tersedia (Pallet), Estimasi Penuh (Hari), Pemasukan Bersih (Pallet), Total Baris — angka integer; `Total Baris` tanpa UOM | P0 | Label & satuan persis |
| FR-2904 | Kapasitas belum diisi → nilai `-` + catatan “parameter belum diisi” | P0 | Bukan 0/negatif |
| FR-2905 | **Grand Total = jumlah baris saja, tanpa blok KPI** | P0 | Satu baris total |
| FR-2906 | Kertas Letter 8×11 (lebar cetak 7,5") / Letter 8½×11 (8,0") / A4 (7,77") — 0,25" per sisi tak bisa dicetak; font 10/12/13/15/17 (default)/18/20/24 cpi; auto-fit preset `wide` 127 (item 61), `normal` 111 (item 45), `compact` 96 (item 30), `elite` 90 (item 24), `dua-baris` 70 (10 cpi: baris 1 = item 59 + M 3 + Lot 6; baris 2 = 6 angka @10 + 5 pemisah = 65, rata kanan ke kolom 70) | P0 | Tak ada baris > budget |
| FR-2913 | Header kolom **wajib tampil di halaman pertama** (setelah judul dokumen) dan diulang tiap halaman berikutnya; halaman dipisah `\f\n` | P0 | Halaman 1 berheader |
| FR-2914 | `Sub Total` memakai prefix identik baris data — label di kolom Item Name, enam angka sejajar kolom yang sama | P0 | Tak geser kolom |
| FR-2915 | **Tombol Test** di sebelah Print: halaman uji 2 baris sintetis + Sub Total + KPI + Grand Total (`GET /api/v1/report.test.txt`, `POST /api/v1/report/test-print`); tak butuh arsip; tanpa printer → 409 | P0 | Uji cetak tanpa arsip |
| FR-2916 | Cetak lewat **modal konfirmasi y/n** (tampilkan printer, kertas, cpi, garis tabel, jumlah cell) sebelum `POST /report/print` | P0 | Tak cetak tanpa konfirmasi |
| FR-2917 | **Export .pdf** tanpa dependensi (Courier base-14): margin 0,05–1,5" per sisi, font 4–24 pt (0 = otomatis = lebar cetak / (0,6 × jumlah kolom)), orientasi portrait/landscape, ukuran pt 576×792 / 612×792 / 595,3×841,9, footer nomor halaman; pratinjau modal `U.modal(..., {width})` + iframe `.pdf-prev` (56 vh) + kontrol Font/Margin/Orientasi (reload debounce 250 ms) + tombol **Unduh .pdf** ber-konfirmasi; prefs `pdf_font`/`pdf_margin`/`pdf_orient` | P0 | PDF terbuka & rapi |
| FR-2918 | **Dua tombol XLSX**: `Export .xlsx` (sheet `LAPORAN` berhias: blok + KPI + Grand Total) & `XLSX Plain` (sheet `DATA`, 13 kolom `Src · Cell · Item Name · M · Lot · Ukuran · S.Awal · HP · Spb · T.in · T.Out · S.Akhir · Total P`, header bold + freeze + autofilter) | P0 | Dua sheet benar |
| FR-2920 | **Opsi sheet XLSX** (dropdown `Sheet` di depan kedua tombol): `Semua cell turun` (default, satu sheet) atau `1 cell = 1 sheet` — `sheet=cell` memecah workbook per cell; `LAPORAN` menambah sheet `TOTAL` (Arsip/Periode + Grand Total) di akhir; nama sheet disanitasi (buang `: \ / ? * [ ]`, cap 31 rune, unik case-insensitive, tabrakan → sufiks `-2`) | P1 | Sheet per cell benar |
| FR-2919 | Nama file `Mutasi_<cell terpilih>_<dd-mm-yy>[_plain].<ext>` — 1 cell → nama cell, 2–3 → `A+B`, ≥4 → `n-cell`, tak dipilih → `semua-cell`; `sanitize()` membuang `: * ? " < > |` (cap 48 char) + header `filename*=` UTF-8; `dl=0` inline (pratinjau) / `dl=1` attachment (unduh) | P1 | Nama file aman & konsisten |
| FR-2907 | Garis tabel **default mati** + toggle | P0 | Bisa dinyalakan |
| FR-2908 | Cetak **native** (bukan dialog browser): Windows winspool RAW + DEVMODE (kertas & portrait), Linux `lpstat` + `lp -o media=`; portrait terkunci | P0 | Teks sampai printer |
| FR-2909 | Form feed + header kolom diulang tiap halaman (60 baris/halaman) | P0 | Pemisah halaman benar |
| FR-2910 | Tanpa printer (termasuk `-no-window`) → arahkan Export .xlsx | P0 | Pesan jelas |
| FR-2911 | Export `.xlsx` sheet `LAPORAN` struktur sama, page setup portrait | P0 | Sheet & orientasi benar |
| FR-2912 | Unduh `.txt` + pratinjau monospace di UI | P1 | Bisa dibaca di layar |
| FR-2921 | **Sisa budget dipakai**: `extra = inch×cpi − total` dialihkan ke kolom Item Name; `lineW()`/`itemW()` memakai lebar efektif sehingga baris angka tetap rata kanan dan S.Akhir tidak terpotong (20 cpi Letter 8×11: item 59 → 82) | P0 | Tidak ada ruang kosong di kanan |
| FR-2922 | **cpi 18 & 24** tersedia di dropdown, `validCPI`, dan catatan pitch (10/12/13/15/17/18/20/24 cpi) | P1 | Nilai diterima server & renderer |

### 6.30 Eksplorasi Data {#s6-30}

View `#/explorer` (grup Analitik): blok **Filter** collapsible di atas header
tabel; baris filter `[Kolom ▾] [Cara ▾] [nilai] [×]` diedit di tempat; tombol
`Tambah filter` dan `Tambah contains` menambah baris baru. **Buka view = tabel
tanpa filter**: draf filter (`S.filters`, persist per arsip) terpisah dari filter
yang berlaku (`S.applied`, tak dipersist) — tabel dan export selalu memakai
`S.applied`.

Logika gabung dipilih lewat dropdown **Cocokkan** dan dipersist per arsip
(`logic`, default `or`):

- **OR** (default) — baris lolos bila **minimal satu** filter terpenuhi. Dipakai
  untuk menggabungkan beberapa `contains` supaya hasil lebih banyak.
- **AND** — semua filter harus cocok (perilaku lama).

| ID | Kebutuhan | Prio | Acceptance |
|---|---|---|---|
| FR-3001 | Mode teks (`mengandung` omni token spasi urutan bebas, `sama dengan`, `diawali`, `diakhiri`, `ada isi`, `kosong`) untuk kolom teks | P0 | Token urutan bebas cocok |
| FR-3002 | Mode angka (`= > ≥ < ≤ ada isi kosong`) untuk kolom angka | P0 | Perbandingan benar |
| FR-3003 | Logika gabung **OR/AND** dapat dipilih; default **OR** | P0 | Mode tersimpan & dipakai |
| FR-3004 | Filter + mode logika persist per arsip (`U.prefsFor`) | P0 | Pulih setelah reload |
| FR-3005 | `Reset semua` → modal y/n | P0 | Tak bisa salah klik |
| FR-3006 | Tombol Export .xlsx hasil filter | P0 | Unduhan berfilter |
| FR-3007 | Tabel hasil + paging + jumlah baris | P1 | Tetap responsif |
| FR-3008 | Buka view = tabel **unfiltered**; draf (`S.filters`) ≠ berlaku (`S.applied`) | P0 | Buka tanpa filter |
| FR-3009 | Tombol **Apply** (terapkan draf) · **Tampilkan semua** (lepas filter berlaku) · **Reset semua** (modal y/n, hapus baris) | P0 | Alur eksplisit |
| FR-3010 | Klik sel tabel → popover **Tambahkan sebagai filter** (teks → `contains`, angka → `eq`, sel kosong → `empty`) lalu langsung Apply | P1 | Filter dari data |
| FR-3011 | Export .xlsx memakai filter yang **berlaku** (`S.applied`), bukan draf | P0 | Unduhan sesuai tabel |
| FR-3012 | **Tombol `Tambah contains`** menambah baris `contains` pada Item Name tanpa dialog, bisa ditumpuk sebelum Apply | P0 | Banyak contains sekaligus |
| FR-3013 | API menerima `?logic=or` (repeated `f=`) — `applyFiltersAny`; tanpa `logic` perilakunya AND | P0 | OR & AND sama-sama benar |
| FR-3014 | Indikator ringkasan filter menyebut jumlah baris + mode (`N baris · OR · k berlaku`) | P2 | Operator tahu mode aktif |


## 7 Aturan Bisnis & Rumus {#s7}

> Ringkasan: sumber kebenaran perhitungan. Bila bentrok dengan file, file menang,
> lalu dokumen diperbaiki.

### 7.1 Identitas saldo {#s7-1}

```
Saldo Akhir = Saldo Awal
            + Receipt Hasil Produksi + Inter Org In − Inter Org Out − Issuing
            + Hasil Produksi + Koreksi Hasil Produksi
            − Pemakaian Produksi + Koreksi Pemakaian Produksi
            + Transfer Hasil Produksi + Bpb + Bpr + Adjustment
            + Spb + Tac In + Tac Out + Ship Confirm + Other
```

Kolom `Spb`, `Tac Out`, `Issuing`, `Pemakaian Produksi` sudah negatif di file.
`Bpr` bertanda **+** (koreksi v0.6.1). Terpenuhi di 1.642/1.643 baris.

### 7.2 Total P {#s7-2}

```
Total P = ceil( Saldo Akhir / isi_pallet(ukuran) )
```

`ROUNDUP` Excel = away-from-zero. Saldo ≤ 0 → 0 pallet. Pembulatan per baris
dipertahankan sebagai kebiasaan kerja; nilai tanpa pembulatan juga ditampilkan.

### 7.3 Standar isi & alokasi {#s7-3}

| Ukuran | Dus/pallet | Pallet/baris | Alokasi baris |
|---|---|---|---|
| 30X30 | 108 | 35 | 5% |
| 25X40 | 132 | 28 | 51% |
| 40X40 | 96 | 15 | 15% |
| 20X40 | 120 | 28 | 28% |
| 30X60 | 96 | 35 | 1% |

Total baris gudang: **164**. Σ alokasi wajib 100%.

### 7.4 Kapasitas & okupansi {#s7-4}

```
kapasitas_pallet(ukuran) = alokasi_baris × pallet_per_baris
kapasitas_dus(ukuran)    = kapasitas_pallet × dus_per_pallet
okupansi_dus             = Σ saldo_akhir / Σ kapasitas_dus
terisi_pallet            = Σ Total P
estimasi_penuh_hari      = (kapasitas_pallet − terisi_pallet) / rata2_HP_harian
```

FG21: kapasitas 4.341,08 pallet / 535.355,04 dus; okupansi 50,33%.

### 7.5 Rata-rata periode vs hari {#s7-5}

Excel lama menghitung rata-rata per baris item, bukan per hari, lalu memakainya
untuk "estimasi penuh" — ambigu. ZIGMA menampilkan keduanya: rata-rata per
periode dan rata-rata per hari (pembagi = jumlah hari periode).

### 7.6 Pengecualian baris 71 {#s7-6}

`K OAKWOOD CREAM 40.00X40.00 (A)` lot `42K`, FG21: `BEFORE` menulis Saldo Akhir
86, hitungan benar 0 (transfer keluar). Aplikasi memakai hasil hitungan (0) dan
menandai baris ini sebagai tidak cocok.

### 7.7 Normalisasi ukuran & merek {#s7-7}

- Ukuran: `30.00X30.00` / `30X30` / `30 x 30` → `30X30`.
- Merek: `ASIA TILE *` → `A`, `PLATINUM *` → `P`. Bila tersedia, derivasi dari
  kode item (`F1A`/`F1P`/`F2B`/`F2Q`/`F2S`) lebih andal daripada kolom `T`.

### 7.8 Pembulatan {#s7-8}

- `Total P` = ceil (away-from-zero), per baris.
- Rata-rata ditampilkan 2 desimal.
- Semua dalam dus/pallet (integer) + rata-rata desimal.
- Format tampilan via `Intl.NumberFormat('id-ID')`.

### 7.9 Blok ringkasan KPI (baris 153–160) {#s7-9}

Target kebenaran ada di sheet `AFTER` baris 153–160. Semua nilai dihitung:

```
Total Kapasitas (Pallet) = Σ ukuran (alokasi_baris × pallet_per_baris)
Terisi (Pallet)          = Σ Total P atas cell terpilih
Kapasitas Tersedia (P)   = Total Kapasitas − Terisi
Estimasi Penuh (Hari)    = Kapasitas Tersedia / Rata-Rata HP
Pemasukan Bersih (P)     = Rata-Rata HP − Rata-Rata Pengambilan
Total Baris              = parameter gudang (default 164)
```

Bandingkan dengan sheet: `C153=4.341,08`, `C154=2.279`, `C155=54` (hitung
54,2589…), `C156=41`, `C157=2.062,08`, `C158=38,186666…` (sheet memakai konstanta 54; aplikasi menghitung 38,004458 dari avgHP 54,258898), `C159=13` (hitung
13,2589…), `C160=164`. Tiga nilai di sheet adalah konstanta tempelan; aplikasi
menghitungnya.

### 7.10 Rata-rata HP & Pengambilan (blok 161–168) {#s7-10}

Blok ini hanya ada di `PERHITUNGAN` (penjelasan). Rumus verbatim:

```
F163..F167 = AVERAGE(Hasil Produksi) per ukuran   ' dus
G163..G167 = F/isi(ukuran)                        ' pallet
G168       = SUM(...)                             ' Rata-Rata HP = 54,2589…

J163..J167 = AVERAGE(Spb) per ukuran              ' negatif dus
K163..K167 = ABS(...)                             ' BUG: ABS(range)
L163..L167 = ROUNDUP(K/isi,0)                     ' BUG: L167 divisor 132 (harus 96)
L168       = SUM(...)                             ' Rata-Rata Pengambilan = 41
```

Spesifikasi netral:

```
rows(size)            = baris ber-nilai dengan size_key itu
rata2_HP_dus(size)    = AVERAGE(Hasil Produksi) atas rows(size)
rata2_HP_pallet(size) = rata2_HP_dus(size) / isi(size)
RataRataHP            = Σ ukuran rata2_HP_pallet(size)

rata2_Ambil_dus(size)    = ABS(AVERAGE(Spb)) atas rows(size)
rata2_Ambil_pallet(size) = ROUNDUP(rata2_Ambil_dus/isi, 0)
RataRataPengambilan      = Σ ukuran rata2_Ambil_pallet(size)
```

Aturan: basis default **per item** (ikut file); opsi **per hari** (pembagi jumlah
hari) sebagai tampilan tambahan. `AVERAGE` melewati sel kosong tetapi menghitung
0; ukuran tanpa baris berkontribusi 0 (bukan error). Perbaikan bug: `ABS` per
nilai, divisor `30X60 = 96`.

---

## 8 Non-Functional Requirements {#s8}

> Ringkasan: offline, build, performa, a11y, kontras, keamanan, batas, migrasi,
> kompatibilitas, diagnosa.

### 8.1 Offline & portabilitas {#s8-1}

| ID | Kebutuhan |
|---|---|
| NFR-101 | Berfungsi penuh tanpa internet; tanpa telemetry/CDN |
| NFR-102 | Aset UI ter-embed (`go:embed`); satu binary berdiri sendiri |
| NFR-103 | Data default di samping binary bila writable; fallback folder OS |

### 8.2 Build & binary {#s8-2}

| ID | Kebutuhan |
|---|---|
| NFR-201 | `CGO_ENABLED=0`; statis bebas glibc; Windows portable tanpa DLL |
| NFR-202 | Setiap build menghasilkan dua platform |
| NFR-203 | Build tidak membutuhkan Docker/Podman |
| NFR-204 | Build rilis tidak membutuhkan HTML/CSS/JS (generated committed) |
| NFR-205 | Guard: `statically linked`, `ldd` not dynamic, `CGO_ENABLED=0` |

### 8.3 Performa {#s8-3}

| ID | Target |
|---|---|
| NFR-301 | First paint 150 baris < 1 dtk; 1.643 baris < 2 dtk |
| NFR-302 | Long task saat filter/sort < 50 ms |
| NFR-303 | CLS < 0.1 |
| NFR-304 | JS ≤ 30 KB gzip; CSS ≤ 18 KB gzip |
| NFR-305 | Animasi hanya `transform`/`opacity`/`filter`; tanpa layout thrash |

### 8.4 Aksesibilitas {#s8-4}

| ID | Kebutuhan |
|---|---|
| NFR-401 | Fokus terlihat, `focus-visible`, skip link, `aria-current` di TOC |
| NFR-402 | Focus trap pada drawer/dialog; fokus kembali ke pemicu |
| NFR-403 | `aria-live` untuk toast & jumlah baris |
| NFR-404 | Navigasi tabel via keyboard |
| NFR-405 | Tabel semantik (`scope`, `aria-sort`) |

### 8.5 Kontras & tema {#s8-5}

| ID | Kebutuhan |
|---|---|
| NFR-501 | Kontras teks/latar ≥ 4.5:1; aksen ≥ 3:1; focus terlihat |
| NFR-502 | Tiap tema beda ≥ 4 dari 6 sumbu (palette, gradient, texture, typography, shape, motion) |
| NFR-503 | `prefers-reduced-motion` mematikan seluruh animasi |
| NFR-504 | Tanpa font eksternal; stack sistem per tema |

### 8.6 Keamanan {#s8-6}

| ID | Kebutuhan |
|---|---|
| NFR-601 | Bind loopback default; tanpa bind publik tanpa flag |
| NFR-602 | Cek `Host`/`Origin`; token untuk mutasi |
| NFR-603 | Tidak ada secret di log; tidak ada path internal di UI |
| NFR-604 | Sanitasi input & batas body |

### 8.7 Batas resource {#s8-7}

| ID | Kebutuhan |
|---|---|
| NFR-701 | Batas ukuran file, baris, dan memori import |
| NFR-702 | Import besar diproses streaming bila mungkin |
| NFR-703 | DB WAL + `busy_timeout`; single writer |

### 8.8 Migrasi & data safety {#s8-8}

| ID | Kebutuhan |
|---|---|
| NFR-801 | `PRAGMA user_version`; migrasi idempoten |
| NFR-802 | Backup otomatis sebelum migrasi; larangan operasi destruktif |
| NFR-803 | Uji restore wajib lulus |

### 8.9 Kompatibilitas {#s8-9}

| ID | Kebutuhan |
|---|---|
| NFR-901 | Jalan di Ubuntu 20.04 (glibc 2.31) dan Windows 10/11 |
| NFR-902 | Window `--app` Chrome/Edge; fallback browser default |
| NFR-903 | Waktu disimpan UTC; format lokal hanya saat tampil |

### 8.10 Log & diagnosa {#s8-10}

| ID | Kebutuhan |
|---|---|
| NFR-1001 | `log/slog`; level via flag; rotasi ke folder data |
| NFR-1002 | `/healthz` mengembalikan versi, pid, token |
| NFR-1003 | `-version` mencetak versi + build stamp |

### 8.11 Budget klien & grafik {#s8-11}

| ID | Target |
|---|---|
| NFR-1101 | JS core (SPA + icons) ≤ 120 KB gzip; **ECharts ~1 MB di-lazy-load** saat panel grafik dibuka |
| NFR-1102 | CSS ≤ 30 KB gzip |
| NFR-1103 | Semua aset vendored lokal; tanpa CDN; jalan offline |
| NFR-1104 | `dispose()` ECharts saat view dilepas; tidak bocor |
| NFR-1105 | Agregasi grafik di server; batas titik render; animasi `transform/opacity` |
| NFR-1106 | Animasi grafik mati saat `prefers-reduced-motion`; pause saat tab tidak aktif |

### 8.12 Workspace & unrender {#s8-12}

| ID | Target |
|---|---|
| NFR-1201 | Panel snippet punya 0 node baris |
| NFR-1202 | Hanya panel terlihat yang dirender (IntersectionObserver + `content-visibility`) |
| NFR-1203 | Virtual scroll aktif di panel penuh; 60 fps |
| NFR-1204 | 3 panel penuh terbuka < 2 dtk |
| NFR-1205 | Unrender < 50 ms; render ulang < 300 ms |
| NFR-1206 | **Tanpa auto-unmount**; hanya aksi user |
| NFR-1207 | Indikator DOM akurat (node per panel + total) |

---

## 9 Arsitektur & Stack {#s9}

> Ringkasan: prinsip, komponen, folder, dependensi, aturan HTML/CSS/JS & tema, alur data.

### 9.1 Prinsip {#s9-1}

- Satu binary; tanpa runtime tambahan.
- API-first: UI SPA memakai endpoint JSON yang sama dengan calon konsumen lain.
- Semua angka dihitung; tanpa konstanta tempelan.
- Tema = sumber tunggal, dipakai PRD + aplikasi.

### 9.2 Komponen {#s9-2}

`importer` (baca & validasi), `calc` (hitung), `store` (SQLite), `server` (API +
render SPA), `web` (HTML/CSS/JS + aset), `theme` (CSS/JSON).

### 9.3 Struktur folder {#s9-3}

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

### 9.4 Dependensi & versi {#s9-4}

| Dependency | Versi | Fungsi |
|---|---|---|
| Go | 1.27 | bahasa & toolchain |
| `modernc.org/sqlite` | latest | SQLite pure Go (tanpa cgo) |
| `github.com/xuri/excelize/v2` | v2.11 | `.xlsx` + tulis formula |
| `github.com/shakinm/xlsReader` | v0.9.12 | `.xls` BIFF8 |
| Apache ECharts | 5.5 | grafik interaktif (vendored, lazy) |
| Tabler Icons | 3.49 | ikon outline (inline SVG, vendored) |

Tidak dipakai: framework UI, bundler, npm, ORM, web framework, YAML, Mojo,
Docker, cgo. UI adalah HTML/CSS/JS polos tanpa build step.

### 9.5 Aturan UI (HTML/CSS/JS) {#s9-5}

- UI aplikasi: HTML/CSS/JS polos (tanpa framework, tanpa build step).
- Aset di `web/`, di-embed `go:embed all:web`; generator PRD tetap `html/template`.
- Tanpa CDN; seluruh library (ECharts) vendored lokal.
- Tema & preferensi dipersist lewat IndexedDB KV (`web/js/kv.js`).

### 9.6 Sumber tema tunggal {#s9-6}

Sumber tema tunggal: `theme/themes.json` (manifest) + `web/css/themes.css` (token).
`prd/build.sh` menyalin `themes.css` ke `prd/vX/assets/`; aplikasi `go:embed` file
yang sama. Tidak ada duplikasi manual.

### 9.7 Alur data import → AFTER {#s9-7}

`BEFORE` → deteksi format → parse → bersihkan baris `Total` → validasi (kolom,
ukuran, identitas saldo) → simpan `stock_rows` → hitung `Total P` & rekap →
render UI → export CSV/XLSX.

### 9.8 Penanganan error {#s9-8}

Error importer/calc dikemas dengan kode stabil; UI menampilkan pesan Indonesia +
langkah berikutnya; log detail ke `slog` tanpa membocorkan path ke UI.

---

## 10 Model Data {#s10}

> Ringkasan: skema SQLite, konvensi, migrasi, backup, retensi.

### 10.1 Konvensi {#s10-1}

Waktu UTC (`created_at`, `updated_at`); ID integer autoincrement; kolom angka
dus/pallet integer; `size_key` kanonik; `source_row` menyimpan baris asli.

### 10.2 Skema tabel {#s10-2}

| Tabel | Isi utama |
|---|---|
| `archives` | folder/arsip, `parent_id`, nama, `auto`, `locked`, `locked_at/by`, `deleted_at`, source_file, sha256, sheet, `layout_version`, periode, row_count, note, `params_snapshot`, `cell_selection` |
| `cells` | nama cell, sub_io_id |
| `stock_rows` | 32 kolom `BEFORE` + `size_key`, `total_pallet`, `saldo_akhir_calc`, `mismatch`; `archive_id` |
| `parameters` | key/value/unit (global) |
| `size_params` | ukuran → dus/pallet, pallet/baris, alokasi % |
| `audit_log` | entity, field, old, new, actor, waktu |
| `exports` | import_id, cell, format, waktu |

### 10.3 Indeks {#s10-3}

Indeks pada `stock_rows(import_id)`, `stock_rows(cell)`, `stock_rows(size_key)`,
`stock_rows(item_name)`, `audit_log(created_at)`.

### 10.4 Migrasi {#s10-4}

Berbasis `PRAGMA user_version`; tiap langkah idempoten; backup sebelum naik versi.

### 10.5 Retensi & pembersihan {#s10-5}

Riwayat import tidak dihapus otomatis. Ada aksi manual "hapus import" yang juga
menghapus `stock_rows` terkait (transaksional).

### 10.6 Backup & restore {#s10-6}

Backup ke `backups/` sebelum migrasi & import besar; restore diuji dan wajib lulus.

### 10.7 Seed parameter default {#s10-7}

Seed awal **kosong** (tanpa konstanta hardcode); nilai diisi manual/impor profil.
`CellSizeRows` (cell × ukuran) adalah sumber Total Baris & kapasitas; `RowAllocPct`,
`CellRows`, dan `GridTotalRows` menjadi turunan/tampilan.

---

## 11 API {#s11}

> Ringkasan: kontrak API `/api/v1`, aset SPA, error, auth slot.

### 11.1 Konvensi {#s11-1}

JSON UTF-8; waktu ISO-8601 UTC; angka integer dus/pallet; error
`{ "error": { "code", "message" } }`.

### 11.2 Daftar endpoint {#s11-2}

| Method | Path | Fungsi |
|---|---|---|
| GET | `/api/v1/state` | status, versi, ada/tidak data |
| POST | `/api/v1/inspect` | deteksi ukuran & cell dari file sebelum import (tanpa menulis DB) |
| POST | `/api/v1/import` | multipart import (periode, nama, template `profile_id`, params) |
| POST | `/api/v1/rng/destroy-all` | hapus semua nilai RNG bertanda di seluruh arsip & profil |
| GET | `/api/v1/rows` | filter/sort/page; filter berulang `f=kolom\|mode\|nilai` + `logic=or\|and` (default AND) |
| GET | `/api/v1/summary` | KPI + rekap per ukuran |
| GET | `/api/v1/quality` | laporan kualitas |
| GET/PUT | `/api/v1/params` | parameter |
| GET | `/api/v1/export.csv` | CSV `AFTER` |
| GET | `/api/v1/export.chart.xlsx` | XLSX data grafik (angka) |
| GET | `/api/v1/export.xlsx` | XLSX formula |
| GET | `/api/v1/audit` | audit log |
| GET | `/api/v1/cells` | daftar cell + jumlah baris |
| GET/PUT | `/api/v1/archives/{id}/cells` | seleksi cell (hitung & export) |
| GET/PUT | `/api/v1/archives/{id}/params` | snapshot parameter + provenance profil (`profile_id`/`profile_name`); PUT ditolak `403` bila arsip terkunci |
| GET | `/api/v1/summary?group=cell` | rekap + group-by (cell/ukuran/merek/unit) |
| GET | `/api/v1/series` | data grafik (agregat server) |
| GET | `/api/v1/rows` | baris panel (BEFORE/PERHITUNGAN/AFTER, virtual) |
| GET | `/api/v1/archives` | pohon arsip |
| POST | `/api/v1/archives` | buat folder |
| PATCH | `/api/v1/archives/{id}` | rename / pindah |
| POST | `/api/v1/archives/{id}/lock` | kunci |
| POST | `/api/v1/archives/{id}/unlock` | buka kunci |
| POST | `/api/v1/archives/{id}/duplicate` | gandakan (deep copy) |
| POST | `/api/v1/archives/{id}/restore` | restore dari Sampah |
| DELETE | `/api/v1/archives/{id}` | soft delete |
| GET | `/api/v1/archives/{id}/export.xlsx` | export XLSX berformat |
| GET | `/api/v1/archives/{id}/backup.zgb` | backup `.zgb` |
| GET | `/api/v1/report.txt?archive=&cell=&paper=&cpi=&lines=&start=&end=` | laporan mutasi teks dot-matrix (blok per cell + KPI + grand total) |
| GET | `/api/v1/report.xlsx?archive=&cell=&sheet=` | sheet `LAPORAN` struktur sama, page setup portrait; `sheet=cell` → satu sheet per cell + sheet `TOTAL` |
| GET | `/api/v1/printers` | daftar printer + printer default |
| POST | `/api/v1/report/print` | cetak native ke printer (body: archive, cells, paper, cpi, lines, start, end, printer) |
| GET | `/api/v1/report.plain.xlsx?archive=&cell=&sheet=` | sheet `DATA` 13 kolom apa adanya (header bold + freeze + autofilter); `sheet=cell` → satu sheet per cell |
| GET | `/api/v1/report.pdf?archive=&cell=&paper=&cpi=&lines=&margin=&font=&orient=&dl=` | laporan PDF (Courier base-14, tanpa dependensi) |
| GET | `/api/v1/report.test.txt?paper=&cpi=&lines=` | halaman uji cetak 2 baris sintetis (tanpa arsip) |
| POST | `/api/v1/report/test-print` | cetak halaman uji (body: paper, cpi, lines, printer); tanpa printer → 409 |
| GET | `/api/v1/explore/export.xlsx?archive=&f=...` | export XLSX hasil filter Eksplorasi Data (filter yang berlaku) |
| GET/POST | `/api/v1/backups` | daftar / buat backup DB |
| POST | `/api/v1/restore` | restore `.zgb` / backup DB |
| GET | `/healthz` | versi, pid, token |

### 11.3 Contoh request/response {#s11-3}

```
GET /api/v1/rows?cell=PKF-FG21&q=*GREY*40*&sort=total_pallet&dir=desc&page=1
→ { "total": 12, "rows": [ { "item_name": "...", "saldo_akhir": 329, "total_pallet": 4 } ] }
```

### 11.4 Auth slot {#s11-4}

Desktop: tanpa auth. Slot middleware disediakan agar mode server nanti dapat
menambahkan token/OIDC tanpa mengubah handler.

### 11.5 Aset statis & SPA fallback {#s11-5}

Aset (`/css/*`, `/js/*`, `/vendor/*`, `/assets/*`) disajikan dari `go:embed`.
Rute non-API yang tak cocok berkas → `index.html` (hash router SPA). Tidak ada lagi
`/partials/*` maupun `kpi.html`.

### 11.6 Kode error {#s11-6}

| Kode | Arti |
|---|---|
| `BAD_FORMAT` | file bukan `.xls`/`.xlsx` |
| `NO_BEFORE` | sheet `BEFORE` tidak ada |
| `TOO_LARGE` | melebihi batas file/baris |
| `UNKNOWN_SIZE` | ukuran tidak dikenal |
| `PERIOD_REQUIRED` | periode belum diisi |
| `FORBIDDEN` | Host/Origin/token tidak valid |

### 11.7 Versioning & deprecation {#s11-7}

Perubahan breaking → `/api/v2`; jalur lama dipertahankan minimal satu versi minor.

---

## 12 UI/UX {#s12}

> Ringkasan: prinsip desain, layout, komponen, state, interaksi, cetak, responsif.

### 12.1 Prinsip desain {#s12-1}

Jelas sebelum cantik; angka mudah dibandingkan; tema tidak mengorbankan
keterbacaan. Gaya: SPA plain HTML/CSS/JS + 12 tema sendiri (sidebar ala atlas-go).

### 12.2 Layout & navigasi {#s12-2}

Shell: sidebar kiri (collapsible, **nested**) + kolom konten (topbar + area view).
Topbar: tombol collapse, breadcrumb, pemilih **arsip aktif**, pemilih tema.
Sidebar: grup **Utama/Data/Analitik/Administrasi**; item nested (Arsip, Grafik,
Laporan Mutasi Stock, Eksplorasi Data);
aksi global (Import/Export/Tema). Collapsed = ikon + tooltip; mobile = drawer.

### 12.3 Komponen {#s12-3}

KPI card, tabel (sort/filter/paging/drawer), chips seleksi cell, drawer detail,
kartu collapsible (section), parameter form, toast, empty/loading, pemilih tema,
**archive tree** (badge lock/sampah, aksi per-arsip), **debug inspector**.

### 12.4 State kosong / loading / error {#s12-4}

- Kosong: dropzone + contoh format.
- Loading: skeleton shimmer + progress bar (bukan spinner).
- Error: pesan Indonesia + langkah berikutnya + tombol coba lagi.

### 12.5 Interaksi tabel {#s12-5}

Klik header = sort; Shift+klik = sort kedua; klik baris = drawer; klik kanan =
konteks (detail, filter motif, copy TSV). Sticky header + footer total.

### 12.6 Drawer detail {#s12-6}

Semua kolom gerakan (yang nol disembunyikan default), rumus `Total P`
(mis. `ROUNDUP(96/96)=1`), dan nomor baris sumber di `BEFORE`.

### 12.7 Print {#s12-7}

`@media print`: tema `paper`, sidebar/TOC/picker hilang, hanya KPI + rekap +
peringatan kualitas; `@page` portrait; blok filter & popup dropdown (`ckd-pop`)
disembunyikan. Laporan mutasi **tidak** lewat dialog browser: server mengirim
teks RAW ke printer (Windows PrintDlgW/DEVMODE/winspool, Linux `lpstat` + `lp`),
portrait terkunci.

### 12.8 Responsif {#s12-8}

Desktop: sidebar tetap + konten lebar. Tablet (≤760px): sidebar 62px.
Mobile (≤825px): sidebar jadi **drawer** (hamburger + overlay + focus trap).
Tabel scroll horizontal; grid KPI menyesuaikan.

### 12.9 Bahasa & format angka {#s12-9}

UI Indonesia; angka `Intl.NumberFormat('id-ID')`; satuan (dus/pallet) di header kolom.

### 12.10 Aset visual {#s12-10}

Diagram PNG @2x (sumber SVG): architecture, data-flow, port-lifecycle, erd,
layer-stack, import-states, milestone, theme-grid, cover, archive-tree,
xlsx-anatomy, cell-analytics, workspace-layout. Alt text wajib; total
< 1,5 MB; tanpa URL eksternal.

### 12.11 Papan KPI {#s12-11}

Delapan kartu persis label sheet (`Total Kapasitas (Pallet)` … `Total Baris`),
dikelompokkan visual: Kapasitas · Rata-rata · Estimasi. Kartu menampilkan nilai
terbulat; badge `dihitung`. KPI mengikuti
seleksi cell dan filter; tabel per cell tersedia di bawah papan. Visibilitas kartu
diatur satu tombol mata di pojok kanan header section (`👁 Tampilkan: n/total`).

### 12.12 Workspace multi-view {#s12-12}

Panel `BEFORE` + `AFTER` aktif; `PERHITUNGAN` opsional (default tersembunyi, toggle).
Mode: **snippet all (default)** · focus one · tiled · sheet tabs (minimize/
maximize/close/reorder). Kontrol per panel: `Ringankan`/`Tampilkan`, maximize,
split. Toolbar: `Ringankan semua`, `Tampilkan semua`, `Mode tampil`.
Terapkan indikator DOM per panel + status bar.

### 12.13 Papan grafik {#s12-13}

Satu panel ECharts + switcher tipe (dropdown + thumbnail), pemilih metric/group/
scope, toggle matriks cell×ukuran, dan menu Export (PNG, PNG+angka, SVG, CSV,
XLSX). Ikut filter + seleksi + tema; tabel fallback selalu tersedia.

### 12.14 Seleksi cell {#s12-14}

Panel checkbox cell (cari, pilih semua/kosongkan/balik); badge "terlewat";
ringkasan dampak ("N cell dihitung, M dilewati"); tombol `Simpan seleksi`.
Berbeda dari filter tampilan (yang sementara).

---

### 12.15 Debug Inspector {#s12-15}

Mode debug (paritas atlas-go), frontend-only. Toggle via item sidebar Debug,
shortcut `Ctrl/Cmd+Shift+D`, atau `?debug=1`; `body.zigma-debug` (cursor crosshair);
ESC keluar; persist `zigma-debug`.

- Hover: kotak sorot (`#dbg-box`) + chip info (selector/tag/ukuran). Klik → **salin
  JSON** (tag/id/class, rect, dataset, style terpilih).
- Panel diagnosa (`#dbg-panel`): tabel semua atribut ("show all"), versi, tema,
  route, jumlah node, ringkasan API, memori.
- Pass-through untuk `[data-debug-ui]`, sidebar, topbar, modal. Tidak aktif saat print.

---

## 13 Theme Presets {#s13}

> Ringkasan: 12 preset tema, token, picker, validasi, gallery.

### 13.1 Manifest {#s13-1}

Setiap tema wajib berbeda ≥ 4 dari 6 sumbu: palette, gradient, texture,
typography, shape, motion. Validator menolak tema yang hanya mengganti aksen.
Manifest: `theme/themes.json`.

### 13.2 12 tema {#s13-2}

| # | Tema | Mode | Ciri |
|---|---|---|---|
| 1 | Nimbus Soft (default) | light | radius besar, shadow lembut, accent #5B6CF0 |
| 2 | Corporate Steel | light | radius kecil, border tegas, accent baja |
| 3 | Editorial | light | serif, radius 0, halftone |
| 4 | Terracotta Kiln | light | hangat, grain, serif |
| 5 | Sage Grid | light | hijau, pola grid |
| 6 | Arctic Frost | light | dingin, border tipis |
| 7 | Rosé Pine Dawn | light | muted, kontras lembut |
| 8 | Midnight Indigo | dark | indigo, glass, glow |
| 9 | Carbon Tech | dark | grafit, mono, radius kecil |
| 10 | Obsidian Lime | dark | hitam, lime, grain |
| 11 | Plum Velvet | dark | aubergine, serif mewah |
| 12 | Nord Fjord | dark | palet Nord, tenang |

Default light = Nimbus Soft; cetak = Editorial.

### 13.3 Token contract {#s13-3}

```
warna     --bg --bg-2 --surface --surface-2 --surface-3
teks      --ink --ink-muted --ink-faint --selection
garis     --line --line-strong --focus
aksi      --accent --accent-2 --on-accent
gradien   --grad-hero --grad-accent --grad-sheen
bayangan  --shadow --shadow-lift --glow
tekstur   --grain --pattern --pattern-opacity
bentuk    --radius --radius-sm --border-w --scrollbar
tipografi --font-head --font-body --font-mono --tracking-head --weight-head
gerak     --dur --dur-fast --ease --lift --reveal-y --sheen --aurora-speed
```

Komponen dilarang memakai warna mentah; warna dipetakan dari tema.

### 13.4 Pemetaan token {#s13-4}

`--color-primary` → `--accent` (via `theme/bridge.css`), `--color-base-100` → `--bg`, `--color-base-200` → `--surface`,
`--color-base-content` → `--ink`, dst.


### 13.5 Picker & persist {#s13-5}

Pemilih tema di topbar; ganti tema tanpa flash (script inline); persist via KV
(`zigma-theme`); event `zigma:theme` memicu redraw chart.

### 13.6 Validasi {#s13-6}

`prdgen` cek token lengkap, kontras (ink/bg ≥ 4.5, on-accent/accent ≥ 3,
focus/bg ≥ 3), dan aturan 6 sumbu. Gagal → build gagal.

### 13.7 Theme Gallery {#s13-7}

Lampiran E merender 12 kartu live (warna, gradient, tombol, deskripsi) + tombol
"Use this theme".

---

## 14 Motion System {#s14}

> Ringkasan: lapis animasi, token, katalog, guardrail, degradasi, anggaran.

### 14.1 Lapis & library {#s14-1}

CSS native + View Transitions API. Tanpa library animasi eksternal (Motion/GSAP/
anime/Lottie) dan tanpa morph engine.

### 14.2 Token gerak {#s14-2}

`--dur`, `--dur-fast`, `--ease`, `--ease-spring`, `--lift`, `--reveal-y`,
`--sheen`, `--aurora-speed`. Nilai berbeda per tema.

### 14.3 Katalog animasi {#s14-3}

1 theme switch, 2 hero aurora, 3 section reveal, 4 KPI count-up, 5 baris tabel,
6 chip filter, 7 drawer, 8 skeleton, 9 hover sheen, 10 perubahan angka,
11 TOC indicator, 12 toast, 13 grafik masuk (bar tumbuh/line menggambar),
14 panel buka/tutup (ringankan/tampilkan), 15 view transition SPA. Detail di Lampiran G.

### 14.4 Guardrail {#s14-4}

Hanya `transform`/`opacity`/`filter`; maksimal 2 motion bersamaan; tanpa parallax,
particle, cursor trail; tabel > 200 baris tanpa stagger per baris.

### 14.5 Degradasi & reduced-motion {#s14-5}

`prefers-reduced-motion` mematikan semua; pause saat tab tidak aktif; perangkat
lemah mematikan aurora & sheen; View Transitions tidak ada → crossfade.

### 14.6 Anggaran performa {#s14-6}

JS ≤ 30 KB gzip, CSS ≤ 18 KB gzip, paint < 1 dtk / < 2 dtk, CLS < 0.1, long task
< 50 ms.

---

## 15 Keamanan & Batas {#s15}

> Ringkasan: model ancaman lokal, proteksi request, batas import/export.

### 15.1 Model ancaman lokal {#s15-1}

Aplikasi melayani HTTP di loopback. Ancaman: halaman web asing menembak endpoint
lokal (CSRF/DNS rebinding), file import jahat, export yang dieksekusi spreadsheet.

### 15.2 Host / Origin / token sesi {#s15-2}

Cek header `Host` hanya `127.0.0.1`/`localhost`; tolak `Origin` asing; token sesi
acak (dari `zigma.port`) wajib untuk mutasi.

### 15.3 Keamanan import {#s15-3}

Batas ukuran/baris/rasio dekompresi; validasi tipe sel; tidak mengeksekusi formula
dari file; hanya membaca nilai.

### 15.4 Keamanan export {#s15-4}

CSV injection disanitasi (`=`, `+`, `-`, `@` diberi prefix `'`); XLSX tidak memuat
makro; nama file dibersihkan.

### 15.5 Batas resource {#s15-5}

Lihat NFR-701..703.

### 15.6 Penanganan file rusak {#s15-6}

File rusak/terpotong → pesan `BAD_FORMAT`; tidak membuat baris setengah jadi.

---

## 16 Build & Rilis {#s16}

> Ringkasan: artefak, perintah, guard glibc, checksum, CI, tanpa container.

### 16.1 Artefak {#s16-1}

`bin/V<versi>/zigma-go_V<versi>_linux-amd64`, `…_portable.exe`, `sha256sums.txt`.

### 16.2 Perintah build {#s16-2}

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=amd64 go build -trimpath -buildvcs=false \
  -ldflags '-s -w -X main.BuildStamp=<stamp>' -o bin/...linux-amd64 .

CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build -trimpath -buildvcs=false \
  -ldflags '-H=windowsgui -s -w -X main.BuildStamp=<stamp>' -o bin/...portable.exe .
```

### 16.3 Guard glibc {#s16-3}

`file` → statically linked; `ldd` → not a dynamic executable; `go version -m` →
`CGO_ENABLED=0`. Gagal → build dibatalkan.

### 16.4 Checksum {#s16-4}

`sha256sum` untuk tiap artefak; disertakan di rilis.

### 16.5 CI guard {#s16-5}

`go vet`; `go test ./...`; build dua
platform; verifikasi guard glibc.

### 16.6 Tanpa container {#s16-6}

Tidak memakai Docker/Podman untuk build desktop (ADR 0002).

### 16.7 Penomoran versi {#s16-7}

`version.go` satu sumber; tiap perubahan berarti naik versi; tag + GitHub Release.

---

## 17 Acceptance & Testing {#s17}

> Ringkasan: angka wajib cocok, jenis test, regresi visual, non-fungsional, DoD.

### 17.1 Golden fixture {#s17-1}

Target uji = sheet **`AFTER`**. Import `excel/mutasi.xls`: hasil dibandingkan
nilai-per-nilai dengan `AFTER` — 150 baris × 10 kolom + blok 8 KPI (153–160).
Σ `Saldo Akhir` 269.453 dus, Σ `Total P` 2.279 pallet, kapasitas 4.341,08,
estimasi 38,004458… hari (hitung penuh). `PERHITUNGAN` hanya penjelasan, bukan target. Seluruh
file: 1.643 baris data, Σ `Saldo Akhir` 2.159.240.

### 17.2 Unit & table-driven {#s17-2}

Parser (baris `Total`, kosong, kolom kurang, koma desimal, unicode); `ceil`;
normalisasi ukuran; identitas saldo; guard divide-by-zero.

### 17.3 API contract {#s17-3}

Setiap endpoint punya test; kode error stabil; pagination & filter benar.

### 17.4 UI end-to-end {#s17-4}

Import → tabel → filter → drawer → parameter → export; keyboard & screen reader
dasar.

### 17.5 Visual regression {#s17-5}

5 tema kunci (Cream, Grey, Onyx, Cobalt, Editorial) × 2 bahasa × 3 viewport.

### 17.6 Non-functional check {#s17-6}

Ukuran JS/CSS; kontras tema; `ldd` statis; offline (tanpa request eksternal);
reduced-motion bersih.

### 17.7 Definition of done {#s17-7}

Semua FR P0 lulus; golden cocok persis; dua format import identik; export XLSX
sama setelah recalc; build dua platform; PRD/README/CHANGELOG diperbarui.

### 17.8 Acceptance v0.6.1 {#s17-8}

- Import file bernama acak berhasil; layout beda ditolak dengan diff kolom + daftar sheet.
- Registry layout `v1` cocok persis angka emas; penambahan `v2` tidak mengubah inti.
- Arsip terkunci tak bisa diubah/dihapus/dipindah; unlock tercatat audit.
- Duplikat deep copy independen; soft delete bisa direstore; hard delete hanya dari Sampah.
- Export XLSX: 4 sheet, formula hidup, dropdown parameter bekerja, recalc sama angka emas.
- Backup `.zgb` → restore identik (baris, Σ Saldo Akhir, Σ Total P); checksum rusak ditolak.

### 17.9 Acceptance multi-cell, seleksi & grafik {#s17-9}

- Fixture sintetis `testdata/multicell.xlsx`: Σ per cell == grand total; group-by subtotal konsisten.
- Import `BEFORE` menghasilkan `AFTER` identik (150×10 + 8 KPI), dibandingkan nilai.
- Tiga konstanta sheet (`54`, `41`, `164`) terhitung; `G168`/`L168` cocok; `Estimasi Penuh` 38,186666…; `Pemasukan Bersih` 13,2589… (kartu 13).
- Ubah `isi pallet`/alokasi/`total baris` → 8 KPI berubah; tanpa perubahan kembali sama.
- Default seleksi kosong = semua cell; cell terlewat hilang dari KPI dan export.
- Grafik identik angka tabel; ikut filter + seleksi; 100% stacked benar; animasi mati saat reduced-motion.

### 17.11 Acceptance v0.6.1 {#s17-11}

- SPA offline penuh; tabel fallback berfungsi.
- Heatmap kanvas beranimasi; reduced-motion langsung; tabel fallback ada.
- CSV mode combined memuat `Cell`.

### 17.12 Acceptance v0.6.1 {#s17-12}

- Export `combined` vs `per-cell` menghasilkan angka sama; folder zip valid + sha256.
- Tren periode muncul dengan ≥2 arsip; what-if mengubah hari/bersih tanpa menyimpan.
- Heatmap cell×ukuran benar; reduced-motion mematikan animasi.
- SPA offline penuh; tanpa CDN; `ldd` statis.
- `go test ./...`, guard glibc, `prd/build.sh check`, CI hijau.

### 17.14 Acceptance v0.14.2 {#s17-14}

- Opsi sheet XLSX: dropdown `Sheet` di depan kedua tombol; default `Semua cell turun`.
- `sheet=cell` → `report.xlsx` = satu sheet per cell + sheet `TOTAL` (Grand Total);
  `report.plain.xlsx` = satu sheet per cell, 13 kolom + freeze + autofilter.
- Nama sheet aman Excel: `: \ / ? * [ ]` dibuang, cap 31 rune, unik case-insensitive
  (tabrakan → sufiks `-2`); workbook tanpa baris tetap punya satu sheet.

### 17.15 Acceptance v0.15.0–v0.16.5 {#s17-15}

- Matriks `CellSizeRows` + `CellTotalRows` wajib konsisten; impor dengan Σ baris
  ukuran melebihi total ditolak dengan pesan per cell.
- Nilai RNG bertanda bisa dihapus massal; badge topbar = jumlah nilai tersimpan.
- Eksplorasi Data default **OR**: dua filter `contains` menghasilkan gabungan
  baris; mode AND menghasilkan irisan; `logic` tersimpan setelah reload.
- Profil Parameter punya dua tab; tab *Edit* menyimpan ke arsip, tab *Template*
  menyimpan ke profil; tidak ada tabel nilai global.
- Import memakai template: pilih file → matriks & parameter per cell terisi →
  import → kapasitas arsip baru terbaca (bukan 0) tanpa isi ulang.
- Laporan 20 cpi Letter 8×11 memakai 150 kolom (`wide` + sisa 23 ke Item Name);
  `TestSAkhirTidakTerpotong` dan `TestLayoutMemakaiSisaBudget` hijau; cpi 18/24
  diterima `validCPI` dan muncul di dropdown.
- Tombol mata KPI tampil di header Ringkasan walau pemilih arsip ada; menyembunyikan
  satu kartu mengubah label menjadi `n-1/total`.
- Pemilih arsip menampilkan `nama · awal – akhir` di topbar dan dropdown section.

### 17.17 Acceptance v0.17.1 {#s17-17}

- Halaman **Parameter** (template), editor **Arsip**, dan **Import** memakai
  editor terpadu: satu section, satu tabel per cell (Total baris per ukuran,
  dus/pallet, pallet/baris), preset + `−`/`+`, lock, RNG; `render_check`
  menolak section matriks lama.
- Tombol "Terapkan profil ke cell" dengan profil tanpa parameter: TIDAK ada
  toast error "Profil terpilih belum punya parameter" — cell terbuka kosong
  untuk diisi; simpan tetap jalan.
- Import: centang "Simpan parameter sebagai profil baru" + nama → profil baru
  muncul di daftar profil halaman Parameter; arsip hasil import membuka editor
  dengan parameter tersebut (provenance terisi).
- Tombol KPI di header Ringkasan tampil sebagai ikon mata saja; angka/label
  hanya di tooltip; fungsi sembunyikan kartu tetap bekerja.

### 17.16 Acceptance v0.17.0 {#s17-16}

- Import arsip baru dengan template → buka halaman **Arsip** → tombol
  **Parameter** per baris → editor terbuka dengan field terisi dari snapshot
  arsip (matriks cell×ukuran, parameter per cell, nama profil sumber).
- Simpan di editor → `PUT /archives/{id}/params` mengirim `params` +
  `profile_id`/`profile_name`; buka ulang editor → nilai balik apa adanya
  (snapshot "nancap"); arsip lama tanpa snapshot terbaca kosong tanpa error.
- Halaman **Parameter** tanpa tab "Edit Parameter": hanya CRUD profil
  (simpan sebagai profil, update, muat, clone, rename, hapus), matriks
  template, "Parameter per cell (template)", dan struktur 32 kolom.
- Arsip terkunci: PUT params dibalas `403 arsip terkunci — buka kunci dulu`
  (`TestPutParamsRejectsLocked`); snapshot tidak berubah; editor menampilkan
  badge 🔒; GET tetap boleh.
- `tools/render_check.cjs`: params tanpa `data-tab`, tombol `data-params`
  ada di halaman Arsip, `ArsipParams.open` tersedia.

### 17.13 Acceptance v0.14.1 {#s17-13}

- Laporan 9 kolom (tanpa `Cell` di baris data): `Item Name · M · Lot · S.Awal · HP ·
  Spb · T.in · T.Out · S.Akhir`; nama item ±42 char tidak terpotong di preset
  `wide` (item 61).
- Margin rapat: Letter 8×11 = 7,5", Letter 8½×11 = 8,0", A4 = 7,77"; cpi
  10/12/13/15/17/20 (default 17). 17 cpi + Letter 8×11 → `wide` (127); 15 cpi →
  `normal` (111); 13 cpi → `compact` (96); 12 cpi → `elite` (90); 10 cpi →
  `dua-baris` (70). Tak ada baris melewati budget; baris angka 10 cpi = 65 char
  rata kanan ke kolom 70.
- Header kolom tampil di halaman pertama + diulang tiap halaman; halaman dipisah
  `\f\n`; `Sub Total` sejajar kolom dengan baris data (angka di kolom sama).
- Tombol Test: `GET /api/v1/report.test.txt` + `POST /api/v1/report/test-print`
  (2 baris sintetis, tanpa arsip); tanpa printer → 409.
- Cetak lewat modal konfirmasi y/n (printer, kertas, cpi, garis, cell) sebelum
  POST; portrait terkunci hanya untuk cetak RAW.
- Port dipakai proses lain → dihentikan paksa tanpa dialog; proses sistem
  (PID ≤ 4 / session 0 / SYSTEM) tidak pernah dimatikan.
- Eksplorasi: buka unfiltered; Apply / Tampilkan semua / Reset semua (y/n);
  klik sel → popover tambahkan filter (contains/eq/empty) lalu Apply; export
  memakai filter yang berlaku.
- Export .pdf: Courier base-14, font otomatis = lebar cetak/(0,6×kolom), margin
  0,05–1,5", orientasi portrait/landscape, footer nomor halaman; pratinjau modal
  + iframe + kontrol; dua tombol XLSX (`LAPORAN` berhias & `DATA` plain 13 kolom).
- Nama file `Mutasi_<cell>_<dd-mm-yy>[_plain].<ext>`; `sanitize()` membuang
  `: * ? " < > |`; `filename*=` UTF-8; `dl=0` inline / `dl=1` attachment.

### 17.10 Acceptance workspace {#s17-10}

- Tiga panel penuh terbuka < 2 dtk; virtual scroll 60 fps.
- Snippet = 0 node baris (terukur); `Ringankan`/`Tampilkan` manual; **tanpa auto-unmount**.
- Indikator DOM akurat (node per panel + total).
- Linked filter & scroll tepat; cross-highlight baris sepadan via `source_row`.
- Render ulang memulihkan state (scroll, sort, filter, kolom, baris terbuka).
- `PERHITUNGAN` tersembunyi default; toggle berfungsi.

---

## 18 Milestone {#s18}

> Ringkasan: urutan kerja dan kriteria keluar tiap milestone.

### 18.1 M0 Fondasi {#s18-1}

Repo, README + badge, `.gitignore`, `theme/`, `testdata/golden.json`, ADR, skeleton
`prd/` + `prdgen`, pin HTML/CSS/JS. Keluar: repo ter-push, tema tervalidasi, PRD v0.7.0
terbit.

### 18.2 M1 Importer {#s18-2}

`importer` `.xls`/`.xlsx`, deteksi magic bytes, buang baris `Total`. Keluar: kedua
format 1.643 baris identik.

### 18.3 M2 Kalkulasi & store {#s18-3}

`calc` + `store` + skema DB + golden test. Keluar: FG21 cocok persis.

### 18.4 M3 API & UI {#s18-4}

API `/api/v1`, SPA (index+js), layout + tabel, sidebar, tema + motion. Keluar: filter
1.643 baris halus.

### 18.5 M4 Ringkasan & export {#s18-5}

KPI, rekap ukuran, laporan kualitas, export CSV/XLSX. Keluar: export valid.

### 18.6 M5 Parameter & audit {#s18-6}

Parameter UI, validasi alokasi, audit log, backup. Keluar: perubahan tercatat.

### 18.7 M6 Build & rilis {#s18-7}

`build.sh` dua platform + guard + checksum; CI; tag `v0.14.2`. Keluar: binary statis
jalan di Ubuntu 20.04.

### 18.8 Kriteria keluar per milestone {#s18-8}

Tiap milestone: `go test ./...` hijau, guard build (bila menyentuh build), PRD/
README/CHANGELOG diperbarui.

### 18.9 Dependency graph {#s18-9}

M0 → M1 → M2 → M2.5 → (M3, M3.5, M4) → M4.5 → M5 → M6. M7 (Android) terpisah.

### 18.10 M2.5 Archive tree {#s18-10}

Skema `archives` + migrasi, CRUD folder/arsip, lock/unlock, soft delete, duplikat
deep copy. Keluar: arsip terkunci tak bisa diubah; duplikat independen.

### 18.11 M3.5 Multi-cell, seleksi cell & grafik {#s18-11}

Filter/group-by cell, matriks cell×ukuran, seleksi cell (hitung + export), sistem
grafik ECharts + chart picker, workspace BEFORE+AFTER dengan snippet/focus/tiled/tabs,
`Ringankan`/`Tampilkan` manual + indikator DOM. Keluar: Σ cell terpilih == grand
total; grafik == angka tabel; 3 panel penuh < 2 dtk; unrender manual terukur.

### 18.13 M7 Laporan mutasi, eksplorasi data & cetak native {#s18-13}

Renderer dot-matrix per cell + preset kertas × font, cetak RAW native (winspool
Windows / CUPS Linux), sheet `LAPORAN`, filter multi-baris AND untuk eksplorasi,
tombol mata KPI. Keluar: tak ada baris > budget preset; header kolom diulang tiap
halaman; tanpa printer dialihkan ke Export .xlsx; filter token urutan bebas & AND
lulus test; `go test ./...` hijau.

### 18.12 M4.5 Export XLSX berformat & backup/restore {#s18-12}

Export XLSX (4 sheet, formula, coloring, interaktif), `.zgb` + backup DB,
restore dengan verifikasi sha256. Keluar: export recalc sama angka emas;
restore identik.

---

## 19 Risiko {#s19}

> Ringkasan: risiko teknis, data, UX, build, dan mitigasinya.

### 19.1 Teknis {#s19-1}

| Risiko | Mitigasi |
|---|---|
| `xlsReader` tua (`go 1.13`) | Pin versi; golden test; fallback parser BIFF di atas `mscfb` |
| Formula XLSX tidak recalc | `fullCalcOnLoad`; mode nilai; nyatakan di UI |

| Binary besar (~20–25 MB) | Wajar untuk offline; pantau anggaran |
| Layout ERP berubah (`mutasiv2`) | Registry layout; tolak dengan diff; tambah layout baru tanpa ubah inti |
| ECharts tidak punya animasi bawaan | Animasi entry via rAF + `setData(..., false)`; mati saat reduced-motion |
| Virtual scroll salah hitung tinggi baris | Ukur tinggi baris saat render; fallback paging bila gagal |
| ECharts bocor setelah swap | `destroy()` eksplisit pada `SPA:beforeSwap`; uji ≥10 swap |

### 19.2 Data {#s19-2}

| Risiko | Mitigasi |
|---|---|
| Baris tidak konsisten (baris 71) | Tandai, jangan diam |
| File ERP kotor | Laporan kualitas + batas + pesan jelas |
| Duplikat item+lot | Deteksi & tandai |

### 19.3 UX {#s19-3}

| Risiko | Mitigasi |
|---|---|
| Tabel besar terasa lambat | Paging + virtual; tanpa stagger di >200 baris |
| 12 tema membingungkan | Default `System`; picker dikelompokkan light/dark |
| Animasi mengganggu | Reduced-motion; guardrail anggaran |

### 19.4 Build & distribusi {#s19-4}

| Risiko | Mitigasi |
|---|---|
| Binary menyentuh glibc | Guard wajib di `build.sh` |
| Windows WebView2 tidak ada | Fallback browser default |
| Toolchain HTML/CSS/JS tidak ada saat build | Generated committed |

### 19.5 Tabel mitigasi {#s19-5}

Semua risiko di atas dipantau; risiko tinggi wajib punya test atau guard otomatis
sebelum rilis.

---

## 20 Keputusan Tertunda {#s20}

> Ringkasan: hal yang sengaja belum dikunci; dibuka hanya bila ada kebutuhan.

### 20.1 Android {#s20-1}

Pilihan: PWA, Go→WASM PWA, WebView shell + Go core, atau native. Fase terpisah.

### 20.2 Server & ERP Vue {#s20-2}

Hanya pengetahuan; lihat Lampiran F. Tidak dikerjakan di v1.

### 20.3 Grafik tren {#s20-3}

`ECharts` ditunda ke v1.1; v1 memakai sparkline SVG.

### 20.4 Font {#s20-4}

Tetap stack sistem. Font kustom ditinjau bila identitas tema menuntut.

### 20.5 Bahasa aplikasi {#s20-5}

UI Indonesia di v1; English menyusul bila dibutuhkan.

### 20.6 Multi-tenant {#s20-6}

Tidak dipertimbangkan sampai ada kebutuhan SaaS nyata.

### 20.7 Layout `v2` {#s20-7}

Kolom tambahan pada `mutasiv2.xls/xlsx` didaftarkan sebagai layout baru di
registry; inti tidak diubah. Format grup otomatis di luar `YYYY/MM` juga ditunda.

### 20.8 Grafik & tren {#s20-8}

Tren lintas periode (butuh ≥2 arsip) = P1. Donut/gauge tidak ada di ECharts;
digantikan 100% stacked + bar ambang. Plugin heatmap diuji di M3.5.

### 20.10 CRUD folder manual {#s20-10}

Buat/pindah/hapus folder manual (perlu endpoint `POST /api/v1/archives`) — ditunda.

### 20.11 Paging server-side {#s20-11}

Paging/sort tabel di sisi server (`?page=&sort=&dir=`) — ditunda (data uji kecil).

### 20.12 Rumus fungsi eksotis {#s20-12}

Fungsi jarang (mis. `DGET`, `VLOOKUP` array, `INDEX` bertingkat) ditampilkan
sebagai teks apa adanya; evaluator penuh belum diperlukan.

### 20.9 Kolom tanggal baris {#s20-9}

Filter baris per tanggal ditunda sampai layout `v2` menambah kolom tanggal;
saat ini periode hanya metadata arsip. Karena itu **Periode di Laporan Mutasi
Stock murni label judul** (date picker), bukan filter baris.

---

## Lampiran A — Peta 100 Improvement {#a}

> Ringkasan: 100 usulan lama dipetakan ke prioritas dan milestone.

### A.1 Metode prioritas {#a-1}

P0 = wajib v1; P1 = setelah core; P2 = backlog. Setiap item dipetakan ke `FR`/`NFR`.

### A.2 P0 {#a-2}

Import benar (format, baris `Total`, periode), kalkulasi golden, tabel + filter +
wildcard + paging, drawer, KPI + rekap, kualitas data, parameter + validasi,
export XLSX berformat, port lifecycle, tema + kontras, keamanan request, batas
import, build dua platform, PRD/README/CHANGELOG, **archive tree + lock + soft
delete + duplikat**, **backup/restore `.zgb`**, **multi-cell filter/group-by +
seleksi cell**, **grafik ECharts user-pilih**, **workspace BEFORE+AFTER + ringankan
manual + indikator DOM**.

### A.3 P1 {#a-3}

Hash file, replace/append, rekap merek, chips, copy TSV, keyboard nav, saldo
negatif/duplikat, export laporan kualitas, preset parameter, metadata export,
audit log, backup, view transition, deep link tema.

### A.4 P2 {#a-4}

Highlight pencarian, ambang okupansi, what-if slider, zip semua cell, print/PDF,
count-up, ambang peringatan, preset parameter tambahan.

### A.5 Matriks milestone {#a-5}

M0→fondasi, M1→import, M2→kalkulasi, M3→API/UI/tema, M4→ringkasan/export,
M5→parameter/audit, M6→build/rilis.

---

## Lampiran B — Angka Emas {#b}

> Ringkasan: angka wajib cocok. Sumber tunggal `testdata/golden.json`.

### B.1 Seluruh file {#b-1}

1.643 baris data; Σ `Saldo Akhir` 2.159.240; baris `Total` file 2.159.154.

### B.2 Cell FG21 {#b-2}

150 baris, Σ 269.453 dus, Σ 2.279 pallet, kapasitas 4.341,08, estimasi 38,004458… hari (hitung penuh).

### B.3 Toleransi {#b-3}

Default 0; tidak ada toleransi pembulatan.

### B.4 Pengecualian {#b-4}

Baris 71 (`K OAKWOOD CREAM`, lot `42K`): file menulis 86, hitungan 0; aplikasi
memakai 0 dan menandai.

### B.5 Target `AFTER` + 8 KPI + turunan {#b-5}

Target uji = sheet `AFTER` (150 baris × 10 kolom + blok KPI 153–160). Nilai emas:
Σ `Saldo Akhir` 269.453 dus · Σ `Total P` 2.279 pallet.

| KPI | Nilai |
|---|---|
| Total Kapasitas (Pallet) | 4.341,08 |
| Terisi (Pallet) | 2.279 |
| Rata - Rata HP (Pallet) | 54,2589… (kartu 54) |
| Rata - Rata Pengambilan (P) | 41 |
| Kapasitas Tersedia (P) | 2.062,08 |
| Estimasi Penuh (Hari) | 38,004458… |
| Pemasukan Bersih (P) | 13,2589… (kartu 13) |
| Total Baris | 164 (parameter) |

Turunan blok 161–168 (penjelasan): `G168 = 54,2589…`, `L168 = 41`.

---

## Lampiran C — Data Dictionary 32 Kolom BEFORE {#c}

> Ringkasan: arti tiap kolom dan tandanya pada identitas saldo.

### C.1 Identitas {#c-1}

`Io Id`, `Nama Unit`, `Nama Cell`, `Io Value`, `Sub Io Id`, `At Id`, `Item Code`,
`Item Name`.

### C.2 Master {#c-2}

`M` (merek), `T` (jenis tile), `Ukuran`, `Lot Number`.

### C.3 Angka {#c-3}

`Saldo Awal`, `Receipt Hasil Produksi`, `Inter Org In`, `Inter Org Out`,
`Issuing`, `Hasil Produksi`, `Koreksi Hasil Produksi`, `Pemakaian Produksi`,
`Koreksi Pemakaian Produksi`, `Transfer Hasil Produksi`, `Bpb`, `Bpr`,
`Adjustment`, `Spb`, `Tac In`, `Tac Out`, `Ship Confirm`, `Other`, `Saldo Akhir`.

### C.4 Tanda & kolom nol {#c-4}

Kurang: `Inter Org Out`, `Issuing`, `Pemakaian Produksi`. Sisanya tambah (`Bpr`
termasuk +). 11 kolom selalu 0 di fixture tetapi tetap dibaca.

---

## Lampiran D — Glosarium {#d}

> Ringkasan: istilah kunci.

| Istilah | Arti |
|---|---|
| BEFORE | Sheet ekspor mentah ERP |
| AFTER | Format target hasil olahan |
| Cell | Gudang/zona (FG21…FG37) |
| Total P | Jumlah pallet baris |
| Standar isi | Dus per pallet per ukuran |
| Alokasi baris | Persentase baris gudang per ukuran |
| Golden | Angka acuan yang wajib cocok |
| Sum bu | Sumber tunggal token tema |

---

## Lampiran E — Theme Gallery (12 tema) {#e}

> Ringkasan: 12 preset tema live. Klik "Use this theme" untuk mencoba.

[[THEME_GALLERY]]

---

## Lampiran F — Integrasi ERP Vue {#f}

> **INFORMATIONAL — NOT IN SCOPE.** Tidak dikerjakan di v1. Hanya pengetahuan
> bila suatu hari diperlukan.

### F.1 Model integrasi {#f-1}

API-first (Vue memanggil `/api/v1/*`), reverse proxy same-origin, atau iframe
(tidak disarankan).

### F.2 Prasyarat bila diaktifkan {#f-2}

API versioned, base path configurable, auth slot, waktu UTC, tanpa URL absolut.

### F.3 Catatan teknis {#f-3}

SQLite single-writer; Postgres bila multi-user; HTML/CSS/JS/SPA tidak dipakai Vue.

---

## Lampiran G — Motion Catalogue {#g}

> Ringkasan: 15 animasi, durasi/easing per tema, dan fallback.

### G.1 Tabel animasi {#g-1}

| # | Animasi | Trigger | Properti |
|---|---|---|---|
| 1 | Theme switch | ganti tema | clip-path/crossfade |
| 2 | Hero aurora | halaman | transform |
| 3 | Section reveal | scroll | opacity, transform |
| 4 | KPI count-up | load | rAF |
| 5 | Baris tabel | render/filter | opacity, transform |
| 6 | Chip filter | tambah/hapus | transform |
| 7 | Drawer | buka | transform, opacity |
| 8 | Skeleton | loading | background-position |
| 9 | Hover sheen | hover | transform, opacity |
| 10 | Perubahan angka | update | background |
| 11 | TOC indicator | scroll | transform |
| 12 | Toast | notifikasi | transform, opacity |
| 13 | Grafik masuk | data siap | transform (rAF) |
| 14 | Panel buka/tutup | ringankan/tampilkan | transform, opacity |
| 15 | Transisi view/route | navigasi | View Transitions |

### G.2 Durasi/easing per tema {#g-2}

Mengikuti token `--dur`, `--dur-fast`, `--ease` tiap tema (Cream 600ms, Grey
180ms, Editorial 120ms, Carbon 150ms, dst.).

### G.3 Fallback {#g-3}

View Transitions tidak tersedia → crossfade; reduced-motion → instan.

---

## Lampiran H — ADR Ringkas {#h}

> Ringkasan: keputusan arsitektur yang mengikat.

### H.1 SPA plain HTML/CSS/JS {#h-1}

Lihat `docs/adr/0005-ui-plain-html-css-js.md`.

### H.2 Tanpa Docker/Podman {#h-2}

Lihat `docs/adr/0002-no-docker-static-build.md`.

### H.3 Tanpa Mojo {#h-3}

Lihat `docs/adr/0003-no-mojo.md`.

### H.4 Tanpa shadcn {#h-4}

Lihat `docs/adr/0004-no-shadcn.md`.

---

## Lampiran I — Diagram Index {#i}

> Ringkasan: daftar gambar (PNG) dan SVG sumbernya.

### I.1 Daftar {#i-1}

| Gambar | Sumber | Dipakai di |
|---|---|---|
| architecture | architecture.svg | §9 |
| data-flow | data-flow.svg | §9.7 |
| port-lifecycle | port-lifecycle.svg | §6.9 |
| erd | erd.svg | §10.2 |
| layer-stack | layer-stack.svg | §13/§14 |
| import-states | import-states.svg | §6.1/§12.4 |
| milestone | milestone.svg | §18 |
| theme-grid | theme-grid.svg | §13.2 |
| cover | cover.svg | halaman 1 |
| archive-tree | archive-tree.svg | §6.16 |
| xlsx-anatomy | xlsx-anatomy.svg | §6.7 |
| cell-analytics | cell-analytics.svg | §6.18/§6.20 |
| workspace-layout | workspace-layout.svg | §6.21/§12.12 |

**Gambar.** Sumber SVG ada di `img/src/`, PNG di `img/`.

![Cover ZIGMA](img/cover.png)

![Arsitektur ZIGMA](img/architecture.png)

![Alur data BEFORE ke AFTER](img/data-flow.png)

![Port lifecycle](img/port-lifecycle.png)

![Entity relationship](img/erd.png)

![Layer stack UI](img/layer-stack.png)

![Import state machine](img/import-states.png)

![Milestone](img/milestone.png)

![14 theme presets](img/theme-grid.png)

![Archive tree](img/archive-tree.png)

![Anatomi XLSX export](img/xlsx-anatomy.png)

![Analitik per cell](img/cell-analytics.png)

![Tata letak workspace](img/workspace-layout.png)

### I.2 Format {#i-2}

PNG @2x, latar transparan bila cocok, total < 1,5 MB, tanpa URL eksternal.