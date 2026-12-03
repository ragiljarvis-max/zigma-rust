# Pemahaman Excel — `excel/mutasi.xls`

> File: `excel/mutasi.xls` — salinan identik dari `excel/LAPORAN STOCK 1-17 OKT (CONTOH).xls`.
> **Nama berkas bebas** (file unduhan ERP acak pun normal): aplikasi mencari data lewat **struktur** —
> sheet `BEFORE`, atau pindai semua sheet untuk baris header 32 kolom yang cocok (lihat PRD v0.3.0 §6.1).
> Format: Composite Document File (BIFF8 / `.xls` lama), code page 1252, terakhir disimpan 20 Okt 2026 01:52 oleh *aftholul bikar*.
> Periode data: **1 Oktober – 17 Oktober** (`Saldo Awal` = stok per 1 Okt, `Saldo Akhir` = stok per 17 Okt).
> Semua angka di dokumen ini **dihitung ulang dari isi file**, bukan sekadar dibaca dari tampilan.

---

## 1. Ringkasan cepat

Workbook ini adalah **mentahan export ERP (sheet `BEFORE`) + kerja manual operator (sheet `PERHITUNGAN`) + hasil akhir siap kirim (sheet `AFTER`)**.

| Sheet | Dimensi | Peran |
|---|---|---|
| `BEFORE` | A1:AF1645 — 32 kolom, 1643 baris data + 1 baris **Total** | Export mentahan stok/mutasi seluruh **cell** gudang |
| `PERHITUNGAN` | A1:N1644 (data nyata sampai baris 176) | Satu cell difilter → kolom dipetakan → `Total P` dihitung → blok ringkasan kapasitas & rata-rata |
| `AFTER` | A1:J160 | Salinan `PERHITUNGAN` tanpa `Nama Cell`, kolom dirapikan, nilai saja (formula hanya kolom `Total P`) |

Alur: **`BEFORE` → filter 1 cell → petakan kolom → hitung `Total P` → ringkasan → `AFTER`**.

Aplikasi yang direncanakan meniru alur ini: user **hanya import `BEFORE`**, aplikasi yang menghasilkan `AFTER` (lihat [README](../README.md)).

---

## 2. Sheet `BEFORE` — export mentahan

### 2.1 Identitas file export

| Kolom | Nilai (semua baris data) |
|---|---|
| `Io Id` | `211` |
| `Nama Unit` | `PKF` (pabrik) |
| `Io Value` | `CELL ACTIVE` |
| `Tag No` | kosong (100%) |

### 2.2 Kolom (32) dan maknanya

**Dimensi / master**

| # | Kolom | Isi |
|---|---|---|
| 1 | `Io Id` | `211` |
| 2 | `Nama Unit` | `PKF` |
| 3 | `Nama Cell` | gudang/cell, **13 nilai**: FG21, FG22, FG23, FG24, FG26, FG27, FG28, FG29, FG31, FG32, FG35, FG36, FG37 |
| 4 | `Io Value` | `CELL ACTIVE` |
| 5 | `Sub Io Id` | id cell (205 = FG21, 206 = FG22, 207 = FG23, dst.) |
| 6 | `At Id` | id item master — **678 nilai unik** (1 per `Item Name`) |
| 7 | `Item Code` | kode item ERP, pola `F2B.02500400.K*CR_EDEN_A` (huruf awal kode = merek) |
| 8 | `Item Name` | nama item lengkap, pola `K <MOTIF> <UKURAN> (<SERI>)`, mis. `K EDEN CREAM 25.00X40.00 (A)` |
| 9 | `M` | merek/line: `ASIA TILE NON ECO` (749), `PLATINUM NON WB` (496), `ASIA TILE ECO` (309), `PLATINUM WB` (89) |
| 10 | `T` | jenis tile: `WALL TILE` (832) / `FLOOR TILE` (811) |
| 11 | `Ukuran` | ukuran mm, **9 nilai**: 25x40 (427), 40x40 (347), 30x30 (298), 30x60 (279), 25x25 (157), 25x50 (54), 20x40 (39), 40x80 (33), 60x60 (9) |
| 12 | `Lot Number` | lot/kode baris rak (mis. `51L`, `54M`, `42K`); kadang angka (mis. `27`), kadang kode ukuran (`B`, `C`) |

