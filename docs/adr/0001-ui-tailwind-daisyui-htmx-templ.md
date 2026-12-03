# ADR 0001 — UI: Tailwind CSS v4 (daisyUI) + HTMX + templ

- Status: Superseded oleh ADR 0005 (2026-10-22)
- Tanggal: 2026-10-22

## Konteks
ZIGMA adalah binary Go statis, offline, glibc-free, di-embed. UI harus jalan tanpa node, tanpa bundler, tanpa CDN. Aplikasi butuh tabel besar, filter, export, dan tema. Awalnya direncanakan Pico CSS (v0.1.0); diganti total ke daisyUI agar tampilan dashboard/ERP konsisten dan komponen cepat.

## Keputusan
- Utility CSS: Tailwind CSS v4 dibangun lewat **Standalone CLI** (`tool/tailwind/build.css.sh`), tanpa node/npm; hasil `web/assets/app.css` di-commit.
- Komponen + tema: **daisyUI 5.7.50** — 30 preset tema (`[data-theme=...]`).
- Pemetaan token lama daisyUI → `theme/bridge.css` (dipakai PRD + aplikasi); `tokens.css` hanya struktural.
- Interaksi server-driven: HTMX v2 + `idiomorph` + `json-enc` (vendored).
- Template UI: `templ` (typing, komponen, LSP). Generator PRD tetap `html/template`.
- Animasi: CSS native + View Transitions API; tanpa library animasi besar.

## Konsekuensi
- Build app tetap `go build`; CSS dibangun sekali oleh Tailwind Standalone (tidak butuh node).
- `*_templ.go` wajib di-commit; CI cek `templ generate` + `git diff --exit-code`.
- CSS hasil build (≈56 KB) di-commit agar runtime tetap offline 100%.
- `erp_theme/` (tema intranet pihak ketiga) dibatalkan — tak dipakai karena lisensi.
