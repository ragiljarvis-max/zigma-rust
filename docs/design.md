# ZIGMA — Design Language

Panduan visual tunggal untuk UI SPA (`web/`). Semua warna/bentuk dari token tema
(`web/css/themes.css`); komponen **tidak** memakai warna mentah.

## 1. Prinsip
- **Jelas sebelum cantik.** Angka mudah dibandingkan; kontras terjaga di 12 tema.
- **Konsisten**: satu skala spasi, radius, elevasi, dan motion.
- **Hemat gerak**: transisi halus, mati total saat `prefers-reduced-motion`.

## 2. Token
- Warna: `--bg --surface --surface-2 --surface-3 --ink --ink-muted --ink-dim --line --line-strong --accent --accent-hover --accent-soft --on-accent --ok --warn --danger`.
- Bentuk: `--radius-xs/sm/md/lg/pill`, `--border-w`.
- Elevasi: `--shadow-sm/md/lg`.
- Spasi: `--sp-1..5` (4/8/12/16/24).
- Tipografi: `--font-body/display/mono`; angka memakai `font-variant-numeric: tabular-nums`.
- Gerak: `--dur`, `--ease`; fokus: `--ring`.

## 3. Komponen
- **Topbar**: sticky, blur, shadow muncul saat scroll (`body.scrolled`).
- **Sidebar**: collapsible, grup + nested (1 level), aktif = bar aksen + `aria-current`.
- **Kartu**: radius `--radius-md`, shadow sm; hover → shadow md.
- **Tombol**: `primary` (gradien aksen), `ghost`, `icon` (pill); pressed turun 1px; fokus ring.
- **Input/select**: fokus ring aksen; select chevron custom.
- **Tabel**: header sticky uppercase, zebra halus, hover aksen; baris `mismatch` (garis merah kiri) & `sel` (garis aksen).
- **KPI**: garis aksen kiri, angka besar tabular; hover lift.
- **Empty**: ikon + pesan, terpusat.
- **Toast**: varian `ok/warn/err` (warna + ikon), animasi masuk.
- **Modal**: backdrop blur, animasi masuk, **focus trap** + ESC, restore fokus.
- **Chart**: panel dengan border halus; switcher thumbnail; export.
- **Debug**: panel gelap terpisah (invarian tema).

## 4. Aksesibilitas
- `:focus-visible` jelas; navigasi keyboard (sidebar, tabel, modal).
- `aria-current`, `aria-expanded`, `aria-live` (toast).
- Kontras teks/latar mengikuti tema (dijaga di `prdgen` & audit manual).

## 5. Responsif
- ≤760px: sidebar 62px. ≤825px: sidebar jadi **drawer** (hamburger + overlay).
- Tabel scroll horizontal; grid KPI menyesuaikan; badge versi disembunyikan < 520px.

## 6. Versi
Tema & badge versi = sumber tunggal (`version.go`; `theme/themes.json`).
