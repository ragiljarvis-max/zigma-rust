# PRD — ZIGMA

Dokumen Product Requirements ZIGMA, dua bahasa (Indonesia/English), versi MD sumber
dan HTML siap baca. Versi PRD berdiri sendiri dari versi aplikasi.

## Aturan versioning

- Tiap revisi = folder baru `prd/vX.Y.Z/`. Versi lama **tidak dihapus**.
- `v0.1.0` draft → `v0.3.0` multi-cell/grafik/workspace → `v0.3.1` koreksi angka → `v0.3.2` status → `v0.4.0` export per-cell/folder + tren + heatmap + what-if + templ shell → `v0.4.1` partial templ+HTMX → `v0.5.0` Tailwind+daisyUI 30 → `v0.6.0` SPA plain HTML/CSS/JS + 12 tema → `v0.6.1` penyempurnaan menyeluruh (ECharts, sidebar nested, debug) → `v0.10.0` status v0.10 → **`v0.11.0` multi-arsip aktif + inspect file + jendela native Windows** → **`v0.12.0` fitur rumus dihapus, parameter arsip tanpa hardcode, port 40111 + dialog persetujuan, scroll workspace**.
- Naik versi setiap kali PRD diubah; catat di `prd/vX.Y.Z/CHANGELOG.md` dan
  `CHANGELOG.md` root.
- Promosi ke `v1.0.0` hanya setelah scope v1 dikunci.

## Struktur versi

```
prd/v<versi>/
  PRD-v<versi>.id.md      PRD-v<versi>.en.md      # sumber
  PRD-v<versi>.id.html    PRD-v<versi>.en.html    # hasil generate
  CHANGELOG.md
  assets/
    tokens.css  themes.css  print.css  motion.css  # salinan dari theme/
    base.css  prd.js  prd-data.js                  # tata letak + picker + data tema
  img/                                            # diagram (PNG) + src SVG
```

Sumber kebenaran tema ada di `theme/` (dipakai PRD **dan** aplikasi).
`prd/build.sh` menyalinnya ke `assets/`.

## Build

```sh
./prd/build.sh v0.6.1        # salin aset + generate HTML + validasi
./prd/build.sh v0.6.1 check  # validasi saja
```

`prdgen` (Go + goldmark) melakukan:

- MD → HTML, TOC 3 level, sidebar, theme picker.
- Cek heading depth ≤ 4, anchor ID = EN, TOC tidak kosong.
- Cek token tema lengkap, kontras (ink/bg ≥ 4.5, on-accent/accent ≥ 3),
  dan aturan **6 sumbu** (tiap tema beda ≥ 4 dari acuan `cream`).
- Tolak URL eksternal pada HTML jadi.

Build gagal (`exit 1`) bila salah satu cek tidak lolos.

## Diagram

`img/src/*.svg` adalah sumber; PNG dihasilkan dari SVG. PNG di-commit agar
build HTML tidak bergantung tool gambar. Lihat `img/README.md`.

## Konvensi penulisan

- Bahasa dokumen: Indonesia (istilah teknis boleh Inggris) + terjemahan English.
- Angka desimal format Indonesia (koma).
- Anchor heading ditulis eksplisit: `### 6.1 Import {#s6-1-import}`; ID sama di
  kedua bahasa agar paritas terjaga.
- Lampiran F (ERP Vue) ditandai **INFORMATIONAL — NOT IN SCOPE**.
- Angka emas selalu merujuk `testdata/golden.json`.

## Aturan perubahan

Setiap perubahan wajib: perbarui PRD (naik versi), perbarui `README` bila
menyentuh fitur/struktur/badge, dan tambah entri `CHANGELOG.md`. Lihat
`README.md` root bagian *Aturan dokumentasi*.