# Changelog PRD

## [v0.6.0] — 2026-10-22

### Diubah (UI saja)
- UI berpindah ke **SPA plain HTML/CSS/JS** (tanpa `templ`, HTMX, daisyUI).
- **Sidebar collapsible ala atlas-go**: 216↔60px, `body.side-collapsed`,
  grup collapsible + persist (KV), collapsed ikon-saja / expanded ikon+label,
  tooltip float, breakpoint 760/825.
- **12 tema** sendiri (default **Nimbus Soft** light), tiap tema beda ≥6 sumbu.
- **Chart Apache ECharts**: switcher dropdown + thumbnail SVG statis, reaktif,
  export lengkap (PNG, PNG+tabel angka, SVG, CSV, XLSX via Go), persist per-arsip.
- **Tabler Icons** outline (inline SVG).
- **Persistensi IndexedDB KV** (`zigma-*`).
- **Debug Inspector** (hover/klik salin JSON + panel diagnosa, ESC keluar).
- Ikon: HTML/CSS/JS; hapus dependensi templ.

## [v0.5.0] — 2026-10-22
## [v0.4.1] — 2026-10-21
## [v0.4.0] — 2026-10-21
## [v0.3.2] — 2026-10-21
## [v0.3.1] — 2026-10-21
## [v0.3.0] — 2026-10-21
## [v0.2.0] — 2026-10-21
## [v0.1.0] — 2026-10-21
