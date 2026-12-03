# Rules — aturan main project `zigma`

Dokumen ini mengikat siapa pun (manusia maupun agent) yang mengubah repo. Melanggar aturan di sini = perubahan ditolak.

---

## 1. Sumber kebenaran

1. **Fixture emas = `excel/mutasi.xls` — TIDAK BOLEH diubah/direname/dihapus.** Isinya sama persis dengan salinan aslinya, `excel/LAPORAN STOCK 1-17 OKT (CONTOH).xls` (keduanya dipertahankan). Semua klaim angka di dokumen harus bisa dibuktikan ulang dari file itu.
2. Rumus kerja yang berlaku adalah isi sheet `PERHITUNGAN` — bukan ingatan siapa pun. Kalau ada bentrok antara dokumen dan file, **file menang**, lalu perbaiki dokumennya.
3. Setiap angka yang ditulis di dokumen wajib bisa dihitung ulang. Sertakan cara ceknya (rumus/aturan) saat angka itu penting.
4. **Nama berkas Excel bebas** — file unduhan ERP acak adalah normal. Aplikasi menemukan data lewat **struktur** (sheet `BEFORE`, atau pindai sheet untuk header 32 kolom yang cocok), **bukan** nama file/folder. Jangan pernah mem-hardcode nama berkas. Layout yang dikenal didaftarkan di registry (`v1` = 32 kolom sekarang; `v2` menyusul tanpa ubah inti); layout tak dikenal ditolak dengan diff kolom + daftar sheet. Kalau menulis dokumen, rujuk fixture dengan nama `excel/mutasi.xls`.

## 2. Dokumen

1. Dokumen utama ada di `docs/`: `pemahaman-excel.md`, `rumus.md`, `nama-project.md`, `changelog.md`, `rules.md`.
2. **Setiap perubahan perilaku/fitur wajib menyentuh `changelog.md`** (bagian `[Unreleased]`, lalu dipindah saat rilis).
3. Kalau rumus/diagram/parameter berubah → update `rumus.md` **di commit yang sama**.
4. Bahasa dokumen: **Indonesia**, istilah teknis boleh Inggris.
5. Angka desimal ditulis dengan format Indonesia (koma), mis. `4.341,08`.

## 3. Aplikasi (saat mulai dikodekan)

1. **Single binary.** `CGO_ENABLED=0`, tanpa dependensi runtime, aset di-embed (`go:embed`).
2. **Wajib build dua platform setiap build**: `linux/amd64` + `windows/amd64` (`-H=windowsgui`). Jangan build satu platform saja.
3. SQLite via `modernc.org/sqlite` (pilihan atlas-go), tanpa cgo.
4. Versi dikelola di satu file (`version.go` + `version.txt`); naik versi tiap perubahan berarti; catat di `changelog.md`.
5. Flag CLI minimal: `-port`, `-version`, `-no-window` (konsisten dengan atlas-go), plus `-import` dan `-db` untuk alur import manual.
6. **Import selalu manual.** Aplikasi tidak boleh memuat file Excel secara otomatis saat start; file dipilih pengguna lewat UI atau flag `-import`. Start hanya menyalakan server web.
7. **Format file dideteksi dari isi file (magic bytes)**, bukan dari ekstensi — file export ERP sering salah ekstensi. `.xls` (OLE2/BIFF8) dan `.xlsx` (ZIP) keduanya wajib didukung.
8. **Tanpa konstanta tempelan.** Semua angka (standar isi, alokasi baris, total baris, rata-rata) dihitung dari data/konfigurasi — lihat [rumus.md §6](rumus.md).
9. Kelompokkan per ukuran berdasarkan **nilai ukuran**, bukan posisi baris (jangan meniru range hardcoded Excel).
10. Terima kenyataan bahwa file ERP bisa kotor:
   - buang baris `Total`/kosong,
   - deteksi baris yang identitas saldonya tidak cocok → tampilkan peringatan, jangan diam,
   - kolom yang selalu 0 tetap dibaca (bisa terisi di file lain).
11. Kalau ada bentrok antara dokumen dan file Excel, **file menang** lalu dokumennya diperbaiki di commit yang sama (mis. tanda `Bpr` — lihat [pemahaman-excel.md §6.1](pemahaman-excel.md)).
12. **Target output = sheet `AFTER`.** Import `BEFORE` harus menghasilkan `AFTER` identik (150 baris × 10 kolom + blok 8 KPI 153–160), dibandingkan nilai-per-nilai. Sheet `PERHITUNGAN` hanya **penjelasan** pemetaan + asal rumus (blok rata-rata 161–168), bukan target uji.
13. **Cell adalah dimensi kelas satu.** `Nama Cell` (kolom `C` `BEFORE`) harus bisa difilter (multi-select), dikelompokkan (group-by), dan digrafikkan. Cell baru/tak dikenal diterima + ditandai, bukan ditolak.
14. **Seleksi cell ≠ filter tampilan.** Seleksi cell bersifat persisten dan menentukan apa yang **dihitung + diexport** (default kosong = semua cell). Filter tampilan hanya sementara.
15. **Grafik memakai uPlot** (vendored, offline); user memilih jenis; grafik ikut filter + seleksi; wajib punya tabel data fallback + `aria-label`. `destroy()` saat HTMX swap.
16. **Workspace multi-view** `BEFORE` + `AFTER` (panel `PERHITUNGAN` opsional, default tersembunyi). Panel bisa **diringankan** (unmount DOM) secara **manual** — **tanpa auto-unmount** — dengan indikator DOM. Unrender tidak menghapus data; export tetap jalan.

