# Plan v0.11.0 — Multi-arsip aktif, seleksi cell, rumus ukuran, parameter dari file

Status: **rencana final — belum diimplementasikan**.
Acuan aturan: `docs/rules.md` (§2.2 changelog wajib, §4.6 hormati `prefers-reduced-motion`,
§4.14 seleksi cell ≠ filter tampilan, §6.3 jangan sentuh file luar repo).
Design: `docs/design.md`. Angka emas: `testdata/golden.json`, `excel/mutasi.xls`.

---

## 0. Ringkasan permintaan

| # | Permintaan | Ringkas |
|---|---|---|
| 1 | Seleksi cell di Data & Mutasi | Hapus section terpisah; jadi dropdown checkbox multi di atas tabel (check all / uncheck all, scroll vertikal) |
| 2 | Workspace | Tabel panel bisa di-scroll **horizontal** (32 kolom) |
| 3 | Arsip aktif | Dropdown checkbox multi di topbar; tiap section bisa pilih mana yang aktif dari set itu; sync antar tab |
| 4 | Sidebar | Hapus counter/badge jumlah arsip |
| 5 | Sidebar animasi | Transisi collapse ⇄ expand yang halus |
| 6 | Total baris per cell | Ganti input teks → dropdown pilih cell; cell terpakai auto-hilang dari daftar |
| 7 | Rumus ukuran | Ukuran diambil dari **Item Name** (`30.00X30.00` → `30X30`) |
| 8 | Standar isi 1 pallet | Sumber tunggal `PERHITUNGAN` E171:F176; **5 ukuran kanonik** |
| 9 | Parameter arsip | Ukuran **tidak hardcode** — begitu file dipilih, daftar ukuran muncul otomatis (sebelum import) |

---

## 1. Arsip aktif multi-pilih

### 1.1 State (3 lapis)

`web/js/router.js` — `App`:

| State | Isi | Persist |
|---|---|---|
| `App.archivesActive: []` | **set** arsip aktif (hasil topbar) | KV/localStorage `zigma-archive-active` |
| `App.sectionActive: {}` | peta `sectionId → archiveId`, arsip terpilih **per section** | KV/localStorage `zigma-section-active` |
| `App.current` | back-compat = `sectionActive[routeAktif]` atau `archivesActive[0]` | `zigma-archive` |

- `App.setActive(ids)` → set `archivesActive`, validasi (buang id stale), **reset semua
  `sectionActive`** ke `ids[0]` (semua section ikut topbar), persist, emit
  `zigma:archive` + `App.emit({active})`, lalu `Router.render()` dengan animasi.
- `App.setSectionActive(sectionId, archiveId)` → hanya bila `archiveId ∈ archivesActive`;
  persist + emit `zigma:section` → view lain dengan sectionId sama ikut berubah (sync antar tab).
- `App.currentArchive()` tetap mengembalikan satu arsip (dipakai `params.js`, `import.js`,
  `dashboard.js`, `charts.js`, `export`).
- Boot: baca kedua key, cuci id stale, fallback `[first]`.

### 1.2 Topbar (`web/js/app.js topbar()`)

- `<select id="tb-archive">` → `U.checkDropdown` (`label:'Arsip'`, icon `folders`,
  `allLabel:'Semua arsip'`, width ~280).
- Item = `App.archivesOf('archive')`, `checked` = ada di `archivesActive`.
- `onChange` = `App.setActive(vals)`; `vals` kosong → fallback `[first]`.
- Tombol menampilkan `Arsip: N dipilih`.

### 1.3 Dropdown per section

- Helper baru `Z.sectionArchivePicker(host, sectionId)` di `app.js`:
  - Bila `archivesActive.length <= 1` → tidak dirender (tidak ada noise).
  - Bila > 1 → `U.checkDropdown` berisi **hanya** arsip di set (radio-like: satu aktif),
    nilai terpilih = `sectionActive[sectionId]`.
  - `onChange` → `App.setSectionActive(sectionId, id)` → render ulang section tsb.
- Dipasang di header section (`Z.section()` diperluas: opsional `sub` sudah ada — tambah slot
  `data-sec-picker="<sectionId>"` di `.card-h .right`).
- Section yang dipasangi: `data/rows`, `summary/kpi`, `summary/vis`, `summary/sizes`,
  `summary/quality`, `workspace/ws`, `charts/main`.

### 1.4 Animasi transisi per section

- Ganti arsip aktif (topbar atau picker section) → section terdampak diberi class `.tx`.
- CSS `web/css/app.css`:
  - `@keyframes z-sec-in` (opacity 0→1, translateY 6px→0, 220ms) pada `.card-b`;
  - judul section fade halus.
- `Router.render()` memasang `.tx` ke semua section; `setSectionActive` hanya ke section itu.
- `@media (prefers-reduced-motion: reduce)` → animasi dimatikan (sudah ada rule global,
  tapi keyframes harus eksplisit di-nonaktifkan).

---

## 2. Data & Mutasi — seleksi cell jadi dropdown filter

`web/js/views/data.js`:

- **Hapus** section `'cells'` (chips, `d-cell`, `d-clear`, `d-save`, `saveSelection`).
- Section `'rows'` dapat bar kontrol:
  `[dropdown Cell] [input cari *wildcard*] [Baris/hal] … [Reset]`.
- `U.checkDropdown(host, { label:'Cell', allLabel:'Semua cell', items, width:300, onChange })`
  - `items` dari `GET /archives/{id}/cells` → `checked` = `selection` tersimpan (kosong = semua).
  - Check all / uncheck all sudah ada di `U.checkDropdown` (`.ckd-all` / `.ckd-none`).
  - `max-height` sudah 280px + `overflow:auto` (scroll vertikal) — cukup.
