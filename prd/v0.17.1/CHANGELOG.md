# Changelog PRD

## [v0.17.1] — 2026-11-20

### Ditambahkan
- §6.6 Parameter: **editor terpadu satu section** (FR-615 — `U.cellParamsEditor`,
  satu tabel per cell: Total baris per ukuran + dus/pallet + pallet/baris),
  menerapkan profil membaca `CellProfiles[cell]` tanpa memblokir cell kosong
  (FR-616), import **simpan parameter sebagai profil baru** (FR-617), tombol
  KPI **ikon mata saja** (FR-618).
- §1.7: papan status Done v0.17.1 (E27..E30).
- §17.17: acceptance v0.17.1.

### Diperbaiki
- Versi dokumen, tanggal, badge, dan rujukan berkas disamakan ke `v0.17.1`
  (aplikasi `0.17.1`); folder disalin dari `prd/v0.17.0/`.

## [v0.17.0] — 2026-11-20

### Ditambahkan
- §6.6 Parameter: parameter **nancap di arsip** — editor parameter arsip
  dipindah ke halaman **Arsip** (tombol `Parameter` per baris → modul
  `web/js/arsip-params.js`); FR-602 diperbarui (halaman Arsip, field dari
  snapshot), FR-609 diganti (halaman Parameter CRUD-only), FR-614 baru
  (PUT params ditolak `403` saat arsip terkunci + badge 🔒).
- §1.7: papan status Done v0.17.0 (E24 editor parameter arsip di halaman
  Arsip, E25 halaman Parameter CRUD-only, E26 lock menahan PUT params).
- §11.2: endpoint `GET/PUT /api/v1/archives/{id}/params` dicantumkan
  (snapshot + provenance, PUT 403 bila terkunci).
- §17.16: acceptance v0.17.0.

### Diperbaiki
- Versi dokumen, tanggal, badge, dan rujukan berkas disamakan ke `v0.17.0`
  (aplikasi `0.17.0`); folder `img/` dan aset disalin dari `prd/v0.16.5/`.

## [v0.16.5] — 2026-11-16

### Ditambahkan
- §6.30 Eksplorasi Data: logika gabung **OR/AND** (default OR) lewat dropdown
  *Cocokkan*, tombol *Tambah contains*, param API `?logic=or|and`; FR-3003
  diperbarui + FR-3012..FR-3014.
- §6.29 Laporan: **cpi 18 & 24** (FR-2922) dan **pemakaian sisa budget** —
  `extra = inch×cpi − total` dialihkan ke Item Name (FR-2921, 20 cpi Letter
  8×11 item 59 → 82).
- §6.6 Parameter: **dua tab** Template Parameter / Edit Parameter (FR-609),
  **nilai global dihapus dari UI** (FR-610), override per cell (FR-611),
  validasi server (FR-612), provenance RNG (FR-613).
- §6.1 Import: template parameter mengisi matriks & parameter per cell
  (FR-116), section dipisah (FR-117), preset + tombol `−`/`+` (FR-118), hari
  periode diturunkan (FR-119).
- §6.28 FR-2807: tombol mata KPI wajib bertahan setelah pemilih arsip section.
- §1.7: papan status Done v0.15.0, v0.16.0, v0.16.1..v0.16.3, v0.16.4, v0.16.5
  (E1..E23).
- §11.2: endpoint `/api/v1/inspect`, `/api/v1/rng/destroy-all`; `/api/v1/rows`
  menyebut param `f=` berulang + `logic=`.
- §17.15: acceptance v0.15.0–v0.16.5.

### Diperbaiki
- Duplikasi blok pada dokumen v0.14.2 (paragraf & baris tabel FR-3008..3011,
  tabel Done v0.14.1 ganda) dibersihkan.
- Versi dokumen, tanggal, badge, dan rujukan berkas disamakan ke `v0.16.5`
  (aplikasi `0.16.5`).
- Folder `img/` disalin dari `prd/v0.6.1/img/` supaya diagram di Lampiran I
  kembali tampil (v0.14.2 tidak memuatnya).

## [v0.14.2] — 2026-11-02

### Ditambahkan
- §6.29 FR-2920: opsi sheet XLSX (`sheet=cell`) untuk kedua tombol — satu sheet
  per cell, `LAPORAN` + sheet `TOTAL`, nama sheet sanitize/dedupe; §11.2 param
  `sheet=`; §1.7 D27; §17.14 acceptance v0.14.2.

## [v0.14.1] — 2026-11-02

### Diubah
- §6.29 laporan: 9 kolom (tanpa `Cell` di baris data), margin rapat 7,5/8,0/7,77",
  cpi 10/12/13/15/17/20, preset `wide`/`normal`/`compact 96`/`elite 90`/`dua-baris 70`,
  header kolom halaman 1 + `\f\n`, `Sub Total` sejajar; FR-2913..2919 (tombol Test,
  guard y/n cetak, Export .pdf + pratinjau, dua tombol XLSX, pola nama file).
