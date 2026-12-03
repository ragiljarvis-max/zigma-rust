# ADR 0003 — Tidak memakai Mojo

- Status: Accepted
- Tanggal: 2026-10-21

## Konteks
Mojo dipertimbangkan untuk "komputasi powerful".

## Keputusan
Tidak dipakai.

## Alasan
- Tidak ada jalur mapan ke binary statis glibc-free Linux + portable Windows.
- Ekosistem: tidak ada padanan `modernc/sqlite`, `excelize`, `xlsReader`, `templ`.
- Fokus Mojo numerik/GPU; beban ZIGMA adalah baca Excel, SQL, render HTML.
- Toolchain/runtime tambahan bertentangan dengan "satu binary offline".

## Konsekuensi
Stack tetap Go. Relevan dipertimbangkan hanya jika muncul kebutuhan ML/GPU nyata, dan itu pun di luar roadmap v1.