- `onChange(vals)`:
  1. `PUT /archives/{id}/cells {cells:vals}` → **persisten** (rules §4.14: menentukan hitung + export).
  2. `S.cell = vals.join(',')`; `S.page = 1`; `load()` dengan `Z.q({cell:S.cell})`.
- Hapus `S.cellFilter`; pencarian wildcard tetap di `q`.
- Tabel `.tblwrap` (max-height 64vh) tetap → scroll vertikal/horizontal aman.

---

## 3. Workspace — scroll horizontal tabel

`web/js/views/workspace.js`:

- Panel BEFORE/AFTER sudah memakai `<div class="tblwrap">`; `.tblwrap{overflow:auto}` +
  `.panel .body{overflow:auto}`.
- Tambah agar tabel 32 kolom selalu melebar alami, bukan dipaksa 100%:
  - `web/css/app.css`: `table.dt{width:100%}` tetap, tambah
    `.tblwrap > table.dt.wide{width:max-content;min-width:100%;}`
  - `workspace.js` `fill()`: `<table class="dt wide" …>`.
- Header panel & kontrol tetap statis; hanya area tabel yang scroll.

---

## 4. Sidebar — hapus badge arsip

- `web/js/sidebar.js`: hapus `badge:'archives'` pada item `archives`.
- `refreshCounts()` di `app.js` tetap ada (dipakai hitungan lain), badge arsip tidak dirender.

---

## 5. Sidebar — animasi collapse/expand

`web/css/app.css`:

- Hapus `display:none` untuk `.side-brand-txt`, `.side-label`, `.side-badge`,
  `.side-group-h span`, `.side-foot` pada state collapsed.
- Ganti dengan lebar+opacity bertransisi:
  - `.side-label{width:var(--side-label-w,120px);opacity:1;white-space:nowrap;overflow:hidden;
    text-overflow:ellipsis;transition:width var(--dur) var(--ease),opacity var(--dur) var(--ease);}`
  - `body.side-collapsed .side-label,.side-brand-txt,.side-badge,.side-group-h span,.side-foot
    {width:0;opacity:0;margin:0;padding:0;}` (tetap `overflow:hidden`)
- `web/js/sidebar.js` `applyState()`: set `--side-label-w` sekali (label terpanjang via
  `scrollWidth`, fallback 120px).
- `.side-item` collapsed tetap `justify-content:center` → ikon presisi di tengah.
- Chevron brand tetap rotasi 180°. `prefers-reduced-motion` menonaktifkan transisi.

---

## 6. Total baris per cell — dropdown + anti-duplikat

`web/js/ui.js` `U.cellRowsEditor(host, opts)`:

- Opsi baru `opts.options` = daftar nama cell yang dikenal.
- Bar tambah:
  - `opts.options` ada → `<select id="cr-add">` (placeholder "Pilih cell…") +
    `<input type="number" id="cr-rows" placeholder="Jumlah baris">` + tombol "Tambah".
    Tombol nonaktif bila belum pilih cell atau jumlah kosong.
  - Tidak ada → input teks lama (back-compat).
- **Auto-eliminasi**: daftar pilihan = `opts.options` **minus** key yang sudah ada di `value`.
  Setelah tambah, dropdown dibangun ulang → cell terpakai hilang dari list (tidak bisa doubled).
  Bila semua sudah terpakai → tampil "semua cell sudah ditambahkan".
- Klik "Tambah" → `value[cell] = jumlah`, tabel re-render, dropdown reset ke placeholder.
- Pemanggil:
  - `views/params.js` → `options` = `GET /archives/{id}/cells` (arsip terpilih).
  - `views/import.js` → `options` = hasil `/inspect` (lihat §7); fallback `state.cells`.

---

## 7. Parameter arsip dari file — `POST /api/v1/inspect`

### 7.1 Backend (baru)

- `handlers.go` + `register`: `mux.HandleFunc("POST /api/v1/inspect", a.inspectFile)`.
- Alur: multipart `file` → `os.CreateTemp` → `importer.Import(path)` → statistik → hapus temp.
  **Tidak menulis DB, tidak butuh periode.**
- Respons:
  ```json
  { "format":"xls","sheet":"BEFORE","layout":"v1","layout_ok":true,"columns":32,
    "row_count":1643,"cells":["PKF-FG21","…"],
    "sizes":[{"size":"30X30","rows":298,"standard":108},
             {"size":"25X25","rows":157,"standard":0}],
    "period":{"start":"2026-10-01","end":"2026-10-17"},
    "unknown_sizes":["25X25","25X50","40X80","60X60"] }
  ```
- Ukuran dihitung lewat `calc.NormalizeSize` dari **Item Name**, fallback kolom `Ukuran`.
- `standard` = `calc.DefaultParams().DusPerPallet[size]` (0 untuk ukuran di luar 5 kanonik).
- Error format/layout → 400 + pesan yang sudah ada (`BAD_FORMAT`, diff kolom).

### 7.2 Frontend (`web/js/views/import.js`)

- Hapus `paintParams({…hardcode 5 ukuran…})` di akhir render → ganti state kosong
  ("pilih file dulu") + skeleton.
- `acceptFile(f)` → `renderCard()` + `POST /inspect` (FormData). Status "Membaca file…".
- `paintParamsFromFile(res)`:
  - Baris tabel = **semua** ukuran hasil deteksi (urut sesuai file).
  - Kolom `Dus/pallet` = `standard` (5 kanonik terisi); ukuran non-kanonik → 0 + badge `baru`
    + disorot `warn` supaya user isi bila perlu.
  - `Pallet/baris` & `Alokasi %` diambil dari profil terpilih bila ada, selain itu 0.
  - Catatan: "N ukuran terdeteksi · M baris · sheet BEFORE".