- §6.30 eksplorasi: buka unfiltered, draf vs berlaku, Apply / Tampilkan semua /
  Reset semua, klik sel → tambahkan filter; FR-3008..3011.
- §6.9 port: force kill tanpa dialog (FR-904); §1.7 D5 & Done v0.14.1 (D17..D26);
  §11.2 endpoint baru; §17.13 acceptance v0.14.1.

## [v0.14.0] — 2026-11-02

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


### Diubah (dokumen)
- **§1.7** papan status: **Done — v0.14.0** = laporan mutasi per cell, cetak native
  dot-matrix, preset kertas × font, eksplorasi data, tombol mata KPI, filter
  multi-kolom di API.
- **§5.1** scope v1 memuat laporan mutasi, eksplorasi data, tombol mata KPI.
- **§6.29** Laporan Mutasi Stock Per Cell (FR-2901..2912) dan **§6.30** Eksplorasi
  Data (FR-3001..3007); **§6.4** FR-408 tombol mata KPI.
- **§11.2** endpoint laporan & printer; **§12.2** item sidebar baru; **§12.7** cetak
  native + `@page` portrait; **§12.11** tombol mata di papan KPI.

## [v0.13.0] — 2026-11-02

### Ditambahkan
- **Matriks total baris per cell × ukuran** (`CellSizeRows`) — bisa diisi saat
  import dan diedit setelah import; satu cell boleh campuran ukuran. `Total Baris`,
  alokasi %, total per cell, dan kapasitas diturunkan dari matriks.
- **KPI ber-satuan eksplisit** — satuan `(Pallet)`, `(Hari)`, `(baris)`, `%`;
  kapasitas belum diketahui → `Tersedia`/`Okupansi`/`Estimasi Penuh` tampil `-`.
- Scope cell eksak: kapasitas mengikuti matriks cell terpilih.

### Diubah
- **§1.7** papan status: **Done — v0.13.0** = matriks cell×ukuran, KPI ber-satuan,
  hardcode kapasitas dibuang, scope cell eksak.
- Hardcode kapasitas dibuang: seed profil default kosong, import tanpa profil
  memakai ukuran file dengan nilai 0, inspect file hanya menandai kanonik/non-standar.
- Editor parameter: input alokasi % dihapus, diganti editor matriks cell × ukuran.

## [v0.11.0] — 2026-10-26

### Ditambahkan
- **§1.7** papan status **Done** diperbarui (R1–R14, D1–D2) untuk v0.11.0.
- Status baru: multi-arsip aktif + picker per section; `POST /api/v1/inspect`
  (ukuran terdeteksi dari file sebelum import); rekap per ukuran 13 kolom dengan
  Σ == total (semua ukuran dihitung); ukuran bersumber **Item Name**; parameter
  arsip terpisah dari profil + cepat isi 28/35; editor **Total baris per cell**
  dengan dropdown cell auto-eliminasi; seleksi cell sebagai dropdown persisten di
  Data & Mutasi; Workspace hanya `.tblwrap` yang scroll horizontal; animasi
  transisi section (hormat `prefers-reduced-motion`); sidebar tanpa badge arsip
  dengan collapse/expand animasi `max-width`; **jendela native Windows WebView2**
  + ikon taskbar ZIGMA; port tetap (bunuh zombie sendiri, rebind 3×).
- Okupansi diubah menjadi berbasis dus (`DusTotal/CapacityDus`, sesuai `N159`).
- `docs/rumus.md` §4.2 diperbaiki: `M155 = L155*15` (bukan `*35`); bug file
  `H155 = F155/35` (seharusnya `/15`) dan `H158`/`I158`/`J154` yang berupa
  **range** (bukan `SUM`) didokumentasikan.

### Todo tetap
- T1–T7 dari v0.10.0; tambah **T8**: ikon exe via resource `.syso` (windres)
  kini runtime `LoadImageW` + `WM_SETICON`.

## [v0.10.0] — 2026-10-24

### Ditambahkan
- **§1.7** papan status **Done** diperbarui (R1–R8) untuk v0.9.0.
- **§6.28 Ringkasan & KPI interaktif** (FR-2801..2806): sembunyikan KPI (gear),
  pembulatan per card (5 mode), scope cell multi (checkbox) untuk Ringkasan &
  Grafik, toggle mode rumus per section (hover + klik copy), klik sel menyalin
  rumus/lokasi cell (A1), export XLSX memuat kolom "Nama Cell" paling kiri.

## [v0.8.0] — 2026-10-23
- Database hub & import multi-format (§6.26), glow & aksesibilitas visual (§6.27).