## 4. UX

1. Tabel utama harus bisa: **filter per kolom, sort semua kolom, pencarian omni wildcard `*`** (mis. `*GREY*40.00X40*`), dengan hasil hitung jumlah baris & agregat yang mengikuti filter.
2. Export **XLSX berformat** (mirip `AFTER`: 4 sheet, formula hidup, coloring, interaktif) plus CSV; backup/restore data memakai `.zgb` (zip).
3. Tampilan mengikuti bahasa Indonesia, angka diformat dengan pemisah ribuan Indonesia.
4. **Hasil ekspor harus berupa formula, bukan angka ketikan.** Meniru sheet `PERHITUNGAN`: kolom `Total P` = `ROUNDUP(SaldoAkhir/standar isi,0)`, rekap per ukuran = `SUMIF`/`AVERAGEIF` terhadap kolom ukuran, indikator = `SUM`/`VLOOKUP` yang menunjuk blok parameter. Angka tempelan hanya boleh untuk nilai input dari `BEFORE`.
5. **Gaya UI memakai SPA plain HTML/CSS/JS (gaya atlas-go)**: `web/index.html` + `web/css/*` + `web/js/*`, sidebar collapsible, 12 tema (`web/css/themes.css`), persistensi IndexedDB KV (`web/js/kv.js`). Ikon Tabler (inline SVG). Binary tanpa node runtime, aset di-embed `go:embed`. Tanpa templ/HTMX/daisyUI.
6. Animasi hanya transisi halus (hover, masuknya baris, lift kartu) dan wajib menghormati `prefers-reduced-motion`.
7. **Preview boleh memakai library CDN** (GSAP/animasi, count-up angka, dsb.) untuk logika/UI/animasi — asalkan progresif: aplikasi tetap berfungsi penuh kalau CDN gagal dimuat (fallback vanilla JS).
   Saat komponen masuk ke `zigma-go`, library **di-vendor lokal** (file sendiri dalam folder preview/binary) — binary wajib tetap jalan tanpa internet. Tanpa proses build (npm/webpack); cukup file statis.

## 5. Verifikasi

1. Sebelum menyatakan selesai: jalankan build + test terhadap fixture `PKF-FG21` dan cocokkan dengan angka di [pemahaman-excel.md §7](pemahaman-excel.md).
2. Angka wajib cocok **persis** untuk: jumlah baris 150, Σ Saldo Akhir 269.453, Σ Total P 2.279, kapasitas 4.341,08 pallet, estimasi penuh 38,004458… hari (hitung penuh; konstanta sheet 38,186666).
3. Satu-satunya pengecualian yang diketahui: baris 71 (`K OAKWOOD CREAM 40.00X40.00 (A)` lot `42K`) — `BEFORE` menulis `Saldo Akhir = 86` padahal hitungan benar `0`. Aplikasi memakai hasil hitungan (0).
4. Import wajib diuji untuk **kedua format**: `excel/mutasi.xls` (OLE2/BIFF8) dan `excel/mutasi.xlsx` (ZIP) — hasilnya harus identik (1.643 baris data, Σ Saldo Akhir 2.159.154 dus, 1 baris `Total` dibuang, 1 baris tidak cocok = baris 71).
5. Perintah cek cepat:

   ```bash
   go build -o /tmp/zigma . && /tmp/zigma -import excel/mutasi.xls -no-window -db /tmp/zigma.db
   curl -s "http://localhost:40111/api/v1/archives/<id>/rows?cell=PKF-FG21"   # lihat golden test
   ```

## 5b. Versi & badge

1. **Satu sumber versi**: `version.go` (`AppVersion`, `BuildStamp`). Jangan hardcode versi di tempat lain.
2. **Badge UI** (topbar/sidebar) diisi server (`/api/v1/state`) — selalu mengikuti binary yang berjalan.
3. **Badge `README.md`** wajib disamakan dengan `AppVersion` tiap rilis; CI memeriksa (gagal bila beda).
4. Aset disajikan dengan `?v=<versi>` (cache-bust) via `serveIndex`; jangan mengandalkan cache lama.
5. Jalankan artefak dari `bin/V<versi>/`; jangan mencampur binary lama.

## 6. Git

1. Commit message jelas dan berbahasa Indonesia atau Inggris konsisten.
2. Jangan commit binary hasil build kecuali memang diminta (folder `bin/` mengikuti kebijakan atlas-go).
3. Jangan menyentuh file di luar folder project ini.
