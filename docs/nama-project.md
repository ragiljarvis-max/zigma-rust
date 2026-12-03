# Nama Project: **ZIGMA**

> **ZIGMA** — **Z**ona **I**nventori **G**udang: **M**utasi & **A**nalitik

Nama diambil dari **motif keramik yang ada di dalam Excel** (`K ZIGMA CREAM`, `K ZIGMA GREY`), mengikuti pola penamaan atlas-go.

| | |
|---|---|
| Nama project | `zigma` |
| Nama binary | `zigma-go` |
| Modul Go (usulan) | `github.com/ragiljarvis-max/zigma-go` |
| Flag CLI | `-port`, `-version`, `-no-window` (konsisten atlas-go) |
| Tagline | Aplikasi laporan stok & mutasi gudang keramik — import `BEFORE`, jadi `AFTER` |

---

## Akronim

```
Z  Zona
I  Inventori
G  Gudang
M  Mutasi
A  Analitik
```

"Zona Inventori Gudang" = cell/gudang (FG21…FG37) yang menjadi unit kerja terkecil di laporan ini.
"Mutasi & Analitik" = dua hal yang dilakukan aplikasi: menghitung pergerakan stok (Saldo Awal → Saldo Akhir) dan menganalisisnya (kapasitas pallet, estimasi penuh, rata-rata produksi/pengambilan).

---

## Kenapa ZIGMA

1. **Ada di data.** `ZIGMA CREAM` (5 item) dan `ZIGMA GREY` (4 item) muncul di laporan stok contoh — nama project langsung nyambung ke domainnya.
2. **5 huruf, semua kapital berdiri sendiri** → akronim bersih tanpa huruf yang dipaksakan.
3. **Unik & pendek** — enak dipakai sebagai nama binary, CLI, dan label di UI (`ZIGMA v0.1.0`).
4. **Tidak bentrok** dengan merek besar (hindari TESLA, GALAXY, KENNEDY yang ramai dipakai).
5. **Format konsisten dengan atlas-go**: `<nama>-go` → `atlas-go`, `zigma-go`.

---

## Motif sumber

Dari `Item Name` di Excel:

```
K ZIGMA CREAM 25.00X40.00 (A)   ← 5 varian (beberapa lot)
K ZIGMA GREY  25.00X40.00 (A)   ← 4 varian
```

Pola penamaan `Item Name`: `K <MOTIF> [warna] [EMBOSSED|DECOR|REC] <UKURAN> (<SERI>)` — motif = kata pertama setelah `K`. Total di file contoh: **678 item**, **317 varian motif**.

---

## Kandidat lain (alternatif kalau berubah pikiran)

| Motif | Akronim | Catatan |
|---|---|---|
| OMEGA | Optimasi Mutasi, Evaluasi Gudang & Analitik | nuansa "lengkap/final" |
| TITAN | Turunan Import, Transfer & Analitik Neraca | kuat, cocok untuk CLI |
| NOVA | Neraca Operasional Volume & Analitik | paling pendek (4 huruf) |
| MILANO | Mutasi Inventori Laporan & Analitik Operasional | paling literal ke pekerjaan |
| ETERNA | Evaluasi Turunan Excel Rekap Neraca Analitik | deskriptif soal alur Excel |
| ORION | Operasional Rekonsiliasi Inventori & Optimasi Nilai | netral & profesional |

---

## Konvensi penulisan

- Nama di kode/UI: **`ZIGMA`** (kapital semua, untuk brand) atau `Zigma` (prosa).
- Nama binary/repo: **`zigma-go`** (huruf kecil, ada hub).
- Versi: `v0.x.y` di `version.go`, dicetak `./zigma-go -version`.
- Jangan pakai "Zigma" untuk hal lain (mis. nama tabel) tanpa alasan — konsistensi menghemat waktu.
