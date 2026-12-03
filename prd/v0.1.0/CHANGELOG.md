# Changelog PRD

Riwayat versi dokumen PRD ZIGMA. Versi lama tidak dihapus; folder `prd/vX.Y.Z/`
menjadi arsip. Format mengikuti Keep a Changelog; bahasa Indonesia.

## [v0.1.0] — 2026-10-21

### Ditambahkan
- PRD pertama, 20 section + Lampiran A–I, dua bahasa (Indonesia/English) dengan
  anchor identik (`#sX-Y`).
- Section: Document Control, Ringkasan Produk, Latar & Bukti, Persona, Scope,
  Functional Requirements (`FR-1xx`…`FR-9xx`), Aturan Bisnis & Rumus, NFR
  (`NFR-1xx`…`NFR-10xx`), Arsitektur & Stack, Model Data, API `/api/v1`, UI/UX,
  Theme Presets (14), Motion System, Keamanan & Batas, Build & Rilis,
  Acceptance & Testing, Milestone M0–M6, Risiko, Keputusan Tertunda.
- Lampiran A peta 100 improvement (P0/P1/P2), B angka emas (rujuk
  `testdata/golden.json`), C data dictionary 32 kolom `BEFORE`, D glosarium,
  E Theme Gallery live 14 preset, F ERP Vue (**INFORMATIONAL — NOT IN SCOPE**),
  G motion catalogue, H ringkasan ADR, I diagram index.
- 9 diagram PNG (@2x) dari sumber SVG di `img/src/`.
- Generator `prd/tools/prdgen` (Go + goldmark): MD→HTML, TOC 3 level, sidebar,
  theme picker, gallery; validator token tema, kontras, aturan 6 sumbu, paritas
  anchor, dan larangan URL eksternal.

### Catatan
- Keputusan yang dikunci: Pico + HTMX + templ, 14 tema (8 light, 6 dark, nama
  English), port lifecycle 5 digit, glibc-free tanpa Docker, data portable.

### Diketahui
- Gambar: sumber SVG dirender PNG @2x; JPG ditunda.
- Lampiran F bersifat pengetahuan; tidak ada FR/NFR/milestone untuk ERP.