**Angka (dus)**

| # | Kolom | Tanda | Baris terisi | Σ (baris data) |
|---|---|---|---|---|
| 13 | `Saldo Awal` | + | 1219 | **1.940.311** |
| 14 | `Receipt Hasil Produksi` | + | 583 | **1.293.923** |
| 15 | `Inter Org In` | + | 0 | 0 |
| 16 | `Inter Org Out` | − | 0 | 0 |
| 17 | `Issuing` | − | 0 | 0 |
| 18 | `Hasil Produksi` | + | 0 | 0 |
| 19 | `Koreksi Hasil Produksi` | +/− | 0 | 0 |
| 20 | `Pemakaian Produksi` | − | 0 | 0 |
| 21 | `Koreksi Pemakaian Produksi` | +/− | 0 | 0 |
| 22 | `Transfer Hasil Produksi` | +/− | 0 | 0 |
| 23 | `Bpb` | + | 0 | 0 |
| 24 | `Bpr` | + | 1 | **96** |
| 25 | `Adjustment` | +/− | 510 | **−1.247** |
| 26 | `Spb` | − (sudah negatif di data) | 1027 | **−1.051.567** |
| 27 | `Tac In` | + | 70 | **116.952** |
| 28 | `Tac Out` | − (sudah negatif) | 70 | **−139.314** |
| 29 | `Ship Confirm` | +/− | 0 | 0 |
| 30 | `Other` | +/− | 0 | 0 |
| 31 | `Saldo Akhir` | = | 1148 | **2.159.240** (baris Total menulis 2.159.154) |

**11 kolom yang selalu 0** di file ini (tetap harus dibaca, karena bisa terisi di file lain):
`Inter Org In`, `Inter Org Out`, `Issuing`, `Hasil Produksi`, `Koreksi Hasil Produksi`, `Pemakaian Produksi`, `Koreksi Pemakaian Produksi`, `Transfer Hasil Produksi`, `Bpb`, `Ship Confirm`, `Other`.

> **Nama kolom `Hasil Produksi` (kolom 18) selalu 0.** Angka produksi yang dipakai di `PERHITUNGAN`/`AFTER` justru datang dari kolom **`Receipt Hasil Produksi` (kolom 14).**

### 2.3 Identitas saldo (sudah diverifikasi)

```
Saldo Akhir = Saldo Awal + Σ semua kolom gerakan (kolom 14..30)
```

Berlaku untuk **1642 dari 1643 baris data**. Pengecualian hanya satu, lihat §6.1.
Tanda per kolom: `Inter Org Out`, `Issuing`, `Pemakaian Produksi` dikurangkan, sisanya dijumlahkan —
termasuk `Bpr` (lihat catatan di §6.1).

### 2.4 Baris 1645 = baris **Total** (bukan data)

Berisi `Total` di kolom `Lot Number` lalu grand total: `Saldo Awal 1.940.311`, `Receipt 1.293.923`, `Bpr 96`, `Adjustment −1.247`, `Spb −1.051.567`, `Tac In 116.952`, `Tac Out −139.314`, `Saldo Akhir 2.159.154`.

Importer aplikasi **wajib membuang baris ini** (dan baris kosong lain).

### 2.5 Persebaran per cell

| Cell | Baris | | Cell | Baris |
|---|---|---|---|---|
| PKF-FG21 | **150** | | PKF-FG29 | 5 |
| PKF-FG22 | 188 | | PKF-FG31 | 104 |
| PKF-FG23 | 223 | | PKF-FG32 | 166 |
| PKF-FG24 | 27 | | PKF-FG35 | 164 |
| PKF-FG26 | 26 | | PKF-FG36 | 167 |
| PKF-FG27 | 97 | | PKF-FG37 | 97 |
| PKF-FG28 | 229 | | | |

Total 1643 baris data. **Urutan `BEFORE` sudah terurut `Item Name` (A→Z)**, dan tiap cell memblok berurutan — untuk file contoh ini cell `PKF-FG21` menempati **baris Excel 2–151 (150 baris, berurutan)**.

