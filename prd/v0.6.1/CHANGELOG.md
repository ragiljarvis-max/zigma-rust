# Changelog PRD

## [v0.6.1] — 2026-10-22

### Diubah (penyempurnaan menyeluruh, UI saja)
- **§1.7 status** diselaraskan ke SPA v0.4.0.
- **§6.20 Grafik** ditulis ulang ke **Apache ECharts** (13 jenis, switcher +
  thumbnail, reaktif, export PNG/PNG+tabel/SVG/CSV/XLSX, persist per-arsip).
- **§6.23 baru — Navigasi sidebar**: collapse, nested 1 level, flyout, badge,
  keyboard, cari, pin, resize, drawer mobile.
- **§9** arsitektur/dependensi: buang `templ`/HTMX/idiomorph/auto-animate/uPlot;
  aturan UI (HTML/CSS/JS); sumber tema tunggal.
- **§8.11** anggaran klien (ECharts lazy); **§11.5** aset statis + SPA fallback;
  **+ endpoint `/api/v1/export.chart.xlsx`**, hapus `/partials/*` & `kpi.html`.
- **§12** layout/navigasi, komponen, responsif (drawer mobile), papan grafik,
  **§12.15 baru — Debug Inspector**.
- **§13** 12 tema yang benar (Nimbus Soft … Nord Fjord), picker + KV.
- **§14** buang morph engine; **§16/§17/§18/§19** selaras (tanpa templ/uPlot).
- **§20** tambah deferred: CRUD folder manual, paging server-side.

## [v0.6.0] — 2026-10-22
## [v0.5.0] — 2026-10-22
## [v0.4.1] — 2026-10-21
## [v0.4.0] — 2026-10-21
## [v0.3.2] — 2026-10-21
## [v0.3.1] — 2026-10-21
## [v0.3.0] — 2026-10-21
## [v0.2.0] — 2026-10-21
## [v0.1.0] — 2026-10-21