- Ganti file → inspect ulang, tabel di-reset penuh (tidak ada sisa ukuran file lama).
- Tombol `Import` disabled sampai inspect sukses (`layout_ok`) + periode valid.
- `/inspect` gagal → tabel jatuh ke ukuran profil terpilih + pesan error (bukan hardcode).
- `params.js` (Profil Parameter): daftar ukuran dari `DefaultParams` ∪ ukuran arsip terpilih.

---

## 8. Rumus: ukuran & standar isi

- **Ukuran** = dari `Item Name` (aturan user): `30.00X30.00` → `30X30`, `25.00X40.00` → `25X40`.
  `calc.NormalizeSize` sudah menghasilkan bentuk itu (regex `(\d+)(?:[.,]\d+)?\s*[xX×]\s*(…)`);
  diverifikasi 0 mismatch pada 1643 baris fixture (kolom `Ukuran` vs `Item Name`).
  → Yang diubah: **sumber pembacaan** diprioritaskan ke `Item Name`, kolom `Ukuran` jadi fallback.
- **Standar isi 1 pallet** = `PERHITUNGAN` E171:F176 (judul "STANDAR ISI 1 PALLET"):
  `30X30=108, 25X40=132, 40X40=96, 20X40=120, 30X60=96` — **5 ukuran kanonik**;
  sudah sama dengan `calc.DefaultParams().DusPerPallet`. Tidak ada perubahan nilai.
- Ukuran di luar 5 kanonik (`25X25, 25X50, 40X80, 60X60` di fixture) → `standard = 0`,
  `TotalP = 0`; user dapat mengisi standarnya di tabel parameter.
- Test: tambah `calc/normalize_test.go` (tabel kasus: `K ALPHA BLACK 30.00X30.00 (B)` → `30X30`,
  `… 25.00X40.00 …` → `25X40`, `40.00X80.00` → `40X80`, string tanpa pola → tetap).

---

## 9. File yang disentuh

| File | Perubahan |
|---|---|
| `web/js/router.js` | `archivesActive`, `sectionActive`, `setActive`, `setSectionActive`, persist |
| `web/js/app.js` | topbar dropdown multi, boot, `sectionArchivePicker`, animasi `.tx`, `Z.section` slot picker |
| `web/js/sidebar.js` | hapus badge arsip, `--side-label-w` |
| `web/js/ui.js` | `cellRowsEditor` dropdown + auto-eliminasi |
| `web/js/views/data.js` | hapus section cells, dropdown filter cell |
| `web/js/views/workspace.js` | `table.dt.wide`, picker section |
| `web/js/views/import.js` | `/inspect`, parameter dari file, hapus hardcode |
| `web/js/views/params.js` | opsi cell dari arsip, ukuran dari data |
| `web/js/views/summary.js`, `charts.js` | pakai arsip per-section |
| `web/css/app.css` | animasi section, sidebar transisi, `table.dt.wide` |
| `handlers.go` | `POST /api/v1/inspect` |
| `calc/normalize.go` | prioritas `Item Name` (fallback `Ukuran`) |
| `calc/normalize_test.go` | baru |
| `docs/changelog.md` | entri `[Unreleased]` (wajib §2.2) |
| `version.go`, `CHANGELOG.md`, `README.md` | naik `0.10.0 → 0.11.0` saat rilis |
| `prd/v0.11.0/` | PRD baru (proses rilis) |

## 10. Verifikasi

1. `go build ./...` & `go test ./...` hijau (`calc`, `importer`, `exporter`).
2. `curl -F file=@excel/mutasi.xls http://localhost:40110/api/v1/inspect` → 9 ukuran,
   `row_count` 1643, `layout_ok` true, 5 ukuran ber-`standard`.
3. Golden tetap: `PKF-FG21` 150 baris, Σ Saldo Akhir 269.453, Σ Total P 2.279,
   kapasitas 4.341,08 pallet (`testdata/golden.json`).
4. Manual browser:
   - topbar pilih 2+ arsip → semua section ikut + animasi; picker per section memilih salah satu;
     reload halaman → pilihan tersimpan; tab lain ikut berubah.
   - Data & Mutasi: dropdown cell check/uncheck all → tabel terfilter + seleksi tersimpan
     (`PUT /cells`), tanpa section "Seleksi cell".
   - Workspace: 32 kolom bisa digeser horizontal, header panel tetap.
   - Sidebar: badge arsip hilang; collapse/expand halus.
   - Import: pilih `excel/mutasi.xls` → tabel parameter otomatis 9 baris sebelum Import.
   - `prefers-reduced-motion: reduce` → semua animasi mati.

---

## 11. Hasil pelajari `PERHITUNGAN!K152:N159` — blok kapasitas per ukuran

Sumber: `excel/mutasi.xls`, sheet `PERHITUNGAN`, baris 152–159.

### 11.1 Isi blok (formula asli, dibaca dari file)