---

## 3. Sheet `PERHITUNGAN` — kerja manual operator

### 3.1 Data (baris 2–151, 150 baris)

Header: `Nama Cell | Item Name | M | Lot | Saldo Awal | Hasil Produksi | Spb | Saldo Akhir | Total P | Tac In | Tac Out`
(Kolom L, M, N di blok ini kosong.)

Semua baris bertipe cell yang sama: **`PKF-FG21`** (= 150 baris `BEFORE` untuk cell itu, urutan identik, 100% match Item+Lot+Saldo Awal).

**Pemetaan kolom `BEFORE` → `PERHITUNGAN` (diverifikasi 150/150 baris):**

| `PERHITUNGAN` | Sumber `BEFORE` | Catatan |
|---|---|---|
| `Nama Cell` | `Nama Cell` | difilter ke satu cell |
| `Item Name` | `Item Name` | |
| `M` | `M` | diringkas: `ASIA *` → **`A`**, `PLATINUM *` → **`P`** (verified: NON ECO/ECO → A; NON WB/WB → P) |
| `Lot` | `Lot Number` | |
| `Saldo Awal` | `Saldo Awal` | |
| `Hasil Produksi` | **`Receipt Hasil Produksi`** | bukan kolom `Hasil Produksi` |
| `Spb` | `Spb` | |
| `Saldo Akhir` | `Saldo Akhir` | **1 baris berbeda**, lihat §6.1 |
| `Total P` | — | hasil rumus, lihat [rumus.md](rumus.md) |
| `Tac In` / `Tac Out` | `Tac In` / `Tac Out` | |

**Kolom yang dibuang:** `Io Id`, `Nama Unit`, `Io Value`, `Sub Io Id`, `At Id`, `Item Code`, `Tag No`, `T`, `Ukuran`, serta 11 kolom gerakan yang selalu 0 dan `Bpr` + `Adjustment`.

Konsekuensi penting: **`Adjustment`, `Bpr`, `Tac In`, `Tac Out` tidak tampil sebagai kolom, tapi tetap ikut di dalam `Saldo Akhir`.** Akibatnya pada **87 dari 150 baris**: `Saldo Awal + Hasil Produksi + Spb ≠ Saldo Akhir` (selisihnya persis jumlah Adjustment/Bpr/Tac itu).

### 3.2 Blok ringkasan (baris 152–160)

Label di kolom B, angka di kolom C; tabel per ukuran di kolom E–N. Rumus persis ada di [rumus.md](rumus.md). Hasil untuk cell FG21:

| Label | Nilai | Arti |
|---|---|---|
| Total Kapasitas (Pallet) | **4.341,08** | kapasitas gudang hasil alokasi baris × pallet/baris |
| Terisi (Pallet) | **2.279** | `SUM(Total P)` semua 150 baris |
| Rata - Rata HP (Pallet) | **54** | rata-rata produksi (pallet) — **angka statis** |
| Rata - Rata Pengambilan (P) | **41** | rata-rata pengambilan (pallet) — **angka statis** |
| Kapasitas Tersedia (P) | **2.062,08** | 4341,08 − 2279 |
| Estimasi Penuh (Hari) | **38,19** | 2062,08 / 54 |
| Pemasukan Bersih (P) | **13** | 54 − 41 (pallet/hari masuk) |
| Total Baris | **164** | kapasitas baris gudang — **angka statis** |

Tabel per ukuran (E152:N158), 5 ukuran:

| Ukuran | Pallet terisi | Share | Baris terpakai | Terisi dus | Share dus | Alokasi baris | Kapasitas pallet | Kapasitas dus |
|---|---|---|---|---|---|---|---|---|
| 30X30 | 122 | 5,35% | 3,486 | 12.785 | 4,74% | 8,2 | 287,00 | 30.996 |
| 25X40 | 1.058 | 46,42% | 37,786 | 138.290 | 51,32% | 83,64 | 2.341,92 | 309.133 |
| 40X40 | 426 | 18,69% | 12,171 | 39.453 | 14,64% | 24,6 | 369,00 | 35.424 |
| 20X40 | 642 | 28,17% | 22,929 | 75.980 | 28,20% | 45,92 | 1.285,76 | 154.291 |
| 30X60 | 31 | 1,36% | 0,886 | 2.945 | 1,09% | 1,64 | 57,40 | 5.510 |
| **TOTAL** | **2.279** | 100% | **77,26** | **269.453** | 100% | 164 | **4.341,08** | **535.355** |

