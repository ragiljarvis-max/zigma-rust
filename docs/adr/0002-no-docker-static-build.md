# ADR 0002 — Build langsung, tanpa Docker/Podman

- Status: Accepted
- Tanggal: 2026-10-21

## Konteks
Target distribusi: Linux amd64 statis (bebas glibc, jalan di Ubuntu 20.04 / glibc 2.31) dan Windows amd64 portable. Tidak ada dependensi cgo: SQLite `modernc.org/sqlite`, `excelize`, `xlsReader` semuanya pure Go.

## Keputusan
Build langsung di host dengan `CGO_ENABLED=0`. Tidak memakai container.

## Guard wajib di build.sh
- `file` → `statically linked`
- `ldd` → `not a dynamic executable`
- `go version -m` → `CGO_ENABLED=0`
- `sha256sum` untuk artefak.

## Konsekuensi
- Reproducible tanpa image container.
- Binary tidak menyentuh glibc saat runtime.
- Docker/Podman hanya relevan nanti untuk mode server, bukan untuk build desktop.