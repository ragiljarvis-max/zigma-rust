# PRD Images — v0.4.1

Diagram untuk PRD v0.4.1. Sumber vektor di `src/` (SVG, committed); PNG di folder
ini adalah hasil render dan ikut di-commit agar HTML tidak butuh tool gambar.

## Render ulang

```sh
cd prd/v0.4.1/img
for f in src/*.svg; do rsvg-convert -z 2 "$f" -o "$(basename "$f" .svg).png"; done
# cover & theme-grid dirender 1.4x agar total tetap < 1,5 MB (gradien berat)
rsvg-convert -z 1.4 src/cover.svg -o cover.png
rsvg-convert -z 1.4 src/theme-grid.svg -o theme-grid.png
# diagram datar boleh di-quantize 256 warna
```

- Total PNG < 1,5 MB. Diagram datar boleh di-quantize; gradien (cover, theme-grid)
  tetap penuh agar tidak banding.
- Font memakai stack sistem (DejaVu/Liberation/Nimbus). Tanpa URL eksternal.
- JPG ditunda.

## Daftar

| PNG | Sumber | Dipakai di |
|---|---|---|
| `cover.png` | `src/cover.svg` | halaman 1 |
| `architecture.png` | `src/architecture.svg` | §9 |
| `data-flow.png` | `src/data-flow.svg` | §9.7 |
| `port-lifecycle.png` | `src/port-lifecycle.svg` | §6.9 |
| `erd.png` | `src/erd.svg` | §10.2 |
| `layer-stack.png` | `src/layer-stack.svg` | §13/§14 |
| `import-states.png` | `src/import-states.svg` | §6.1/§12.4 |
| `milestone.png` | `src/milestone.svg` | §18 |
| `theme-grid.png` | `src/theme-grid.svg` | §13.2 + Lampiran E |
| `archive-tree.png` | `src/archive-tree.svg` | §6.16 |
| `xlsx-anatomy.png` | `src/xlsx-anatomy.svg` | §6.7 |
| `cell-analytics.png` | `src/cell-analytics.svg` | §6.18/§6.20 |
| `workspace-layout.png` | `src/workspace-layout.svg` | §6.21/§12.12 |

Gambar dirujuk di Lampiran I PRD (ID/EN) dengan alt text.