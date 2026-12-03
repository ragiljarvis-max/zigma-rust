# Changelog PRD

Riwayat versi dokumen PRD ZIGMA. Versi lama tidak dihapus; folder `prd/vX.Y.Z/`
menjadi arsip. Format mengikuti Keep a Changelog; bahasa Indonesia.

## [v0.3.0] — 2026-10-21

### Ditambahkan
- **Multi-cell analytics.** `Nama Cell` (kolom `C` `BEFORE`) jadi dimensi kelas
  satu: filter multi-select, group-by `Cell/Ukuran/Merek/Unit` + subtotal,
  matriks cell×ukuran, rekap per cell, penanda "cell baru". Fixture hanya FG21;
  multi-cell diuji lewat fixture sintetis `testdata/multicell.xlsx` (FR-2001…2008).
- **Seleksi cell (hitung + export).** Persisten per arsip (`cell_selection`);
  default kosong = semua cell; cell terlewat keluar dari KPI/rekap/okupansi/
  estimasi/export; terpisah dari filter tampilan; arsip terkunci → beku
  (FR-2010…2015).
- **Grafik uPlot (user pilih jenis).** line/area/stepped/bar/grouped/stacked/100%
  stacked/scatter/heatmap; donut/gauge diganti 100% stacked + bar ambang okupansi;
  animasi rAF; ikut filter + seleksi; tabel fallback a11y; `destroy()` saat swap;
  tren lintas periode P1 (FR-2101…2110).
- **Workspace multi-view.** Panel `BEFORE` + `AFTER` aktif; `PERHITUNGAN` opsional
  (default tersembunyi). Mode: snippet all (default) · focus one · tiled · sheet
  tabs. Linked filter + scroll default aktif; cross-highlight via `source_row`;
  diff saldo disorot; **ringankan/tampilkan manual tanpa auto-unmount** + indikator
  DOM (FR-2201…2215).
- **8 KPI resmi (blok `AFTER` 153–160)** persis label sheet; semua dihitung; tooltip
  rumus; per cell + agregat (FR-407a…407i, §7.9).
- **Rata-rata HP & Pengambilan** berbasis rumus blok 161–168 (verbatim + 2 bug
  diperbaiki); basis default per item, opsi per hari (§7.10).
- Diagram baru `cell-analytics` dan `workspace-layout` (total 13 PNG).
- Milestone **M3.5** (multi-cell, seleksi, grafik, workspace); acceptance
  §17.9 & §17.10; NFR §8.11 (budget klien, JS ≤60 KB gzip) & §8.12 (workspace/
  unrender); keputusan tertunda §20.8/§20.9.

### Diubah
- **Target kebenaran = sheet `AFTER`** (bukan `PERHITUNGAN`); `PERHITUNGAN` hanya
  penjelasan pemetaan + asal rumus. Acceptance §17.1 dibanding nilai-per-nilai.
- Data model `archives.cell_selection`; dependency `uPlot 1.6.32`.
- API: `/cells`, `/archives/{id}/cells`, `/summary?group=cell`, `/series`, `/rows`.
- UI: papan 8 KPI, workspace, papan grafik, panel seleksi cell (§12.11–12.14).
- Motion: katalog bertambah grafik masuk, panel buka/tutup, morph swap (§14.3).
- Badge README → PRD v0.3.0.

### Tetap
- Archive tree + lock/soft delete/duplikat, backup `.zgb`, export XLSX berformat,
  14 tema, port lifecycle, glibc-free, tanpa Docker.

## [v0.2.0] — 2026-10-21

### Ditambahkan
- Import tanpa nama file (deteksi struktur) + registry layout `v1`/`v2`.
- Archive tree hybrid `YYYY/MM`, lock/unlock, duplikat deep copy, soft delete.
- Export XLSX berformat/interaktif; backup/restore `.zgb`.
- Diagram `archive-tree`, `xlsx-anatomy`; milestone M2.5 & M4.5.

## [v0.1.0] — 2026-10-21

### Ditambahkan
- PRD pertama: 20 section + Lampiran A–I, dua bahasa, anchor identik; 14 tema;
  generator `prdgen` + validasi; 9 diagram PNG.