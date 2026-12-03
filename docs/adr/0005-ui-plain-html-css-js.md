# ADR 0005 — UI: SPA plain HTML/CSS/JS (gaya atlas-go)

- Status: Accepted (menggantikan ADR 0001)
- Tanggal: 2026-10-22

## Konteks
UI berbasis `templ` + HTMX + daisyUI dinilai kurang memuaskan secara tampilan.
Aplikasi tetap harus satu biner Go statis, offline, bebas glibc, di-embed.
Referensi gaya: **atlas-go** (spesifikasi milik penulis sendiri) — shell + sidebar
collapsible, tema berbasis CSS var, persist IndexedDB KV, debug inspector.

## Keputusan
- **SPA plain HTML/CSS/JS** (tanpa framework/build), di-embed `go:embed all:web`.
- **Router hash**; Go menyajikan `index.html` + aset + fallback SPA; API `/api/v1` tetap.
- **Sidebar** collapsible 216↔60px, grup collapsible + persist KV, tooltip float.
- **12 tema** sendiri di `web/css/themes.css` (default Nimbus Soft), tiap tema beda ≥6 sumbu.
- **Persistensi**: IndexedDB KV (`web/js/kv.js`, fallback localStorage), key `zigma-*`.
- **Chart**: Apache ECharts (vendored, lazy). Switcher thumbnail, reaktif, export lengkap.
- **Ikon**: Tabler Icons (MIT) outline, inline SVG (`web/js/icons.js`).
- **Debug**: inspector elemen + panel diagnosa (paritas atlas-go), frontend-only.

## Konsekuensi
- `templ`, HTMX, idiomorph, json-enc, daisyUI, Tailwind build dihapus dari aplikasi.
- `tool/tailwind/` tidak lagi dipakai aplikasi (PRD memakai `web/css/themes.css`).
- Build tetap `go build`; tanpa node/npm saat build maupun runtime.
- Aset UI di-commit; runtime 100% offline.