Okupansi dus: `269.453 / 535.355` = **50,33%**. Baris terpakai 77,26 dari 164 (**47%**).

### 3.3 Blok rata-rata (baris 161–168)

Dua tabel per ukuran:

- **Rata-rata HP**: `AVERAGE` kolom `Hasil Produksi` per ukuran → dibagi standar isi → pallet/hari. Total **54,26 pallet** (30X30 6,68; 25X40 23,44; 40X40 3,51; 20X40 20,64; 30X60 0).
- **Rata-rata pengambilan**: `AVERAGE` kolom `Spb` per ukuran (negatif) → `ABS` → dibagi standar isi → pallet/hari. Total **41 pallet** (7, 15, 7, 12, 0).

### 3.4 Blok standar isi (baris 170–176)

| Ukuran | Dus per pallet |
|---|---|
| 30X30 | 108 |
| 25X40 | 132 |
| 40X40 | 96 |
| 20X40 | 120 |
| 30X60 | 96 |

Inilah **satu-satunya sumber parameter** yang dipakai kolom `Total P` maupun tabel kapasitas.

---

## 4. Sheet `AFTER` — hasil akhir

Kolom: `Item Name | M | Lot | Saldo Awal | Hasil Produksi | Spb | Tac In | Tac Out | Saldo Akhir | Total P`.

**Diff terhadap `PERHITUNGAN`:**

| Aspek | `PERHITUNGAN` | `AFTER` |
|---|---|---|
| Kolom `Nama Cell` | ada | **dibuang** |
| Posisi `Tac In`/`Tac Out` | setelah `Total P` | **dipindah sebelum `Saldo Akhir`** |
| Blok data 150 baris | — | **nilai identik 150/150 baris** |
| Formula tersisa | kolom `Total P` + blok ringkasan | **hanya kolom `Total P`** (`J`), sisanya value |
| Blok ringkasan 153–160 | ada | **nilai identik**, label di kolom A/B |

Jadi `AFTER` = `PERHITUNGAN` yang dirapikan + di-flatten. Inilah **format target output aplikasi**.

---

## 5. Diff ringkas antar sheet

| | `BEFORE` | `PERHITUNGAN` | `AFTER` |
|---|---|---|---|
| Baris data | 1643 + 1 total | 150 (1 cell) | 150 (1 cell) |
| Kolom | 32 | 11 | 10 |
| Cell | 13 | 1 (`PKF-FG21`) | 1 (`PKF-FG21`) |
| Sumber angka | export ERP | salinan + 1 koreksi manual | salinan `PERHITUNGAN` |
| `Total P` | tidak ada | formula | formula |
| Ringkasan kapasitas | tidak ada | ada (152–160) + rata-rata (161–168) | ada (153–160) |

---

## 6. Kualitas data & jebakan

### 6.1 Satu baris tidak konsisten (bug ERP)

`BEFORE` baris **71** — `K OAKWOOD CREAM 40.00X40.00 (A)`, lot `42K`, cell FG21:

```
Saldo Awal 3360 + Adjustment 3 + Spb −1152 + Tac Out −2211 = 0
tapi kolom Saldo Akhir = 86   ← salah
```

- `PERHITUNGAN`/`AFTER` baris 71 memakai **0** (yang benar secara aritmetika) — jadi file ini sudah dikoreksi manual di sheet turunannya.
- Dampak ke total: jumlah `Saldo Akhir` data = **2.159.240**, baris Total menulis **2.159.154** (beda tepat 86).
- Pasangan transfernya ada di `BEFORE` baris 471 (cell FG23, `Tac In +2211`, saldo 5091 ✓).

