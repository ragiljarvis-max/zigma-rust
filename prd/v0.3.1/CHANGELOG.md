# Changelog PRD

## [v0.3.1] — 2026-10-21

### Diperbaiki (koreksi angka agar konsisten)
- **40X40 `pallet/baris` = 15** (sebelumnya 35). Wajib agar konsisten dengan angka
  emas yang saling mengunci: kapasitas **4.341,08** pallet dan **535.355,04** dus
  dengan okupansi **50,33%**. Dengan 35, kapasitas menjadi 4.833,08 (salah).
- **Estimasi Penuh (Hari)** dihitung dari `avgHP` penuh: **38,004458**, bukan
  **38,186666** (sheet memakai konstanta tempelan `C155 = 54`). Sesuai aturan
  "tanpa konstanta tempelan".
- `used_rows` mengikuti pallet/baris yang sama: **93,485714** (sebelumnya 77,2571).
- Koreksi diterapkan di §7.3, §7.9, §17.1, Lampiran B.5, dan `testdata/golden.json`.

### Ditambahkan
- **§1.7 Status implementasi** (ID/EN): M0–M5 sudah ada di repo sebagai vertical
  slice; `templ`, grafik uPlot, workspace multi-view, archive tree lanjutan, dan
  backup/restore `.zgb` belum.

### Catatan
- Nilai yang tidak berubah: dus 269.453, terisi 2.279, kapasitas 4.341,08,
  kapasitas dus 535.355,04, okupansi 50,33%, avgHP 54,258898, avgPickup 41,
  pemasukan bersih 13,258898, mismatch 1 (baris 71).

## [v0.3.0] — 2026-10-21

### Ditambahkan
- Multi-cell, seleksi cell, grafik uPlot (rencana), workspace multi-view, 8 KPI,
  target kebenaran = sheet `AFTER`. Lihat `prd/v0.3.0/CHANGELOG.md`.

## [v0.2.0] — 2026-10-21
## [v0.1.0] — 2026-10-21