```
L152=BARIS   M152=TOTAL P   N152=DUS
L153 =(5/100)*164   → 8,20      M153 =L153*35 → 287,00     N153 =M153*108 → 30.996,00
L154 =(51/100)*164  → 83,64     M154 =L154*28 → 2.341,92   N154 =M154*132 → 309.133,44
L155 =(15/100)*164  → 24,60     M155 =L155*15 → 369,00     N155 =M155*96  → 35.424,00
L156 =(28/100)*164  → 45,92     M156 =L156*28 → 1.285,76   N156 =M156*120 → 154.291,20
L157 =(1/100)*164   → 1,64      M157 =L157*35 → 57,40      N157 =M157*96  → 5.510,40
                                M158 =ΣM → 4.341,08        N158 =ΣN → 535.355,04
N159 =J154/N158 = 269.453/535.355,04 = 0,503316 → 50,33%
```

Arti:
- **L** = alokasi baris gudang per ukuran = `alokasi% × Total Baris`.
- **M** = kapasitas pallet = `L × pallet per baris` (30X30:35, 25X40:28, **40X40:15**, 20X40:28, 30X60:35).
- **N** = kapasitas dus = `M × standar isi 1 pallet` (108/132/96/120/96).
- **M158** dipakai `C153` sebagai **Total Kapasitas (Pallet)** → 4.341,08.
- **N159** = okupansi gudang **dalam dus** (bukan pallet) → 50,33%.

Artinya: **kapasitas murni fungsi parameter** (alokasi % × Total Baris × pallet/baris × standar isi),
**tidak** bergantung jumlah data. Hanya sisi "terisi" (F/I) yang dari data.

### 11.2 Tiga temuan bug di sheet (dan status aplikasi)

| # | Temuan | Bukti | Aplikasi |
|---|---|---|---|
| B1 | **`H155 = F155/35`** — 40X40 memakai pembagi **35**, padahal pallet/baris 40X40 = **15** (lihat `M155 =L155*15`) | `H155 = 426/35 = 12,1714`; benar `426/15 = 28,40`. Akibatnya `H158 = 77,2571`, padahal benar **93,4857** | **Sudah benar** — `calc` memakai `PalletsPerRow[40X40]=15`; `golden.json.used_rows = 93,485714…` cocok |
| B2 | `M155` di `docs/rumus.md` ditulis `= L155*35` → salah kutip | file asli `=L155*15` (369,00); `24,6×35 = 861` ≠ 369 | Nilai app benar; **dokumen `docs/rumus.md` §4.2 perlu dikoreksi** |
| B3 | `F157 = 31` konstanta tempelan (tanpa formula), juga `C155=54`, `C156=41`, `C160=164` | dump formula: F157 tidak ada | Sudah dihitung dari data/parameter di app |

### 11.3 Bug nyata di aplikasi (hasil pembandingan)

`calc/rekap.go` hanya meng-*append* **5 ukuran kanonik** ke `s.Sizes`:

```go
var sizeOrder = []string{"30X30","25X40","40X40","20X40","30X60"}
...
for _, size := range sizeOrder { s.Sizes = append(s.Sizes, *a) }   // ukuran lain hilang
```

Tetapi `s.DusTotal`, `s.Filled`, `s.Occupancy` menghitung **semua** baris (`agg[r.SizeKey]`).
Pada fixture: 253 baris berukuran non-kanonik (`25X25` 157, `25X50` 54, `40X80` 33, `60X60` 9)
= **278.701 dus** masuk okupansi tetapi **tidak muncul di tabel "Rekap per ukuran"** →
kolom Dus di tabel (Σ 1.880.453) ≠ okupansi (2.159.154). Selain itu loop `AvgHP`/`AvgPickup`
juga terbatas `sizeOrder`, jadi ukuran ekstra yang diberi standar isi **diabaikan** dari
rata-rata HP dan estimasi penuh.

**Perbaikan (`calc/rekap.go`):**
- Bangun daftar ukuran = **kanonik dulu** (urut tetap `sizeOrder`), lalu **ukuran lain** yang
  muncul di data (urut abjad) → semua masuk `s.Sizes`, dengan `CapacityPallet/Dus` dihitung
  dari `RowAllocPct`/`PalletsPerRow`/`DusPerPallet` (0 bila parameter kosong).
- Loop `AvgHP`/`AvgPickup`/share memakai daftar itu, bukan `sizeOrder`.
- Tambah `Summary.OtherSizes` (jumlah ukuran non-kanonik) untuk badge di UI.
- Test baru: fixture penuh → Σ `Sizes.Dus` == `DusTotal`; Σ `Sizes.Pallets` == `Filled`;
  FG21 tetap 4.341,08 / 2.279 / 269.453 / 93,4857 baris terpakai.

### 11.4 UI: tabel "Kapasitas & alokasi" mengikuti K152:N159

`web/js/views/summary.js` — section `sizes` disusun ulang agar 1:1 dengan blok sheet:

| Kolom UI | Sumber | Catatan |
|---|---|---|
| Ukuran | `SizeRecap.Size` | + badge `baru` untuk non-kanonik |
| Baris data | `SizeRecap.Rows` | jumlah baris file (bukan H) — ganti nama dari "Baris" |
| Pallet terisi | `Pallets` | = F |
| Dus terisi | `Dus` | = I |
| Share pallet % | `SharePallet` | = G |
| Share dus % | `ShareDus` | = K |
| Baris terpakai | **baru** `UsedRows = Pallets / PalletsPerRow` | = H (perbaiki B1: pakai 15 utk 40X40) |
| Alokasi % | `RowAlloc` | = parameter L |
| Alokasi baris | **baru** `AllocRows = RowAlloc/100 × TotalRows` | = L |
| Kapasitas pallet | `CapacityPallet` | = M |
| Kapasitas dus | `CapacityDus` | = N |
| Selisih | `CapacityPallet − Pallets` | tetap |

