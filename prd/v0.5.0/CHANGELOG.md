# Changelog PRD

## [v0.5.0] — 2026-10-22

### Diubah
- **UI & tema pindah total ke daisyUI**: Tailwind CSS v4 (Standalone, tanpa node)
  + daisyUI 5.7.50, **30 preset tema** menggantikan 14 preset custom.
  - `tool/tailwind/input.css` + `build.css.sh` → `web/assets/app.css` (di-commit).
  - `theme/`: `bridge.css` (pemetaan daisyUI → token lama), `tokens.css`
    (struktural), `themes.json` (30 daisyUI); `themes.css` dihapus.
  - `layout.templ`/`partials.templ`: komponen daisyUI (`navbar`, `drawer`,
    `card`, `btn`, `table`, `badge`, `checkbox`).
  - PRD HTML ikut memakai `app.css` + `bridge.css`; `prdgen` divalidasi ke 30 tema.
- Grand rewrite layout CSS: token warna lama dipetakan via `theme/bridge.css`.
  App → `0.3.0`.

## [v0.4.1] — 2026-10-21
## [v0.4.0] — 2026-10-21
## [v0.3.2] — 2026-10-21
## [v0.3.1] — 2026-10-21
## [v0.3.0] — 2026-10-21
## [v0.2.0] — 2026-10-21
## [v0.1.0] — 2026-10-21