> **Tanda `Bpr` di identitas saldo adalah `+`, bukan `−`** (koreksi v0.4.0). Bukti: `BEFORE` baris **557** (`PKF-FG23`, `K ZIGMA GREY 40.00X40.00 (A)`, lot `412M`) — satu-satunya baris data yang punya `Bpr`:
>
> ```
> Saldo Awal 422 + Adjustment −93 + Spb −96 + Bpr 96 = 329
> ```
>
> sama dengan kolom `Saldo Akhir` di file. Dengan `Bpr` dikurangkan, rumus meleset 192 dus dan Σ Saldo Akhir jadi 2.158.962 dus; yang benar **2.159.154 dus** (identik dengan baris `Total` di file).

### 6.2 87 dari 150 baris "tidak nyambung" secara tampak

`Saldo Awal + Hasil Produksi + Spb ≠ Saldo Akhir` karena `Adjustment`, `Bpr`, `Tac In`, `Tac Out` tidak ditampilkan. Aplikasi **jangan memakai rumus itu untuk cek saldo** — pakai identitas penuh (§2.3).

### 6.3 Duplikat `Item Name + Lot`

Di seluruh `BEFORE`: 1560 kombinasi unik dari 1643 baris → **82 kombinasi dobel** (item+lot sama di cell berbeda, wajar). Di cell FG21: **tidak ada duplikat** (150 baris, 70 item, 84 lot).

### 6.4 Konstanta manual di `PERHITUNGAN`

`C155 = 54`, `C156 = 41`, `C160 = 164`, `F157 = 31` **bukan formula** — diketik manual. Saat data berubah, angka-angka ini **tidak ikut berubah**, padahal `G168 = 54,26` dan `L168 = 41` (yang formula) menyusul. Di aplikasi semua harus dihitung, tidak boleh ada konstanta tempelan.

### 6.5 Range baris hardcoded

`SUM`/`AVERAGE` per ukuran menunjuk range baris spesifik (`I2:I5`, `I57:I61`, `I99`, …) karena data diurutkan berdasarkan `Item Name`, bukan ukuran. Untuk file contoh ini sudah diverifikasi: **150 baris tertutup persis sekali, 0 mismatch ukuran**. Tapi begitu cell/filter berganti, semua range basi. Aplikasi harus mengelompokkan berdasarkan **kolom `Ukuran`**, bukan posisi baris.

Detail bug rumus ada di [rumus.md](rumus.md) §6.

---

## 7. Angka kunci cell `PKF-FG21` (fixture verifikasi)

| Metrik | Nilai |
|---|---|
| Baris / item unik / lot unik | 150 / 70 / 84 |
| Sebaran ukuran (baris) | 40x40: 87, 25x40: 28, 20x40: 21, 30x30: 13, 30x60: 1 |
| Σ `Saldo Awal` | 226.916 |
| Σ `Receipt Hasil Produksi` | 177.280 |
| Σ `Adjustment` | −1.312 |
| Σ `Spb` | −143.247 |
| Σ `Tac In` / `Tac Out` | +30.478 / −20.662 |
| Σ `Saldo Akhir` (dus) | **269.453** |
| Σ `Total P` (pallet) | **2.279** |
| Kapasitas / tersedia | 4.341,08 / 2.062,08 pallet |
| Estimasi penuh | 38,19 hari |

Cek cepat: `226.916 + 177.280 − 1.312 − 143.247 + 30.478 − 20.662 = 269.453` ✓

---

## 8. Motif keramik

`Item Name` memuat motif sebagai kata pertama setelah `K`, pola:

```
K <MOTIF> [suffix...] <UKURAN>.<UKURAN> (<SERI>)
K EDEN CREAM DECOR EMBOSSED 25.00X40.00 (A)
K TURIN GREY REC 30.00X60.00 (A)
```

- **678 item unik**, **317 varian motif** (motif + warna + suffix `EMBOSSED`/`DECOR`/`REC`).
- Token motif paling sering: KENNEDY (6), ELISE (5), ROCHESTER (5), ALPHA, ALICE, EDEN, EMERALD, ENZO, ETON, EVA, EVEREST, REMUS (masing-masing 4).
- Suffix `REC` muncul untuk item line rec (mis. `TOBIAS CREAM EMBOSSED REC`).
- Daftar motif ini dipakai sebagai **kandidat nama project** — lihat [nama-project.md](nama-project.md).
