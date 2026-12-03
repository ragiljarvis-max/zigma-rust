# Changelog PRD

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
