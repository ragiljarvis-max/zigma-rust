# Changelog

Semua perubahan penting project ini dicatat di file ini.
Format mengikuti [Keep a Changelog](https://keepachangelog.com/), bahasa Indonesia.
Penomoran mengikuti [Semantic Versioning](https://semver.org/lang/id/).

Aturan: **setiap perubahan wajib memperbarui PRD + README (bila menyentuh
fitur/struktur/badge) + file ini.** Versi PRD (`prd/vX.Y.Z/`) dan versi aplikasi
berdiri sendiri.

## [2.0.0] — 2026-12-03

### Diubah
- **Port penuh Go → Rust**: seluruh backend Go (`main.go`, `server.go`, `store/`,
  `importer/`, `calc/`, `exporter/`, `handlers*.go`, `report*.go`, `escp2.go`,
  `print_*.go`, `paths.go`, `portinfo.go`, `portowner_*.go`, `idletrack.go`,
  `assets.go`, `about.go`, `version.go`, `window_windows.go`) digantikan modul
  Rust di `src/*.rs`. Semua file `.go` backend dihapus dari root repo.
  UI web (`web/`) tidak diubah dan tetap di-embed (kini via `rust-embed`).

### Ditambahkan
- **`build.sh`** — build dua artefak rilis: Linux amd64 (glibc ≤ 2.31 via
  `zig cc` wrapper `zcc231`) + Windows portable `.exe` GUI (`subsystem=windows`,
  tanpa jendela console, via gcc mingw cross dari `~/tools/root`). Membaca
  `VERSION` dari `Cargo.toml`, memaksa `CARGO_NET_OFFLINE` bila `vendor/` ada,
  membuat `sha256sums.txt`, dan menjalankan gate glibc + gate subsystem GUI.
  `bash build.sh test` menjalankan `cargo test` dengan wrapper yang sama.
- **`tools/glibc_floor.py`** — gate lantai glibc sebuah ELF (parse Verneed/
  Vernaux, bukan grep string). `build.sh` memanggang `--max 2.31` dan GAGAL bila
  binary butuh simbol glibc di atasnya.
- **`.cargo/`** — wrapper toolchain: `zcc231-rs` (CC Linux, buang `--target`
  triple Rust yang tak dikenal zig), `x86_64-w64-mingw32-gcc` (linker driver
  Windows → gcc-13-posix + jalur lib), `linux-shim/ar` (`zig ar`, host tanpa
  binutils), `win-shim/{ar,dlltool,windres}` (binutils mingw).
- **`UPSTREAM.md`** — commit upstream `zigma-go` yang jadi basis port + cara
  cek update (`git ls-remote`).
- **`README.md`** — badge shields.io (versi, license, Rust, platform, glibc
  floor 2.31, test 86+), tech stack, cara build/jalankan, struktur direktori.

### Dependensi
- axum 0.8, tokio 1, rusqlite 0.37 (`bundled`), calamine 0.26, rust_xlsxwriter
  0.79, rust-embed 8.

### Catatan
- 86 test hijau (`cargo test`), versi aplikasi `ZIGMA-rust v2.0.0`.
- Upstream `zigma-go` pinned di commit `a520bb2` (lihat `UPSTREAM.md`).

## [1.18.0] — 2026-11-30

### Ditambahkan
- **Wiki Rumus** (`#/wiki`) — halaman dokumentasi seluruh formula perhitungan
  ZIGMA, diakses dari tombol "Wiki Rumus" di footer sidebar tepat di bawah
  tombol Tentang. Membuka rute baru `#/wiki` (didata di `router.js`, tombolnya
  dirawat `web/js/wiki-tab.js`, isi `web/js/views/wiki.js`, gaya di `app.css`).
  Mencakup 19 rumus tanpa terkecuali, tiap kartu memuat rumus + referensi fungsi
  sumber di paket `calc` / `handlers.go`: identitas saldo (`BalanceIdentity`),
  mismatch, normalisasi ukuran (`SizeOf`/`NormalizeSize`), kode brand
  (`NormalizeBrand`), Total P (`TotalP`/`unrounded`), total baris (`TotalRows`),
  alokasi baris (`AllocRows`), kapasitas pallet & dus, baris terpakai
  (UsedRows), rata-rata pemasukan harian (AvgHP), rata-rata pengambilan harian
  (AvgPickup), pemasukan bersih (Net), estimasi hari, okupansi, pangsa ukuran
  (Share), panjang periode (`PeriodDays`), parameter efektif per cell
  (`ForCell`/`FlattenCellProfiles`/`ScopeCells`/`NormalizeCellTotals`),
  validasi parameter, simulasi what-if, dan penanda RNG.
  Dilengkapi kolom pencarian (menyaring kartu + sembunyikan grup kosong) dan
  navigasi per grup; halaman hanya menampilkan rumus, tidak menghitung ulang.

## [0.17.2] — 2026-11-20

### Diperbaiki
- **Rekap "Total baris per cell × ukuran" kembali terlihat untuk SEMUA cell**
  di editor terpadu `U.cellParamsEditor` (Parameter, Arsip, Import). Sejak
  0.17.1 nilai per ukuran hanya untuk cell terpilih — owner: "kok table total
  baris hilang ya?". Kini satu section tetap terpadu: tabel per cell
  (Ukuran | Total baris | Dus/pallet | Pallet/baris) **plus rekap matriks
  antar-cell** (baris=cell, kolom=ukuran + Σ baris + Total baris cell) di
  section yang sama; isi di salah satu tabel, nilai saling mengikuti
  (input dicerminkan tanpa repaint, Σ dan batas Total ikut naik otomatis).

### Diubah
- **Import: dropdown profil kini punya opsi "+ Profil baru…"** (bukan checkbox
  "simpan sebagai profil baru"): dipilih → input nama profil muncul inline,
  setelah import profil baru dibuat dari isi editor + snapshot arsip
  memakainya (`profile_id` dikirim). Checkbox `imp-save-prof` dihapus.
  Pola sama di editor Arsip ("Profil sumber"): "+ Profil baru…" membuat
  profil dari isi editor saat "Simpan ke arsip", snapshot arsip memakainya.
- **Model data dikonfirmasi konsisten** (tanpa perubahan server): Total Baris
  + baris per cell (per ukuran) + dus/pallet + pallet/baris = 1 Parameter =
  1 Profil = 1 Section — tersimpan sebagai satu profil parameter dan satu
  snapshot arsip.

### Verifikasi
- `go vet ./...`, `gofmt` bersih, `CGO_ENABLED=0 go test ./...` hijau,
  `bash build.sh` → `bin/V0.17.2/` (linux+windows), smoke import + curl
  GET/PUT params, UI headless: rekap Total baris lintas cell terlihat,
  dropdown profil punya "+ Profil baru…" tanpa checkbox.

## [0.17.1] — 2026-11-20

### Diperbaiki
- **"Profil terpilih belum punya parameter" tidak memblokir lagi.** Menerapkan
  parameter per cell (halaman Arsip, Parameter, Import) kini membaca
  `profil.CellProfiles[cell]` — bukan nilai global profil yang memang sudah
  dihapus sejak 0.16.5 (akar bug: `paramsFromProfile()` selalu `return null`).
  Profil tanpa nilai untuk cell itu TIDAK menolak: field dibiarkan kosong agar
  owner bisa mengisi/membuat parameter baru; toast hanya informatif bila profil
  benar-benar kosong.

### Diubah
- **Editor parameter jadi SATU section terpadu** (halaman Parameter template,
  editor Arsip, dan Import): dua section terpisah ("Total baris per cell ×
  ukuran" vs "Parameter per cell") digabung — satu tabel per cell memuat
  Total baris per ukuran + dus/pallet + pallet/baris dalam satu tempat,
  disimpan sebagai satu profil/snapshot. Editor baru `U.cellParamsEditor`
  menggantikan `U.cellSizeRowsEditor` (hanya satu salinan, di `ui.js`):
  preset cepat + tombol −/+ per field, lock per cell, RNG cell/semua
  (baris + parameter), batas Total baris cell otomatis ≥ Σ ukuran dengan
  toast yang menyebut cell + angkanya.
- **Tombol KPI (Ringkasan) jadi ikon mata saja** — tanpa label "Tampilkan"
  dan tanpa counter `n/total`; keterangan penuh pindah ke tooltip
  (`U.checkDropdown` opsi `iconOnly`).
- **Import bisa langsung menyimpan "Profil parameter" baru**: opsi
  "Simpan parameter sebagai profil baru" + nama → profil dibuat dulu
  (`POST /param-profiles`), id-nya dikirim sebagai `profile_id` import, jadi
  snapshot arsip DAN profil parameter baru terisi sekaligus.

### Test
- `tools/render_check.cjs`: editor terpadu di params/import (section lama
  tidak boleh ada), opsi simpan profil baru, tombol Parameter arsip.

## [0.17.0] — 2026-11-20

### Ditambahkan
- **Editor parameter arsip di halaman Arsip — parameter "nancap" di arsip.**
  Tiap baris arsip punya tombol **Parameter** (ikon `adjustments`) yang membuka
  editor parameter arsip itu: matriks "Total baris per cell × ukuran" (lock per
  baris, RNG, hapus), "Parameter per cell" (terapkan profil ke satu/semua cell,
  RNG satu/semua cell, hapus override), dan provenance profil sumber.
  Simpan → `PUT /api/v1/archives/{id}/params` (kirim `params` + `profile_id`/
  `profile_name`); field terisi dari snapshot arsip, jadi parameter benar-benar
  menempel di arsip, bukan lagi lewat menu global. Editor dipindah utuh ke
  modul bersama `web/js/arsip-params.js` (tidak ada dua salinan).
- **Halaman Parameter menjadi CRUD profil saja.** Tab "Edit Parameter"
  (editor parameter arsip) dihapus beserta seluruh kodenya; prefs key `tab`
  tidak dipakai lagi. Yang tersisa: simpan sebagai profil, update, muat,
  clone, rename, hapus, daftar profil, matriks template, "Parameter per cell
  (template)", dan section "Struktur file yang valid (32 kolom)".

### Diubah
- **Arsip terkunci menolak perubahan snapshot parameter**: `PUT
  /archives/{id}/params` kini membalas `403 arsip terkunci — buka kunci dulu`,
  konsisten dengan handler seleksi cell dan delete. (Satu-satunya perubahan
  server di fase ini; bentuk payload API tidak berubah.) Editor menampilkan
  badge 🔒 saat arsip terkunci.

### Test
- `TestPutParamsSnapshotRoundtrip` (PUT menyimpan snapshot + provenance,
  GET membaca balik) dan `TestPutParamsRejectsLocked` (403 saat terkunci) di
  `params_api_test.go`.
- `tools/render_check.cjs`: params wajib tanpa tab (CRUD-only), halaman Arsip
  wajib punya tombol Parameter + `ArsipParams.open`.

## [0.16.5] — 2026-11-16

### Dokumentasi
- **PRD v0.16.5** (`prd/v0.16.5/`, id+en, HTML ter-generate): menyusul perubahan
  0.15.0–0.16.5 — Eksplorasi Data OR/AND + `Tambah contains`, Profil Parameter
  dua tab tanpa nilai global, import berbasis template, laporan memakai sisa
  budget kertas + cpi 18/24, tombol mata KPI, label arsip rentang tanggal;
  papan status Done E1..E23, endpoint `/inspect` & `/rng/destroy-all`,
  acceptance §17.15. Duplikasi blok warisan v0.14.2 dibersihkan dan `img/`
  dikembalikan. README badge PRD menunjuk v0.16.5.

### Ditambahkan
- **Eksplorasi Data: mode OR.** Dropdown "Cocokkan" (salah satu OR / semua AND)
  plus tombol **Tambah contains**, sehingga beberapa `contains` bisa ditumpuk
  lalu di-Apply untuk hasil yang lebih banyak. Backend menerima `?logic=or`
  lewat `applyFiltersAny`; tanpa parameter itu perilakunya tetap AND.
- **Laporan Mutasi: cpi 18 dan 24** pada dropdown font, `validCPI`, dan catatan
  pitch (10/12/13/15/17/18/20/24 cpi).
- **Pemilih arsip menampilkan rentang tanggal** `period_start – period_end`
  (topbar, dropdown section, dan `Z.archiveSelect`); dropdown dilebarkan 400px.

### Diubah
- **Profil Parameter dibagi dua tab**: *Template Parameter* (dipakai saat import
  arsip) dan *Edit Parameter* (arsip yang sudah tersimpan). Tab aktif diingat
  per arsip lewat prefs.
- **Parameter nilai global dihapus dari UI.** Tabel "Dus/pallet | Pallet/baris"
  per ukuran beserta lock/preset-nya dihapus dari Profil Parameter; yang dipakai
  hanya dus/pallet + pallet/baris per cell dan matriks total baris cell×ukuran.
  Peta global di backend tetap dibaca demi arsip lama (`ForCell`), UI tidak
  lagi menulisnya.
- **Halaman Import**: section "Profil parameter (nilai global)" dihapus;
  selector Template pindah ke section Parameter per cell. `readParams()`
  mengirim `DusPerPallet`/`PalletsPerRow` kosong dan mengandalkan `CellProfiles`.
- **Laporan Mutasi memakai seluruh lebar kertas**: sisa `inch×cpi - total`
  dialihkan ke kolom Item Name (`reportLayout.extra`), `lineW()`/`itemW()`
  ikut lebar efektif. Di 20 cpi Letter 8×11 kolom Item Name 59 → 82 karakter;
  angka tetap rata kanan dan S.Akhir tetap tidak terpotong.

### Diperbaiki
- **Tombol tampil/sembunyi kartu KPI hilang** — `Z.sectionPicker()` mengosongkan
  `.right` setelah `wireHeaders()` menanam `#s-gear-host`. `wireHeaders()` kini
  dipanggil setelah picker dan memakai `insertAdjacentHTML` agar tidak dobel.

### Test
- `TestFilterLogicOR` (OR dua contains, OR antar kolom, `logic=or` di
  `filterRows`), `TestLayoutMemakaiSisaBudget` (lebar efektif 20/24 cpi),
  kasus cpi 18/24 di `TestPickLayout`/`TestValidCPI`.
- `tools/render_check.cjs` memeriksa dua tab params, kontrol OR explorer, dan
  catatan cpi 18/24.

## [0.16.3] — 2026-11-16

### Diperbaiki
- **Halaman Profil Parameter tidak bisa dibuka** — `paintEditor()` menulis ke
  `#p-days`, elemen yang tidak ada di markup (hari periode turunan, bukan
  input), sehingga melempar `Cannot set properties of null (setting 'value')`
  dan seluruh halaman gagal render. Sekarang semua penulisan ke elemen
  opsional dijaga (`if (el)`) dan `S.archiveSizes` diisi supaya kolom ukuran
  tetap muncul saat profil belum punya ukuran.
- **`Cannot set properties of null (setting 'onclick')` saat pilih file import
  atau tekan Tambah cell** — `cellSizeRowsEditor` masih memasang handler pada
  `#cs-rng-total` dan `#cs-rng-size`, dua tombol yang sudah dihapus dari
  markup. Handler mati itu dibuang; pemasangan handler lain (`cs-add`,
  `cs-add-go`, lock/unlock) kini dijaga null.
- **Cell hasil deteksi file tidak masuk matriks** — operator harus mengetik
  ulang belasan nama cell. Sekarang semua cell yang terdeteksi langsung
  diseed ke matriks dengan baris 0.

### Diubah
- **Kolom `Total baris` dipindah ke sebelah kanan kolom `Cell`** (sebelumnya
  di ujung kiri).
- **RNG semua di editor matriks** — satu tombol mengisi total baris *dan*
  semua kolom ukuran untuk seluruh cell sekaligus.
- **Parameter arsip per cell di halaman Import** — section baru dengan pemilih
  `Profil` + pemilih `Cell`, tombol **Terapkan ke cell** / **Ke semua cell**,
  plus **RNG cell ini** dan **RNG semua cell**. Setiap cell bisa punya
  dus/pallet & pallet/baris sendiri, lengkap dengan quick dropdown preset.
  Tombol **RNG semua cell** mengacak parameter seluruh cell *dan* mengisi
  total baris + semua kolom ukuran, jadi satu klik cukup untuk simulasi
  penuh saat import.
- Tabel matriks cell × ukuran tidak lagi memotong kolom terakhir di tepi
  scroll (`width:max-content`).

## [0.16.2] — 2026-11-16

### Diperbaiki
- **`cell "PKF-FG21" memiliki 261 baris ukuran tetapi total baris per cell
  kosong/0`** — dua sebab sekaligus. Di klien, `readParams()` pada halaman
  Import hanya mengirim `CellSizeRows` tanpa `CellTotalRows`, jadi server
  selalu melihat total kosong. Di server, `importParams()` menolak memakai
  parameter form bila `DusPerPallet` kosong (jatuh ke fallback) dan validasi
  berjalan sebelum total sempat diturunkan. Sekarang `calc.NormalizeCellTotals`
  mengisi total kosong dengan Σ baris ukuran cell tersebut di jalur import dan
  jalur simpan parameter arsip, dan parameter form diterima bila salah satu
  dari `DusPerPallet`/`CellSizeRows`/`CellProfiles` ada isinya.
- **Total baris bisa lebih kecil dari Σ** — input total kini naik otomatis
  mengikuti Σ saat baris ukuran diubah, dan penurunan manual di bawah Σ
  dikembalikan ke Σ dengan peringatan, bukan disimpan sebagai nilai tidak valid.

### Diubah
- **Editor matriks cell × ukuran** — kolom `Total baris` dipindah ke ujung
  **kiri** (sebelum nama cell). Kolom `Σ ukuran` di kanan dihapus karena
  informasinya sudah ada di total baris.
- **Quick dropdown di samping input** — `Dus/pallet` dan `Pallet/baris` kini
  punya dropdown preset kecil persis di sebelah field-nya (di halaman Import
  maupun Parameter arsip), jadi angka 108/96/120/132 dan 16/20/25/30/32/35/40/
  44/45 tidak perlu diketik satu per satu. Tombol `+` di sebelah dropdown
  menambah preset baru.
- **Profil diterapkan per cell** — section *Parameter per cell* kini punya
  pemilih `Profil` + pemilih `Cell` dengan tombol **Terapkan ke cell** dan
  **Ke semua cell**, sehingga operator bisa menentukan profil mana dipakai
  untuk cell mana.

## [0.16.1] — 2026-11-16

### Diperbaiki
- **`topbar is not defined`** — penggantian nama `topbar()` → `renderTopbar()`
  meninggalkan empat pemanggil lama di `web/js/app.js` (`boot`, event
  `zigma:archive`, dan callback dropdown arsip), sehingga halaman gagal boot
  dengan `ReferenceError`. Semua pemanggil kini memakai `renderTopbar`.
- **RNG baris tidak mengisi total cell** — `fillSizesByRNG` hanya menaikkan
  total bila total lama lebih kecil, sehingga total bisa tetap 0 dan simpan
  ditolak server (`total baris per cell kosong/0`). RNG baris sekarang selalu
  menetapkan `total = Σ + slack` dan menandainya sebagai RNG, jadi
  destroy-all membersihkannya bersama nilainya.

### Ditambahkan
- **Parameter per cell** — section baru di halaman Parameter: pilih satu cell,
  isi dus/pallet & pallet/baris khusus cell itu; kolom kosong berarti memakai
  nilai global (ditampilkan sebagai placeholder). Tombol **RNG semua cell** dan
  **RNG cell ini** mengacak parameter per cell dari daftar preset, plus
  **Hapus override**. `CellProfiles` ikut tersimpan di ketiga jalur simpan
  (arsip, editor cell, profil) dan divalidasi server
  (`calc.ValidateCellProfiles`: nama cell wajib, nilai tidak boleh negatif).
- **Hari periode dipindah** — field `Hari periode` di halaman Import kini
  berada tepat di sebelah `Periode akhir`, bukan di blok parameter terpisah.

## [0.16.0] — 2026-11-16

### Diubah
- **Polish UI menyeluruh** — lapisan `v0.15.0`→`0.16.0` di `web/css/app.css`:
  ritme vertikal (`.wrap`/`.card`/`.card-b`), label field huruf kecil berjarak,
  tinggi tombol seragam (`.btn` 32px, `.btn.sm` 27px, ikon persegi), spinner
  input angka dihilangkan agar layout tidak bergeser, zebra tabel lebih lembut
  dengan garis bawah semi-transparan, KPI lebih rapat, badge/chip seragam,
  toast/modal/scrollbar difokuskan ulang, `.preset-slot` untuk dropdown preset +
  tombol `+`, dan badge RNG di topbar.
- **Animasi masuk dibatasi demi performa** — `Router.animate` melewati animasi
  bila `prefers-reduced-motion`, bila jumlah kartu > 8, dan tidak lagi memaksa
  reflow per kartu (`void offsetWidth` dihapus). Tidak ada animasi infinite
  baru; transisi hanya pada properti murah.
- **Fallback perangkat lemah** — `@media (prefers-reduced-transparency: reduce)`
  mematikan `backdrop-filter` topbar/modal; `scrollbar-gutter:stable` mencegah
  lompatan layout saat scrollbar muncul.

## [0.15.0] — 2026-11-16

### Ditambahkan
- **Total baris per cell** — field baru `CellTotalRows[cell]`. Server menolak
  cell yang punya baris ukuran tetapi total kosong/0, dan menolak Σ ukuran >
  total. Tidak ada fallback otomatis di UI: total wajib diketik operator.
- **Provenance RNG** — nilai hasil tombol dadu ditandai `"<field>:<kunci>"` di
  `RNGFields`, baru ikut tersimpan saat user menekan Simpan. Badge hitungan di
  topbar, ikon alien untuk menghapus semua nilai RNG tersimpan
  (`POST /api/v1/rng/destroy-all`, menyapu arsip aktif + sampah + profil) tanpa
  menyentuh nilai ketikan manual. `/api/v1/state` mengekspos `rng_count`.
- **Preset dengan tombol tambah** — `web/js/presets.js`: pallet/baris
  `35 40 44 20 25 32 45 30 16`, dus/pallet `108 132 96 120` (96 tampil sekali),
  dedupe, tombol `+` pada kedua dropdown; tambahan operator disimpan terpisah.
- **Profil parameter per cell** — `Params.ForCell(cell)` menimpa nilai global
  untuk cell tersebut; `calc.Compute` memakai parameter efektif per baris.
- **Font cetak RAW diperkecil 50%** — `escp2Condensed` membungkus teks cetak
  printer dengan `SI` (0x0F) … `DC2` (0x12), CRLF dinormalkan, `\f` sebagai
  umpan kertas. Hanya jalur cetak RAW (Epson LQ-2190); TXT/XLSX/PDF/pratinjau
  tidak berubah.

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
- **Total baris per cell × ukuran (matriks)** — parameter kapasitas kini
  `CellSizeRows[cell][ukuran] = baris fisik`. Satu cell boleh campuran ukuran.
  Bisa diisi saat import dan diedit setelah import. `Total Baris` = Σ matriks;
  `RowAllocPct`, `CellRows`, `GridTotalRows` jadi turunan/tampilan.
- **KPI ber-satuan eksplisit** — Total Kapasitas, Terisi, Rata - Rata HP,
  Rata - Rata Pengambilan, Kapasitas Tersedia, Estimasi Penuh, Pemasukan Bersih
  memakai satuan `(Pallet)`; Estimasi Penuh `(Hari)`; Total Baris `(baris)`.
  `Okupansi` tetap tersedia di gear, ditaruh terakhir dengan satuan `%`.
- Kapasitas belum diketahui → `Tersedia`, `Okupansi`, `Estimasi Penuh` tampil `-`
  + catatan “parameter belum diisi”, bukan 0 atau negatif.

### Diubah
- **Hardcode kapasitas dibuang** — seed profil default kosong; import tanpa profil
  memakai ukuran dari file dengan nilai 0; `inspectFile` hanya menandai ukuran
  kanonik/non-standar (bool), tidak mengembalikan angka dus/pallet hardcode.
- **Scope cell eksak** — kapasitas mengikuti cell terpilih dari matriks, bukan
  aproksimasi % global.
- Editor parameter: input `Alokasi %` dihapus; editor matriks menggantikan editor
  “total baris per cell”.

### Diperbaiki
- Rantai `GridTotalRows`/`CellRows` yang bisa hilang saat baca/tulis parameter
  tidak lagi menjadi sumber kapasitas saat matriks dipakai.
- Export `PARAMETER` memakai `Total Baris` matriks + alokasi turunan.

---
## [0.12.0] — 2026-10-27

### Dihapus
- **Fitur rumus** — hover rumus, tooltip, dan *klik-salin* lokasi cell dihapus dari
  tiga tabel (Data & Mutasi, Workspace, Ringkasan) beserta tombol mata di Ringkasan.
  Klik sel tetap menyorot (`cell-sel` / `ws-cell-sel`) tanpa menyalin apa pun.
  Endpoint `GET /api/v1/archives/{id}/formulas` dipertahankan.
- **Daftar ukuran parameter hardcode** — `CANON` klien dan `mergeSizes` dihapus.

### Diubah
- **Port default 40110 → 40111**. Bila port dipakai proses lain, ZIGMA menyebut
  nama + PID lalu meminta persetujuan (dialog native `MessageBoxW` Windows /
  prompt y/n terminal). Ditolak → keluar dengan pesan jelas. Proses sistem
  (session 0 / SYSTEM) ditolak otomatis. Port **tidak pernah** berpindah otomatis;
  hanya zombie ZIGMA sendiri yang dibunuh tanpa dialog. Headless `-no-window`
  dengan stdin non-terminal langsung menolak (tanpa prompt).
- **Parameter arsip tanpa hardcode** — tabel arsip mengikuti `res.sizes` server,
  1 ukuran = 1 baris, kosong sebelum arsip/file dipilih. `store.ParamsFor` berhenti
  menulis default ke snapshot saat dibaca. Import tanpa param/profil memakai ukuran
  file saja: 5 kanonik diberi nilai standar, sisanya 0.
- **Scroll horizontal Workspace** dibatasi di dalam `.tblwrap`— `.panel .body`
  `overflow:hidden`; perubahan CSS `min-width:0` pada grid + panel + `.grid > *`.

### Diperbaiki
- Scroll horizontal Workspace: tabel lebar kini scroll di dalam panel, tidak
  meluber ke halaman (`min-width:0` pada grid item).

---
## [0.11.0] — 2026-10-26

### Ditambahkan
- **Multi-arsip aktif** — topbar berisi dropdown checkbox (bukan select tunggal).
  Set arsip aktif dipakai semua section; tiap section punya picker arsip sendiri
  di header (`data-sec-picker`) dan tersimpan per section di localStorage.
  Seleksi tersinkron antar tab (event `zigma:archive`).
- **`POST /api/v1/inspect`** — membaca file yang dipilih **tanpa menulis DB** dan
  mengembalikan `sizes` (dari `Item Name`), `cells`, `unknown_sizes`, `row_count`.
  UI Import langsung menampilkan ukuran yang benar-benar ada di file.
- **Rekap per ukuran 13 kolom** — tambah *Baris data*, *Alokasi baris*,
  *Pallet/baris*, *Baris terpakai*; ukuran di luar 5 standar muncul dengan badge
  `baru` (tidak lagi hilang dari tabel).
- **Parameter arsip terpisah dari profil** di Profil Parameter: editor profil
  (`#p-body`) dan editor arsip (`#p-arsip-body`) punya lock sendiri; tombol cepat
  `28` / `35` untuk pallet/baris per ukuran (nilai `H153:H157` bergantung arsip).
- **Aplikasi Windows native** — jendela WebView2 (`github.com/jchv/go-webview2`),
  bukan Chrome; ikon ZIGMA di taskbar via `LoadImageW` + `WM_SETICON`
  (`assets/zigma.ico` di-embed); fitur translate Chromium dimatikan.
- Animasi transisi section (`.card.tx`, stagger `--tx-i`) meniru transisi slide,
  otomatis mati pada `prefers-reduced-motion`.

### Diubah
- **Ukuran bersumber dari `Item Name`** (`30.00X30.00` → `30X30`), kolom `Ukuran`
  hanya fallback (`calc.SizeOf`).
- **`ComputeSummary` menghitung SEMUA ukuran** (kanonik dulu, lalu abjad) sehingga
  Σ baris tabel = total; `Summary.OtherSizes` menandai ukuran non-standar.
- **Okupansi berbasis dus** (`DusTotal / CapacityDus` = `N159`), override
  `Filled/CapacityPallet` di handler dihapus.
- **Port tetap** — `bindAll` tidak lagi berpindah ke `port+1..+99`/acak. Bila port
  dipakai instance ZIGMA sendiri (zombie), proses dimatikan lalu bind ulang 3×
  250 ms; selain itu keluar dengan pesan pemilik port.
- **Sidebar**: badge jumlah arsip dihapus; collapse/expand kini menganimasikan
  `max-width` + `opacity` (bukan `display:none`), lebar label diukur
  (`--side-label-w`).
- **Workspace**: hanya `.tblwrap` yang scroll horizontal (`table.dt.wide`),
  header/panel tetap statis.
- **Data & Mutasi**: seleksi cell pindah ke dalam area tabel sebagai dropdown
  checkbox (check-all / uncheck-all, scroll vertikal); pilihan langsung
  **disimpan** (`PUT /cells`) dan **memfilter** tabel — bukan sekadar tampilan.
- **Total baris per cell**: dropdown cell + kolom jumlah baris; cell yang sudah
  dipakai otomatis hilang dari daftar.

### Diperbaiki
- **`docs/rumus.md` §4.2** — `M155 = L155*15` (bukan `*35`); dicatat bug file
  `H155 = F155/35` (seharusnya `/15`, `H158` benar = 93,4857) dan `H158`/`I158`/
  `J154` yang berupa range, bukan `SUM`.
- Rekap ukuran tidak lagi memotong 278.701 dus ukuran non-standar
  (`25X25`, `25X50`, `40X80`, `60X60`) dari tabel.

## [0.10.0] — 2026-10-24

### Ditambahkan
- **Total baris per cell** — `CellRows` di profil parameter & arsip; **Σ baris per
  cell** menjadi *Total Baris* kapasitas (fallback ke `GridTotalRows` lama).
  Editor tabel (tambah/hapus cell, lock per baris, lock semua) di **Import** dan
  **Profil Parameter**; bisa **disimpan ke arsip** (snapshot) atau **ke Profil**.
- **Workspace sheet tabs** BEFORE / PERHITUNGAN / AFTER; mode tampilan: *sheet
  tabs*, *snippet all* (tanpa DOM baris), *focus one*, *tiled*. Panel bisa
  diringankan (minimize) dan hitungan DOM ditampilkan.
- **Hide/show 32 kolom** di Workspace (dropdown checkbox), tersimpan per arsip.
- **Hover rumus + klik salin** di Workspace (BEFORE & AFTER): hover menampilkan
  rumus/lokasi sel, klik menyalin rumus (bila ada) atau lokasi A1.
- **Preferensi per arsip di database** (`archive_prefs`, endpoint
  `GET/PUT /api/v1/archives/{id}/prefs`) — menggantikan localStorage; migrasi
  otomatis dari preferensi lama. Dipakai KPI, Grafik, Profil Parameter, Workspace.
- **Lock kolom** parameter (Dus/pallet, Pallet/baris, Alokasi %) + lock baris cell.

### Diubah
- **Sheet BEFORE** menjadi **32 kolom** (Io Id, Nama Unit, Nama Cell, Io Value,
  Sub Io Id, At Id, Item Code, Item Name, Tag No, M, T, Ukuran, Lot, … Saldo
  Akhir), selaras layout impor v1.
- **Kolom stock_rows** bertambah `io_id`, `io_value`, `sub_io_id`, `at_id`,
  `tag_no` (migrasi otomatis).
- **Sidebar** diratakan (tanpa submenu/flyout; Grafik & Trash jadi entri sendiri).
- **Struktur panel** di Workspace memakai tokens tema aktif.

### Diperbaiki
- **Grafik & Ringkasan** di-*polish*: gauge/donut/bar mengikuti tema, animasi
  halus, warna okupansi mengikuti ambang (aman/waspada/bahaya).
- **Arsip kosong / id usang**: `computedRows`/`requireArchive` memuat ulang pohon
  dan tidak error saat arsip tidak ada (stale id klien).
- Sidebar menu "Parameter" → **"Profil Parameter"**.

## [0.9.0] — 2026-10-24

### Ditambahkan
- **Ringkasan & KPI bisa diatur**: tombol **gear** di header section KPI membuka
  daftar checkbox untuk menyembunyikan/menampilkan 8 KPI card.
- **Dropdown pembulatan per KPI card** (di dalam card): Tanpa desimal, 1 desimal,
  2 desimal, Bulat ke atas, Bulat ke bawah.
- **Scope cell** via dropdown checkbox (multi, bukan pill) di Ringkasan & Grafik,
  sumber = cell arsip terpilih; dikirim sebagai multi `cell` ke `/summary` & `/series`.
- **Mode rumus per section** (tombol ikon mata, icon-only) di KPI, Rekap per ukuran,
  dan Kualitas data: hover menampilkan rumus, klik menyalin rumus (glow + toast);
  bila bukan rumus, yang disalin adalah lokasi cell (A1, mis. `C22`).
- Preferensi (sembunyi KPI, pembulatan, scope cell, mode rumus) disimpan **per arsip**.
- Endpoint mendukung multi-cell (`?cell=a&cell=b` atau `?cell=a,b`) dan
  `?scope=all` (abaikan seleksi cell tersimpan) untuk `/rows`, `/summary`, `/series`.

### Diubah
- **Data & Mutasi**: klik sel kini menyalin rumus (bila ada) atau **lokasi cell**
  (mis. `D11`); hover menampilkan rumus atau lokasi + nilai. Sel tetap berglow.
- **Grafik**: mengikuti arsip terpilih (topbar) dan mode cell terpilih; heatmap &
  tren periode ikut filter cell.

### Diperbaiki
- **Export XLSX**: kolom **"Nama Cell"** yang hilang kembali muncul di sheet AFTER,
  ditaruh **paling kiri (kolom A)**; kolom lain bergeser +1, Total P pindah ke K,
  rumus `SUM`, gaya, autofilter, dan freeze disesuaikan.

## [0.8.0] — 2026-10-23

### Ditambahkan
- **Sidebar lengkap**: nested sub-item 1 level (Arsip/Grafik), flyout saat
  collapsed, badge hitung (Arsip/Sampah), pencarian menu, pin favorit, resize
  lebar (drag), keyboard (↑/↓/Home/End), **drawer mobile** (hamburger + overlay +
  ESC), penanda aktif + `aria-current`.
- Perbaikan `import` (setFile) + set arsip aktif pasca-import lalu arahkan ke Data.
- PRD **v0.6.1** (penyempurnaan menyeluruh semua bab).

## [0.4.2] — 2026-10-22

### Diperbaiki
- **BUG kritis**: semua halaman tampil "Halaman belum tersedia" karena
  `window.Views` diinisialisasi di `app.js` (dimuat terakhir) padahal file
  `views/*.js` (dimuat lebih dulu) menulis `window.Views.<route>` → throw
  `TypeError`. Fix: init `window.Views` di `router.js` + guard di tiap view.

### Ditambahkan
- Error overlay global (`window.onerror`/`unhandledrejection`) + skeleton awal +
  `<noscript>`; guard boot menampilkan pesan + tombol muat ulang.

## [0.4.3] — 2026-10-22

### Ditambahkan
- **Badge versi** di topbar + footer sidebar, diisi server dari `/api/v1/state`
  (satu sumber `version.go`).
- **Cache-bust**: `serveIndex` menyuntik `__VERSION__` ke `index.html`
  (aset `?v=<versi>`, `<meta name="zigma-version">`).

### Diubah
- README: cara jalan dari `bin/V<versi>/`; aturan badge versi = `version.go`.
- `docs/rules.md`: aturan versi & badge (§5b).
- CI: guard badge `README.md` == `AppVersion`.

### Dibersihkan
- Hapus binary lama di `/tmp` (v0.4.0 dan salinan lain).

## [0.4.4] — 2026-10-22

### Diperbaiki
- **Halaman "Data & Mutasi" gagal** (`Cannot read properties of undefined
  (reading 'map')`): `var COLS` berada setelah `return` di `render()` sehingga
  tidak pernah dieksekusi; `paint()` memanggil `COLS.map` → error. Dipindah ke
  cakupan modul. Halaman lain tidak terdampak.

## [0.5.0] — 2026-10-22

### Diubah (polish UI menyeluruh)
- Fondasi visual: skala spasi, elevasi, fokus-ring, tipografi tabular, scrollbar
  theme-aware; topbar blur + shadow saat scroll; kartu/KPI hover lift.
- Komponen: tombol (gradien/pressed/fokus), input/select (chevron custom, ring),
  tabel (zebra halus, mismatch/seleksi bergaris), chip/tab/badge, empty state.
- Feedback: toast varian (`ok/warn/err`) + ikon + animasi; modal **focus-trap** +
  ESC + restore fokus + backdrop blur.
- **Fix bug**: drawer mobile tak lagi mati (konflik `display:none` dihapus).
- Dokumen baru `docs/design.md`.

## [0.6.0] — 2026-10-22

### Ditambahkan
- **Multi-bind**: `-host` menerima daftar koma (`127.0.0.1,100.x.y.z`); satu
  server, banyak listener. Default tetap `127.0.0.1`.
- **Auto-stop idle** (`-idle`, default **3h**): shutdown bila tidak ada aktivitas
  dan tidak ada request berjalan; `/healthz` + `/api/v1/state` dikecualikan.
  Info idle diekspos di `/api/v1/state`.
- **`scripts/zigma`**: menu interaktif + `start/stop/restart/status/url/ssh/
  logs/kill-port/port/idle/update`; otomatis memakai `bin/V*` terbaru; bind
  localhost + Tailscale.
- **`scripts/install-shell.sh`**: fungsi `zigma()` idempoten untuk zsh/bash;
  fish disiapkan (`scripts/fish/zigma.fish`) tanpa dipasang.
- **`docs/network.md`**: port 40110, bind, URL, `ssh -L`, idle, keamanan.

### Catatan
- Tanpa autostart/systemd/linger; `kill-port` hanya membunuh proses ZIGMA.
- API belum berautentikasi → jangan bind `0.0.0.0`/funnel.

## [0.7.0] — 2026-10-23

### Ditambahkan
- **Tentang** di dasar sidebar (label "Tentang"), popup dua baris kredit
  (`Ragil - WHSP PK`, `Obi - WHFG PK`), animasi bertahap, **hanya tombol Close**.
  Kredit bersifat integrity: sumber di server (`GET /api/v1/about` + hash),
  guard klien memulihkan tombol/teks bila dihapus, test Go menjaga isi.
- **Rumus sel**: ekstraksi formula `.xls` (pembaca OLE2 + dekoder token BIFF8,
  termasuk ekspansi `ptgExp`) dan `.xlsx`; disimpan per arsip (`row_formulas`);
  hover **baris** dan **sel** di Data & Mutasi serta Workspace.
- **Parameter profil**: simpan, update, muat, edit, clone, rename, hapus,
  timestamp; `GET/POST /api/v1/param-profiles`, `PATCH/DELETE`, `/clone`.
- **Parameter per arsip** menggantikan parameter global; arsip dengan profil
  terhapus tetap valid + indikator "Profile Terhapus".
- **Export menyertakan BEFORE**: sheet `BEFORE` (26 kolom) sebelum `AFTER`;
  nama file `BEFORE_AFTER_…`; ekspor folder ikut.
- **Drop zone** import berstate (hover/drag/error/terisi), tombol "Pilih file"
  kustom, kartu file + ukuran + hapus, validasi tipe/ukuran.
- **Format periode** `ddd/dd/mmm/yyyy` (mis. `Sen/12/Okt/2026`) dengan pratinjau
  live dan validasi urutan.
- **Workspace** default **Sheet Tabs** `BEFORE → PERHITUNGAN → AFTER`
  (tab awal BEFORE, PERHITUNGAN selalu dimuat, state dipersistenkan).
- **Swatch tema** nyata (bg/surface/accent) pada pemilih tema.
- Subjudul periode pada kepala kartu (KPI, Arsip, Dashboard, Grafik, Data).

### Diubah
- Parameter global (`/api/v1/params`, tabel `size_params`/`parameters`) dihapus;
  migrasi mengisi profil default + snapshot arsip.
- `Duplicate`/`restore` ikut menyalin snapshot parameter dan rumus.
- PRD `v0.7.0` memuat papan status **Done/Todo**.

### Catatan
- Akurasi rumus diuji: **377/377** sel fixture ter-decode; Total P cocok dengan
  nilai cache Excel (`TestFormulaAccuracy`).

## [0.8.0] — 2026-10-23

### Diperbaiki
- **Workspace crash** `Cannot read properties of undefined (reading 'before')`
  — `TAB_LABEL`/`TAB_SHEET` dideklarasikan setelah `return` di `render()`
  sehingga `undefined`; kini di cakupan modul.
- Harness regresi `tools/render_check.cjs` me-render **12 view** dan gagal bila
  ada error (menangkap kelas bug "deklarasi setelah return").

### Ditambahkan
- **Database** berdiri sendiri di paling atas sidebar → halaman hub berisi
  Import & Export + ringkasan arsip aktif dan tabel semua arsip.
- **Import CSV** (`.csv`) selain `.xls`/`.xlsx`: deteksi delimiter otomatis
  (`,` `;` tab), BOM UTF-8, CRLF, tanda kutip; validasi 32 kolom identik dan
  pesan error menyebut delimiter terdeteksi.
- **Date picker Indonesia** `ddd/dd/mmm/yyyy` (mis. `Sen/12/Okt/2026`) dengan
  popover kalender, navigasi bulan, keyboard, Esc; native date tetap sebagai
  fallback mobile.
- **Tabel struktur 32 kolom** di Import dan Parameter + tombol **Salin header**
  (`GET /api/v1/layout`).
- **KPI detail**: gauge okupansi, donut komposisi ukuran, grouped bar kapasitas
  vs terisi, tabel rekap diperluas (baris, share dus, alokasi, selisih) dengan
  footer total, kartu kualitas data (mismatch + 8 teratas), dan kalimat
  ringkasan otomatis.
- **Seleksi tabel**: checkbox multi-pilih baris + bar aksi, klik baris,
  keyboard (Enter/Space), sel terpilih berglow, tombol detail terpisah.
- **Glow fleksibel**: `--glow-soft`/`--glow-strong`/`--sel-bg` dari token tema
  (`--accent`, `--ink`) dengan alpha per mode (`.38/.58`) → tidak pernah
  "black on black" atau "white on white".
- Filter `?mismatch=1` pada `/rows`.
- Token `--glow-a`/`--glow-ink-a` di 12 tema.

### Diubah
- Sidebar: grup **Favorit** dan fitur pin dihapus; blok aksi Import/Export/Tema
  dihapus. Tema dipindah ke footer popup **Tentang**.
- Toast integrity dihapus (guard tetap memulihkan kredit secara senyap).
- **Tema gelap digeser ke dark gray** (midnight-indigo, carbon-tech,
  obsidian-lime, plum-velvet) agar tidak hitam pekat; `--on-accent` disesuaikan.
- `--on-accent` rose-pine-dawn digelapkan ke `#3B3355` (kontras 3.65 → 6.3).
- Tabel: header sticky berbayangan saat scroll, kolom pertama sticky,
  densitas compact (Data/Audit/Sampah), `tfoot` tegas, empty state.
- PRD `v0.8.0` dengan papan Done/Todo + FR baru (§6.26, §6.27).

### Catatan
- Kontras 12 tema diverifikasi otomatis: `theme_contrast_test.go`
  (ink/surface ≥ 4.5, ink/selection ≥ 4.5, accent/surface ≥ 3.0,
  on-accent/accent ≥ 3.0) dan tema gelap wajib dark gray.

## [Unreleased]

### Diubah
- **PRD v0.6.1** (`prd/v0.6.1/`, ID/EN): penyempurnaan menyeluruh UI — ECharts,
  sidebar nested, debug inspector, 12 tema, sinkronisasi arsitektur/API.

## [0.4.0] — 2026-10-22

### Diubah
- **UI: SPA plain HTML/CSS/JS (gaya atlas-go)** — ganti total `templ`+HTMX+daisyUI.
  - Sidebar collapsible (216↔60px, grup collapsible persist, tooltip float).
  - 12 tema (`web/css/themes.css`, default Nimbus Soft).
  - Persistensi IndexedDB KV (`web/js/kv.js`).
  - Debug inspector + panel diagnosa.
- **Chart: Apache ECharts** (vendored, lazy): switcher dropdown + thumbnail SVG,
  reaktif, export PNG/PNG+tabel/SVG/CSV/XLSX (via endpoint Go).
- **Ikon: Tabler Icons** outline (inline SVG).
- Endpoint baru: `GET /api/v1/export.chart.xlsx`. Hapus `/partials/*` + `kpi.html`.
- PRD **v0.6.0** (UI saja). ADR 0001 disuperseded oleh ADR 0005.

## [0.3.0] — 2026-10-22

### Ditambahkan
- **UI pindah total ke Tailwind CSS v4 + daisyUI 30 tema** (ADR 0001 diperbarui).
  `tool/tailwind/` (Standalone build), `web/assets/app.css` di-commit.
- PRD **v0.5.0** (ID/EN): daisyUI 30, pemetaan token, prdgen divalidasi 30 tema.

## [0.2.1] — 2026-10-21

### Ditambahkan
- **PRD v0.4.1** (`prd/v0.4.1/`): partial templ+HTMX (`rows`/`cells`/`kpi`),
  heatmap kanvas native, CSV ber-`Cell`. App → `0.2.1` (tag `v0.2.1`).
- **PRD v0.4.0** (`prd/v0.4.0/`): per-cell & folder export, tren periode,
  heatmap, what-if, templ shell + HTMX. App → `0.2.0` (tag `v0.2.0`).

### Diperbaiki
- **Angka:** `40X40` pallet/baris = **15** (bukan 35) agar kapasitas 4.341,08 /
  535.355,04 / okupansi 50,33% konsisten; **Estimasi Penuh = 38,004458** hari
  (hitung penuh dari avgHP 54,258898), bukan 38,186666 (konstanta sheet).
  `testdata/golden.json` + PRD v0.3.1 diperbarui.

### Ditambahkan
- **PRD v0.3.2** (`prd/v0.3.2/`) — status implementasi M0–M6.
- **templ:** fragmen KPI server-side (`kpi.templ`), generated committed, CI cek.
- **Aplikasi lanjutan:** fixture `testdata/multicell.xlsx` (+ test), archive tree
  lanjutan (rename/move, hard delete dari Sampah), backup/restore `.zgb`
  (zip + sha256), backup DB (VACUUM INTO), API `/series` & `/before`, **vendor
  uPlot** + chart panel (bar/line/area/stepped/scatter/stacked + animasi),
  **workspace multi-view** (BEFORE/AFTER/PERHITUNGAN, snippet/focus/tiled/tabs,
  Ringankan/Tampilkan manual + indikator DOM).
- **Aplikasi M0–M5 (vertical slice):** store SQLite, API `/api/v1`, UI 14 tema,
  import struktural, 8 KPI, archive tree + lock/duplikat/soft delete, seleksi cell,
  export XLSX berformat. Lihat `feat(app)` di riwayat commit.
- **Aplikasi M0 (skeleton):** `main.go`, `version.go`, `paths.go`, `portinfo.go`,
  `server.go`, `assets.go`, `ui.go`, `proc_*.go`, `web/index.html`, `build.sh`.
  - Flag `-port` (default 40110, wajib 5 digit), `-host`, `-data`, `-db`,
    `-import`, `-no-window`, `-version`.
  - Port lifecycle awal: reuse instance sehat via `/healthz` token, bunuh proses
    ZIGMA basi (verifikasi PID + path; unix), fallback port 5 digit.
  - `/healthz`, `/api/v1/state`, static ter-embed (`go:embed web`).
  - `build.sh` dua artefak + guard glibc + checksum; terbukti statis (`ldd`:
    not a dynamic executable) dan portable Windows.
- **PRD v0.3.1** (`prd/v0.3.1/`, ID/EN, MD + HTML). Lihat `prd/v0.3.1/CHANGELOG.md`.
- **PRD v0.3.0** (`prd/v0.3.0/`, ID/EN, MD + HTML). Lihat `prd/v0.3.0/CHANGELOG.md`.
  - Multi-cell (filter, group-by, matriks cell×ukuran, cell baru) + seleksi cell
    (hitung + export, default semua).
  - Grafik uPlot dipilih user (9 jenis), beranimasi, ikut filter + seleksi.
  - Workspace BEFORE+AFTER (PERHITUNGAN opsional), snippet/focus/tiled/sheet tabs,
    ringankan manual + indikator DOM (tanpa auto-unmount).
  - 8 KPI resmi berbasis blok `AFTER` 153–160; target kebenaran = sheet `AFTER`.
  - Diagram baru `cell-analytics`, `workspace-layout` (total 13 PNG).
- **PRD v0.2.0** (`prd/v0.2.0/`). Lihat `prd/v0.2.0/CHANGELOG.md`.
  - Import tidak bergantung nama file; deteksi struktur + registry layout `v1`/`v2`.
  - Archive tree hybrid (`YYYY/MM` + folder manual), lock/unlock arsip & folder,
    duplikat deep copy, soft delete ke Sampah.
  - Export XLSX berformat & interaktif (4 sheet, formula hidup, dropdown, proteksi).
  - Backup/restore `.zgb` (zip) + backup DB penuh dengan verifikasi sha256.
  - Diagram baru `archive-tree` dan `xlsx-anatomy`.
- Inisialisasi repo `ragiljarvis-max/zigma`.
- `theme/` — sumber tunggal token + 14 preset tema (8 light, 6 dark, nama English):
  Cream, Grey, Terracotta, Sage, Rose, Arctic, Lilac, Editorial, Onyx, Cobalt,
  Amber, Forest, Plum, Carbon. Setiap tema berbeda minimal 4 dari 6 sumbu
  (palette, gradient, texture, typography, shape, motion).
- `theme/motion.css` — katalog 12 animasi + `prefers-reduced-motion` penuh.
- `theme/print.css` — tema `paper` untuk cetak.
- `testdata/golden.json` — satu sumber angka emas.
- `docs/adr/0001..0004` — ADR: Pico+HTMX+templ, tanpa Docker/Podman, tanpa Mojo,
  tanpa shadcn.
- `prd/` — kerangka PRD v0.1.0 (ID/EN, MD + HTML) + generator `prdgen`.

## [0.1.0] — 2026-10-21

### Ditambahkan
- PRD v0.1.0 dua bahasa (Indonesia/English), 20 section + Lampiran A–I.
- 9 diagram PNG (sumber SVG) untuk arsitektur, alur data, port lifecycle, ERD,
  layer stack, import states, milestone, theme grid, cover.
- Theme Gallery live berisi 14 preset.