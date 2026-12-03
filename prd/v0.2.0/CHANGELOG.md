# Changelog PRD

Riwayat versi dokumen PRD ZIGMA. Versi lama tidak dihapus; folder `prd/vX.Y.Z/`
menjadi arsip. Format mengikuti Keep a Changelog; bahasa Indonesia.

## [v0.2.0] — 2026-10-21

### Ditambahkan
- **Import tidak bergantung nama file.** Nama file/folder ERP bebas; data
  ditemukan dari struktur. Bila sheet `BEFORE` tidak ada, semua sheet dipindai
  untuk baris header yang cocok (FR-111, FR-112).
- **Registry layout `BEFORE`.** `v1` = 32 kolom saat ini; `v2` (mis.
  `mutasiv2.xls/xlsx`) menyusul tanpa mengubah inti. Layout tak dikenal ditolak
  dengan diff kolom + daftar sheet (FR-113, FR-114). Peta kolom manual P2 (FR-115).
- **Archive tree hybrid.** Grup otomatis `YYYY/MM` dari periode + folder manual;
  arsip baru otomatis mendarat di `YYYY/MM`; cell disimpan sebagai field + filter,
  bukan folder (FR-1601…FR-1613).
- **Lock/unlock arsip + folder** (folder mewarisi ke anak), **duplikat deep copy**
  (baris + snapshot parameter, hasil unlocked), **soft delete** ke Sampah +
  restore, hard delete hanya dari Sampah.
- **Export XLSX berformat & interaktif** mirip `AFTER`: sheet
  `AFTER`/`PARAMETER`/`RINGKASAN`/`KUALITAS`, formula hidup, defined names,
  coloring, freeze panes, autofilter/table, data validation, conditional
  formatting, hyperlink, komentar, proteksi sheet dengan sel parameter dibuka,
  `fullCalcOnLoad` (FR-709…FR-713).
- **Backup/restore `.zgb`** (zip: `archive.json` + `rows.csv` + sha256) per
  arsip/folder + backup DB penuh, restore dengan konfirmasi konflik dan verifikasi
  sha256 (FR-1901…FR-1908).
- **Diagram baru**: `archive-tree` dan `xlsx-anatomy`.
- Milestone **M2.5** (archive tree) dan **M4.5** (export XLSX + backup/restore);
  Acceptance §17.8; risiko layout berubah; keputusan tertunda §20.7.

### Diubah
- Model data: `imports` → `archives` (tambah `parent_id`, `kind`, `auto`, `locked`,
  `deleted_at`, `layout_version`, `params_snapshot`); `stock_rows.archive_id`.
- API: endpoint `archives` (CRUD, lock/unlock, duplicate, restore, export, backup),
  `backups`, `restore`.
- UI: sidebar menambah **Arsip** dan **Sampah**; komponen archive tree + badge.
- Badge README → PRD v0.2.0; `prd/README.md`, `docs/rules.md`,
  `docs/pemahaman-excel.md` diperbarui (nama file bebas, deteksi struktural).

### Tetap
- 14 preset tema, motion system, port lifecycle, glibc-free, tanpa Docker.

## [v0.1.0] — 2026-10-21

### Ditambahkan
- PRD pertama: 20 section + Lampiran A–I, dua bahasa, anchor identik.
- 14 preset tema, generator `prdgen` + validasi, 9 diagram PNG.
- Lampiran F (ERP Vue) sebagai informational.