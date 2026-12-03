# PRD Images

Diagram untuk PRD v0.1.0. Sumber vektor di `src/` (SVG, committed); PNG di
folder ini adalah hasil render dan ikut di-commit agar HTML tidak butuh tool
gambar.

## Render ulang

```sh
cd prd/v0.1.0/img
for f in src/*.svg; do rsvg-convert -z 2 "$f" -o "$(basename "$f" .svg).png"; done
```

- PNG @2x (zoom 2), diagram latar terang, total < 1,5 MB.
- Font memakai stack sistem (DejaVu/Liberation/Nimbus).
- Tidak ada URL eksternal; tidak ada JPG pada v0.1.0 (ditunda).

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

Gambar dirujuk di Lampiran I PRD (ID/EN) dengan alt text.