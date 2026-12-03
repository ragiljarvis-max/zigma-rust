# ADR 0004 — Menghentikan pendekatan shadcn

- Status: Accepted
- Tanggal: 2026-10-21

## Konteks
v0.5.0 memakai tampilan meniru shadcn (zinc OKLCH). Ada kebutuhan rebuild dengan desain baru dan sistem tema yang bisa dipakai bersama PRD dan aplikasi.

## Keputusan
- Hapus referensi shadcn dari dokumen dan kode.
- Ganti dengan sistem token sendiri (`theme/tokens.css`, `theme/themes.css`) di atas Pico CSS.
- 14 preset tema penuh (8 light, 6 dark, nama English). Setiap tema berbeda minimal 4 dari 6 sumbu: palette, gradient, texture, typography, shape, motion.

## Konsekuensi
- Satu sumber tema untuk PRD HTML dan aplikasi.
- Validator menolak tema yang hanya mengganti aksen.
- v0.5.0 diarsipkan sebagai referensi, bukan dasar.