- Footer TOTAL: Σ baris data, Σ pallet, Σ dus, 100%, 100%, Σ baris terpakai, 100%,
  Σ alokasi baris (= Total Baris), Σ kapasitas pallet (**4.341,08**), Σ kapasitas dus
  (**535.355,04**), Σ selisih.
- Keterangan di bawah tabel (bahasa manusia, meniru blok L/M/N):
  `Kapasitas pallet = alokasi% × Total Baris × pallet/baris`, `Kapasitas dus = kapasitas pallet × standar isi`,
  `Okupansi = dus terisi / kapasitas dus` (menegaskan N159 = dus-based).
- `Total Baris` yang dipakai = `Params.TotalRows()` (Σ `CellRows` bila diisi; fallback
  `GridTotalRows` 164) → konsisten dengan §6 (Total baris per cell).

### 11.5 Dokumentasi

- `docs/rumus.md` §4.2: koreksi `M155 = L155*15` (bukan `*35`) dan tambahkan catatan bug
  `H155` (pembagi 35 → seharusnya 15, `H158` benar 93,4857).
- `docs/changelog.md` `[Unreleased]`: catat perbaikan rekap (ukuran non-kanonik ikut tabel)
  + koreksi dokumen rumus.

---

## 12. `H153:H157` — Pallet/baris harus bisa diatur per ukuran & per arsip

**Minta user:** pembagi H (28 vs 35) **tergantung kondisi lapangan**, jadi harus bisa
diatur sendiri **per ukuran** dan **per arsip** — bukan konstanta.

### 12.1 Kondisi sekarang

- Data model **sudah** mendukung: `calc.Params.PalletsPerRow map[string]int`, disimpan
  per arsip di `archives.params_snapshot` (JSON) lewat `PUT /archives/{id}/params` dan
  per profil di `param_profiles.params_json` (`store/params.go`). Tidak perlu migrasi DB.
- `calc/rekap.go` sudah memakai `p.PalletsPerRow[size]` untuk `H` (baris terpakai) dan `M`
  (kapasitas pallet) — jadi mesin hitung sudah per-ukuran, bukan hardcode 28/35.
- **Masalahnya di UI** (`web/js/views/params.js`): section **"Editor profil parameter"** dan
  **"Parameter arsip (snapshot)"** menulis ke **tabel yang sama** (`#p-body`).
  `loadArchiveParams()` memanggil `paintEditor(res.params)` → tabel milik editor profil
  tertimpa nilai arsip. Akibatnya:
  - tidak jelas mana yang sedang diedit (profil vs arsip);
  - memilih profil lain (`#pr-list`) menimpa nilai arsip yang belum disimpan;
  - `#p-save-arsip` membaca tabel yang mungkin sudah berisi nilai profil → salah simpan.
- Default `PalletsPerRow` (`calc.DefaultParams`) = 35/28/15/28/35 — hanya titik awal.

### 12.2 Rencana UI (`web/js/views/params.js`)

Pisahkan dua editor yang benar-benar independen:

| Section | Tabel | Sumber nilai | Aksi |
|---|---|---|---|
| **Editor profil parameter** | `#pr-body` (baru) | `S.current.params` | Simpan/Update/Clone profil |
| **Parameter arsip** | `#p-arsip-body` (baru) | `GET /archives/{id}/params` | `Simpan ke arsip` (`PUT`) |

- Kolom tabel parameter (profil **dan** arsip): `Ukuran | Dus/pallet | Pallet/baris | Alokasi %`.
  - `Pallet/baris` = kolom H di sheet → **bebas diubah per ukuran**, hint:
    "tergantung kondisi lapangan (mis. 40X40 = 15, 25X40 = 28)".
  - Tombol bantu `Isi 28` / `Isi 35` per baris + `Isi semua 28` / `Isi semua 35` untuk kerja cepat.
  - Lock per kolom (`dus`, `palletrow`, `alloc`) tetap, tapi **state lock terpisah** untuk
    profil (`S.locksProf`) dan arsip (`S.locksArsip`).
- Daftar ukuran di tabel arsip =
  **ukuran parameter arsip** ∪ **ukuran hasil deteksi file** (§7 `/inspect`, dari prefs arsip
  `detectedSizes`) ∪ **ukuran data arsip** (`GET /archives/{id}/cells` tidak cukup →
  tambah `sizes` di respons `/archives/{id}/params` atau pakai `summary.Sizes`), urut:
  5 kanonik dulu lalu sisanya abjad.
  → ukuran ekstra yang muncul di file langsung punya baris untuk diisi.
- Validasi sebelum simpan (toast `warn`, tidak memblokir):
  - `Σ Alokasi % ≠ 100` → peringatan "total alokasi 98% (seharusnya 100%)";
  - `Pallet/baris = 0` pada ukuran yang punya data → "baris terpakai tidak bisa dihitung";
  - `Dus/pallet = 0` → `Total P` akan 0.
- `Total Baris` (dipakai L/M) tetap dari section **Total baris per cell** (`CellRows`) —
  tidak berubah, tapi tampilkan di atas tabel arsip: "Total Baris aktif: **300** (Σ 13 cell)".

### 12.3 Ringkasan (`web/js/views/summary.js`)

- Tabel "Kapasitas & alokasi" (§11.4) menampilkan kolom **Pallet/baris** (dari parameter aktif)
  di samping **Baris terpakai** (H), supaya terlihat pembagi mana yang dipakai.
- Tombol kecil di header tabel: `Ubah parameter` → `Router.go('params')` (satu sumber kebenaran;
  tidak ada edit inline di Ringkasan agar tidak ada dua jalur simpan).

### 12.4 Backend

