# UPSTREAM — pelacakan sumber zigma-go

Repo ini adalah **port Rust** dari ZIGMA-go. Backend Go upstream sudah sepenuhnya
digantikan backend Rust (`src/*.rs`); UI web (`web/`) dipertahankan dari upstream.

| Field | Nilai |
| --- | --- |
| Upstream URL | https://github.com/ragiljarvis-max/zigma-go |
| Branch upstream | `main` |
| Pinned commit | `a520bb2b8ed3adcdcbe0df48f9a2768d288d5ae8` |
| Tanggal commit upstream | 2026-11-30 03:00:10 +0000 |
| Tanggal capture (port ini) | 2026-12-03 |
| Remote lokal (read-only) | `~/projects/zigma` (`origin` = URL di atas) |

## Basis port

Commit upstream di atas adalah snapshot terakhir yang dibaca saat memulai port
Rust. Seluruh perilaku backend (store SQLite, importer Excel, kalkulasi + 8 KPI,
handler HTTP, laporan mutasi dot-matrix, export XLSX/PDF, cetak printer native,
port lifecycle, idle auto-stop, CLI import) diport 1:1 ke `src/*.rs` dari commit
itu. Angka emas di `testdata/golden.json` dipakai sebagai kontrak hasil.

## Cek update upstream

Jalankan dari repo ini (lokal upstream clone ada di `~/projects/zigma`):

```sh
# commit terbaru di remote (tanpa fetch penuh)
git ls-remote https://github.com/ragiljarvis-max/zigma-go.git refs/heads/main

# perbandingan terhadap commit yang di-pin
git -C ~/projects/zigma fetch origin main
git -C ~/projects/zigma log --oneline a520bb2b8ed3adcdcbe0df48f9a2768d288d5ae8..origin/main
```

Bila `ls-remote` menunjukkan SHA `main` ≠ SHA di tabel, upstream bergerak:
bandingkan diff `git -C ~/projects/zigma diff a520bb2..origin/main -- '*.go' web/`,
lalu port perubahan backend ke `src/*.rs` dan catat di `CHANGELOG.md`.
`web/` di repo ini sengaja tidak diubah; bila upstream mengubah `web/`,
tarik perubahannya secara eksplisit (bukan lewat port otomatis).

## Catatan

- Ini **bukan fork Go** — tidak ada build Go di repo ini. Binary dirilis dari
  `src/*.rs` via `build.sh` (Linux glibc ≤ 2.31 + Windows portable GUI).
- Upstream dipakai read-only sebagai referensi perilaku; tidak pernah di-push.