- **Tidak ada perubahan skema.** `PUT /archives/{id}/params` sudah menyimpan seluruh map
  (`DusPerPallet`, `PalletsPerRow`, `RowAllocPct`, `CellRows`, `Days`).
- Tambahan respons `GET /archives/{id}/params`: `sizes` (gabungan ukuran parameter + ukuran
  data arsip) supaya tabel arsip tahu baris apa saja yang harus dirender tanpa menebak.
- `importParams` (POST /import) tetap: `params` dari form menang atas profil → nilai
  `PalletsPerRow` hasil edit user ikut tersimpan ke snapshot arsip baru.

### 12.5 Verifikasi

- Ubah `Pallet/baris` 40X40 dari 15 → 35 pada satu arsip → `M155` (kapasitas pallet 40X40)
  naik `24,6×15=369` → `24,6×35=861`, `M158` 4.341,08 → 4.833,08, `H155` (baris terpakai)
  28,40 → 12,17. Arsip lain **tidak** berubah.
- Ubah `Pallet/baris` 30X30 35 → 28 → `M153` 287 → 229,6; kapasitas total ikut turun.
- `Σ Alokasi %` diubah 100 → 90 → peringatan muncul, nilai tetap tersimpan bila user mau.
- Reload halaman → nilai per arsip tetap (snapshot), profil tidak tercemar.

---

## 13. Pelajari `PERHITUNGAN!I152:I158` — penentuan jumlah dus per ukuran

### 13.1 Isi & cara kerja (dibaca dari file, bukan ingatan)

```
I1 = "Total P"    (header)   I152 = "TERISI DUS"
I153 = SUM(H2:H5,H57:H61,H99,H137:H138,H150)                → 12.785
I154 = SUM(H8:H34,H63)                                      → 138.290
I155 = SUM(H151,H139:H149,H100:H136,H64:H98,H62,H6:H7)      → 39.453
I156 = SUM(H35:H55)                                         → 75.980
I157 = SUM(H56)                                             → 2.945
I158 = SUM(I153:I157)                                       → 269.453 (= J154)
```

- **I = Σ kolom H (**`Saldo Akhir`) PER UKURAN**, dengan **range baris hardcoded**.
- **I memakai nilai hasil hitung (PERHITUNGAN sendiri), bukan `BEFORE!SaldoAkhir`.** Bukti:
  baris `PERHITUNGAN` 71 (`K OAKWOOD CREAM 40.00X40.00`, lot 42K) berisi `H = 0` —
  sementara `BEFORE` baris 71 menulis 86. Jadi sheet sudah memakai hasil hitung (0),
  sama seperti aplikasi. `Σ H2:H151 = 269.453` = `I158`; selisih `Σ BEFORE!SaldoAkhir`
  (269.539) hanya baris 71 = 86.
- `I158 = J154 = 269.453` = total dus seluruh cell → dipakai `N159 = J154/N158` (okupansi dus).
- **K = I/J$154** → share dus per ukuran.

### 13.2 Hasil verifikasi silang (fixture, 150 baris `PKF-FG21`)

| Ukuran | Sheet I (hardcoded) | Hitung via `NormalizeSize(Item Name)` | Cocok |
|---|---|---|---|
| 30X30 | 12.785 | 12.785 | ✅ |
| 25X40 | 138.290 | 138.290 | ✅ |
| 40X40 | 39.453 | 39.453 | ✅ |
| 20X40 | 75.980 | 75.980 | ✅ |
| 30X60 | 2.945 | 2.945 | ✅ |
| **Total** | **269.453** | **269.453** | ✅ |

Juga dicek: **0 baris salah kelompok** — 150 baris di dalam `I153:I157` semuanya
`NormalizeSize(Item Name)` == label ukuran barisnya. Dan **Σ Total P per ukuran** hasil
normalisasi == `F153:F157` persis (122 / 1058 / 426 / 642 / 31).
→ Artinya: **pengelompokan berdasarkan Item Name (size normalization) menghasilkan angka
sheet apa adanya**, jadi rumus aplikasi sudah benar secara nilai; yang salah hanya
*kelengkapan daftar ukuran* (§11.3) dan *range hardcoded* (bukan masalah app).

### 13.3 Perbedaan penting aplikasi vs sheet (dan keputusan)

| Hal | Sheet | Aplikasi sekarang | Keputusan |
|---|---|---|---|
| Sumber dus | `Saldo Akhir` **file** (H) | `SaldoCalc` (hitung ulang) | **Pakai hitung ulang** (rules §5: baris 71 file salah; app pakai 0). Selisih hanya baris 71: 86 dus |
| Cakupan | hanya cell `PKF-FG21` (150 baris contoh) | seluruh arsip, ikut seleksi cell | Dipertahankan (scope `?cell=`) |
| Ukuran | 5 label manual | normalisasi Item Name (9 ukuran di data) | Semua ukuran masuk rekap (§11.3) |
| Baris 71 | ikut nilai file | mismatch ditandai, pakai hitung | Tetap; mismatch dilaporkan |

### 13.4 Rencana teknis (penegasan, sudah tercakup §11)

1. `calc/rekap.go`: `Dus` per ukuran dihitung dari `r.SaldoCalc` yang dikelompokkan
   `r.SizeKey` (= `NormalizeSize(ItemName)`), **bukan** range baris — supaya arsip nyata
   (1.643 baris, 13 cell, 9 ukuran) tetap benar.
2. `SizeKey` dipakai konsisten sebagai kunci agregasi `Dus/Pallets/Rows/ShareDus` (sudah).
3. Tambah test regresi baru `calc/rekap_test.go`:
   - fixture FG21 → `Sizes` = 5 kanonik dengan angka sheet (12.785 / 138.290 / 39.453 /
     75.980 / 2.945), `DusTotal` 269.453;
   - fixture penuh → Σ `Sizes.Dus` == `DusTotal` == 2.159.154 (dengan baris 71 = 0),
     Σ `Sizes.Pallets` == `Filled` == 17.064;
   - ukuran non-kanonik muncul di `Sizes` (25X25/25X50/40X80/60X60).
4. UI (§11.4): kolom "Dus terisi" = Σ SaldoCalc per ukuran; footer TOTAL harus sama
   dengan `DusTotal` (2.159.154 pada fixture penuh / 269.453 pada FG21).
5. `docs/rumus.md` §4.2: catat bahwa I153:I157 **range hardcoded** + memakai `Saldo Akhir`
   file, sedangkan aplikasi mengelompokkan lewat `NormalizeSize` dan memakai hasil hitung.

### 13.5 Bukti eksekusi nyata (Go `calc`, fixture asli)

Dijalankan `importer.Import` → `calc.Compute` → `calc.ComputeSummary` pada `excel/mutasi.xls`:

**Scope `PKF-FG21` (150 baris) — cocok 100% dengan sheet `I153:I157`:**

| Ukuran | `Sizes.Dus` app | Sheet I | `Pallets` | Sheet F | `CapacityPallet` | Sheet M |
|---|---|---|---|---|---|---|
| 30X30 | 12.785 | 12.785 ✅ | 122 | 122 ✅ | 287,00 | 287,00 ✅ |
| 25X40 | 138.290 | 138.290 ✅ | 1.058 | 1.058 ✅ | 2.341,92 | 2.341,92 ✅ |
| 40X40 | 39.453 | 39.453 ✅ | 426 | 426 ✅ | 369,00 | 369,00 ✅ |
| 20X40 | 75.980 | 75.980 ✅ | 642 | 642 ✅ | 1.285,76 | 1.285,76 ✅ |
| 30X60 | 2.945 | 2.945 ✅ | 31 | 31 ✅ | 57,40 | 57,40 ✅ |
| **Total** | **269.453** | 269.453 ✅ | **2.279** | 2.279 ✅ | **4.341,08** | 4.341,08 ✅ |

→ **Normalisasi ukuran dari Item Name mereproduksi blok I152:I158 persis.** `DusTotal`
269.453, `Occupancy` 50,33%, `CapacityDus` 535.355,04 — semua sama.

**Scope seluruh arsip (1.643 baris) — di sini bug §11.3 terlihat:**

```
rows=1643  filled=17064  dus=2159154  capPal=4341.08  capDus=535355.04  occ=403.31%
size      rows  pallets       dus
30X30      298     2130    221073
25X40      427     6882    888109
40X40      347     4284    404500
20X40       39      665     78162
30X60      279     3103    288609
Σ tabel             17064   1880453   ← DusTotal 2.159.154, selisih 278.701
```

- `Σ Sizes.Pallets` = 17.064 = `Filled` ✅ (kebetulan cocok karena 4 ukuran non-kanonik
  punya `DusPerPallet = 0` → `TotalP = 0`).
- `Σ Sizes.Dus` = 1.880.453 ≠ `DusTotal` 2.159.154 ❌ → **278.701 dus tidak tampil di tabel**.
- `Occupancy` 403% → wajar untuk seluruh gudang (kapasitas parameter 164 baris vs isi 1.643
  baris data). Bukan bug, tapi menunjukkan kapasitas parameter harus disesuaikan
  (`CellRows`, §12) bila dipakai untuk arsip penuh.

---

## 14. Windows portable — native app window (bukan Chrome), ikon taskbar, port bentrok

**Minta:** `.exe` portable harus membuka **aplikasi native** seperti atlas-go — bukan Chrome,
ikon ZIGMA di taskbar, opsi translate Chrome dimatikan, port bentrok ditangani (autokill
instance ZIGMA lama, pakai port yang **sama**, bukan pindah port).

### 14.1 Kondisi sekarang

`window_windows.go`:
1. `msedgewebview2.exe --app=url` → ini **runtime WebView2**, bukan host app; dipanggil
   langsung tanpa window host → sering tidak muncul / tidak punya ikon sendiri.
2. Fallback `msedge.exe` / `chrome.exe` `--app=` → masih terlihat sebagai Edge/Chrome
   (ikon taskbar = Edge, ada menu translate).
3. Fallback `rundll32 url.dll,FileProtocolHandler` → **browser default penuh** (tab + address bar).

`main.go` `bindAll()`: bila port terpakai → `terminate()` hanya jika `zigma.port` cocok PID +
`isOwnProcess`; kalau gagal → **pindah ke port+1..+99** (melanggar "wajib port sama").

### 14.2 Rencana — host window native WebView2 (Go, tanpa CGO)

- Tambah dependensi (sudah ada di module cache, offline-aman):
  `github.com/jchv/go-webview2` (+ `go-winloader`, `golang.org/x/sys`).
  `WebView2Loader.dll` **sudah di-embed** oleh paket (`webviewloader`), jadi tetap
  single-file portable.
- `window_windows.go` dirombak:
  ```go
  func openWindow(url string) bool {
      w := webview2.NewWithOptions(webview2.WebViewOptions{
          Debug: false, AutoFocus: true,
          DataPath: filepath.Join(dataDir, "webview2"),
          WindowOptions: webview2.WindowOptions{
              Title: "ZIGMA", Width: 1280, Height: 860, IconId: 1, Center: true,
          },
      })
      if w == nil { return false }        // runtime WebView2 tidak ada → fallback
      w.Navigate(url)
      w.Run()                              // blok sampai window ditutup
      return true
  }
  ```
  - `IconId: 1` = ikon aplikasi dari resource `.syso` (lihat 14.3) → **ikon ZIGMA di taskbar**,
    bukan ikon browser.
  - Window ditutup → `Run()` kembali → proses keluar (server ikut berhenti).
  - `openWindow` harus dipanggil **di goroutine utama** Windows (thread UI); `main.go`
    menyesuaikan: server jalan di goroutine, window di main thread.
- **Fallback berlapis** (runtime WebView2 tidak terpasang):
  1. `msedge.exe --app=url` dengan profil terisolasi + `--disable-features=msEdgeTranslate`
     (matikan translate), `--no-first-run`, `--no-default-browser-check`.
  2. `rundll32` (terakhir, tetap ada supaya app tidak mati).
- **Matikan translate**: WebView2 → `CoreWebView2Settings` (via `edge` package) atau env
  `WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--disable-features=msEdgeTranslate,Translate`
  sebelum window dibuat. Untuk fallback Edge/Chrome → flag `--disable-features=Translate,msEdgeTranslate`.

### 14.3 Ikon aplikasi (taskbar)

- Sumber tunggal: `web/assets/logo.svg` (SVG 64×64, `#5B6CF0` + glyph Z).
- Saat build: raster ke multi-size `.ico` (256/128/64/48/32/24/16) memakai `rsvg-convert`
  + `convert` (sudah tersedia), simpan `assets/zigma.ico`, **di-embed** (`go:embed`).
  Sudah diuji: menghasilkan ICO 7 ukuran, 32bpp.
- Runtime (tanpa toolchain windres — mesin build **tidak** punya `windres`/`rsrc`):
  1. Tulis `zigma.ico` dari embed ke `dataDir/zigma.ico` (sekali, bila belum ada/berubah).
  2. `LoadImageW(NULL, path, IMAGE_ICON, 0, 0, LR_LOADFROMFILE|LR_DEFAULTSIZE)`
  3. `SendMessageW(hwnd, WM_SETICON, ICON_BIG/SMALL, hIcon)` setelah `Create()` →
     **ikon taskbar = ZIGMA**, bukan Edge/Chrome.
  - `hwnd` dari `w.Window()` (go-webview2 menyediakannya).
- `ponytail:` ikon **file exe** di Explorer tetap ikon default karena butuh resource `.syso`
  (perlu `windres`/`rsrc` yang tidak ada di mesin build). Tambahkan bila toolchain disediakan:
  `zigma.syso` dari `versioninfo.rc` + `IDI_ICON1`, sisipkan sebelum `go build`.
  Window + taskbar (yang diminta user) sudah tertangani lewat runtime.
- Linux tidak berubah (`ui.go` + `--class=zigma`).

### 14.4 Port: wajib sama, autokill instance ZIGMA

`main.go` + `bindAll` diubah:

1. **Sebelum bind**, cek `probeHealth(port)`:
   - health OK **dan** `h.App == AppName` **dan** token cocok `zigma.port` → instance ZIGMA
     sudah jalan → `openWindow` ke port itu, keluar (tidak start kedua). *(sudah ada di
     `reuseExisting`, dipertahankan)*.
2. Port terpakai tetapi health bukan ZIGMA (proses lain / instance zombie):
   - `readPortInfo()` → bila `info.Port == port` dan `processAlive(info.PID)` dan
     `isOwnProcess(info.PID, info.Exe)` → `terminate()` lalu **bind ulang port yang sama**.
   - `isOwnProcess` Windows diperbaiki: sekarang hanya cek nama mengandung "zigma"; ubah
     memakai `processExe(pid)` dan bandingkan dengan `exePath()` (fallback nama
     `zigma-go_V*_portable.exe`).
   - Bila tetap gagal (proses bukan ZIGMA), **jangan pindah port**: log jelas
     ("port 40110 dipakai proses lain: <nama> (PID)") lalu keluar dengan exit code != 0.
     Alasan: user minta port wajib sama; pindah port membuat bookmark/link lama mati.
3. Hapus loop `port+1..+99` dan port acak dari `bindAll` (kecuali `-port 0` eksplisit =
   OS pilih port, untuk test).
4. `zigma.port` ditulis setelah bind sukses (sudah), dihapus saat keluar (sudah).
5. Tambah retry bind 3× dengan jeda 250 ms setelah `terminate` (TIME_WAIT / proses lambat mati).

### 14.5 Main thread & lifecycle

- `main.go` (windows): `go serve()` lalu `openWindow(url)` di main thread; saat window
  ditutup → kirim sinyal shutdown (`srv.Close()`) lalu keluar.
- Linux tetap seperti sekarang (openWindow tidak blocking).

### 14.6 Verifikasi

- Build: `./build.sh` menghasilkan exe dengan ikon (cek `wrestool -l` atau buka Properties).
- Windows (manual): double-click exe → **tidak** ada jendela cmd, **tidak** ada tab/address bar
  Chrome, ikon taskbar = ZIGMA, menu translate tidak muncul.
- Port: jalankan exe dua kali → instance kedua langsung menampilkan window instance pertama
  (port sama, tidak ada proses baru).
- Simulasi zombie: `taskkill /F` server lalu tinggalkan proses → jalankan lagi → PID lama
  dibunuh, port sama dipakai.
- Port dipakai proses lain (mis. `python -m http.server 40110`) → app keluar dengan pesan
  jelas, **tidak** diam-diam pindah port.
- `go test ./...` tetap hijau (test tidak menyentuh window).
