# Rumus — `excel/mutasi.xls`

Dokumen ini melengkapi [pemahaman-excel.md](pemahaman-excel.md). Semua formula di bawah **diekstrak apa adanya dari file**, bukan hasil tebakan.

Total formula di workbook: **377 sel** (`PERHITUNGAN` 227, `AFTER` 150, `BEFORE` 0 — sheet mentahan murni value).

---

## 1. Notasi kolom `PERHITUNGAN`

| Huruf | Isi |
|---|---|
| A | `Nama Cell` |
| B | `Item Name` |
| C | `M` (A/P) |
| D | `Lot` |
| E | `Saldo Awal` (dus) |
| F | `Hasil Produksi` (dus) — dari `Receipt Hasil Produksi` |
| G | `Spb` (dus, negatif) |
| H | `Saldo Akhir` (dus) |
| I | `Total P` (pallet) |
| J | `Tac In` (dus) |
| K | `Tac Out` (dus, negatif) |

---

## 2. Rumus per baris — `Total P`

```excel
I2  = IF(0,0,ROUNDUP(H2/108,0))     ' 30X30
I6  = IF(0,0,ROUNDUP(H6/96,0))      ' 40X40 & 30X60
I8  = IF(0,0,ROUNDUP(H8/132,0))     ' 25X40
I35 = IF(0,0,ROUNDUP(H35/120,0))    ' 20X40
```

Definisi:

```
Total P = ceil( Saldo Akhir / isi_pallet(ukuran) )
```

Pemakaian divisor (diverifikasi otomatis, 150 sel):

| Divisor | Ukuran | Jumlah sel |
|---|---|---|
| 96 | 40X40 (+ 30X60) | 88 |
| 108 | 30X30 | 13 |
| 120 | 20X40 | 21 |
| 132 | 25X40 | 28 |

Catatan:
- `IF(0,0,...)` → kondisinya literal `0` (selalu FALSE), jadi rumusnya **sama saja dengan `ROUNDUP(H/isi,0)`**. Sisa bentuk lama (dulu mungkin saklar per ukuran).
- `ROUNDUP` = pembulatan ke atas **per baris** → total pallet sedikit lebih besar dari kapasitas riil (pecahan pallet per item dibulatkan sendiri-sendiri).
- `AFTER` memakai formula identik tapi di kolom `J`: `J2 = IF(0,0,ROUNDUP(I2/108,0))`.

---

## 3. Rumus identitas saldo (implisit, dari data)

```
Saldo Akhir = Saldo Awal
            + Receipt Hasil Produksi + Inter Org In − Inter Org Out − Issuing
            + Hasil Produksi + Koreksi Hasil Produksi
            − Pemakaian Produksi + Koreksi Pemakaian Produksi
            + Transfer Hasil Produksi + Bpb + Bpr + Adjustment
            + Spb + Tac In + Tac Out + Ship Confirm + Other
```

Tanda kolom diambil dari **nilai yang sudah tersimpan di file** (`Spb`, `Tac Out`, `Issuing`, `Pemakaian Produksi` sudah negatif). Verifikasi: terpenuhi di **1642 dari 1643 baris data** `BEFORE` — satu pengecualian di [pemahaman-excel.md §6.1](pemahaman-excel.md).

> **Tanda `Bpr` = `+` (koreksi v0.4.0).** Hanya satu baris data yang punya `Bpr` (baris 557, `PKF-FG23`, lot `412M`): `422 − 93 − 96 + 96 = 329` sama dengan kolom `Saldo Akhir` di file. Dengan tanda `−` rumus ini meleset 192 dus dan Σ Saldo Akhir keluar 2.158.962 dus (yang benar: **2.159.154 dus**, sama dengan baris `Total` di file).

Di aplikasi, gunakan bentuk netral:

```
Saldo Akhir = Saldo Awal + Σ(kolom gerakan, dengan tanda di atas)
```

---

## 4. Blok ringkasan (baris 152–160)

### 4.1 Kolom kiri (B/C) — indikator utama

```excel
B152:UKURAN   F152:PALLET   H152:BARIS   I152:TERISI DUS   L152:BARIS   M152:TOTAL P   N152:DUS

C153 = M158                                  ' Total Kapasitas (Pallet)  = 4341.08
C154 = SUM(I2:I151)                          ' Terisi (Pallet)           = 2279
C155 = 54                                    ' Rata-Rata HP (Pallet)     = KONSTANTA MANUAL
C156 = 41                                    ' Rata-Rata Pengambilan (P) = KONSTANTA MANUAL
C157 = C153-C154                             ' Kapasitas Tersedia (P)    = 2062.08
C158 = C157/C155                             ' Estimasi Penuh (Hari)     = 38.186666...
C159 = C155-C156                             ' Pemasukan Bersih (P)      = 13
C160 = 164                                   ' Total Baris               = KONSTANTA MANUAL
```

### 4.2 Tabel per ukuran (baris 153–157, kolom E–N)

```excel
' --- kolom E: label ukuran (30X30, 25X40, 40X40, 20X40, 30X60)

' F = total pallet terisi per ukuran (range baris HARDCODED)
F153 = SUM(I150,I137:I138,I99,I57:I61,I2:I5)            ' 30X30 → 122
F154 = SUM(I63,I8:I34)                                   ' 25X40 → 1058
F155 = SUM(I151,I139:I149,I100:I136,I64:I98,I62,I6:I7)   ' 40X40 → 426
F156 = SUM(I35:I55)                                      ' 20X40 → 642
F157 = 31                                                ' 30X60 → KONSTANTA MANUAL

' G = share pallet terhadap total terisi
G153:G157 = F<baris>/C$154

' H = BARIS terpakai; pembagi = pallet per baris gudang (35 atau 28)
' ⚠ BUG FILE: H155 memakai pembagi 35 padahal 40X40 = 15 pallet/baris.
'   Akibatnya H158 = 77,2571 (salah); nilai benar = 93,4857. Aplikasi memakai
'   nilai benar (testdata/golden.json → used_rows 93.485714).
H153 = F153/35                                           ' 30X30 → 3.4857
H154 = F154/28                                           ' 25X40 → 37.7857
H155 = F155/35                                           ' 40X40 → 12.1714  (SALAH; seharusnya /15 → 28.4000)
H156 = F156/28                                           ' 20X40 → 22.9286
H157 = F157/35                                           ' 30X60 → 0.8857

' I = TERISI DUS per ukuran (SUM kolom H = Saldo Akhir, range HARDCODED)
I153 = SUM(H2:H5,H57:H61,H99,H137:H138,H150)             ' 30X30 → 12785
I154 = SUM(H8:H34,H63)                                   ' 25X40 → 138290
I155 = SUM(H151,H139:H149,H100:H136,H64:H98,H62,H6:H7)   ' 40X40 → 39453
I156 = SUM(H35:H55)                                      ' 20X40 → 75980
I157 = SUM(H56)                                          ' 30X60 → 2945

' J154 = total dus seluruh ukuran
J154 = SUM(H2:H151)                                      ' 269453

' K = share dus
K153:K157 = I<baris>/J$154

' L = alokasi BARIS gudang per ukuran (persentase MANUAL × 164 baris)
L153 = (5/100)*164        ' 30X30 → 8.2
L154 = (51/100)*164       ' 25X40 → 83.64
L155 = (15/100)*164       ' 40X40 → 24.6
L156 = (28/100)*164       ' 20X40 → 45.92
L157 = (1/100)*164        ' 30X60 → 1.64

' M = kapasitas PALLET per ukuran = alokasi baris × pallet per baris
M153 = L153*35            ' 287.00
M154 = L154*28            ' 2341.92
M155 = L155*15            ' 369.00  (40X40 = 15 pallet/baris; file memakai *15)
M156 = L156*28            ' 1285.76
M157 = L157*35            ' 57.40

' N = kapasitas DUS per ukuran = kapasitas pallet × standar isi
N153 = M153*108           ' 30996.00
N154 = M154*132           ' 309133.44
N155 = M155*96            ' 35424.00
N156 = M156*120           ' 154291.20
N157 = M157*96            ' 5510.40

' baris 158 = total
H158 = H153:H157          ' 77.2571 (baris terpakai) — ditulis sebagai RANGE, bukan SUM
                          ' nilai benar 93,4857 bila H155 = F155/15
I158 = SUM(I153:I157)     ' 269453
M158 = SUM(M153:M157)     ' 4341.08  (total kapasitas pallet)
N158 = SUM(N153:N157)     ' 535355.04 (total kapasitas dus)

' N159 = okupansi gudang dalam dus
N159 = J154/N158          ' 50.33%
```

### 4.3 Parameter tersirat

| Parameter | Nilai | Dipakai di |
|---|---|---|
| Total baris gudang | 164 | L153:L157 |
| Pallet per baris | 35 (30X30, 40X40, 30X60), 28 (25X40, 20X40) | H153:H157, M153:M157 |
| Alokasi baris per ukuran | 5% / 51% / 15% / 28% / 1% | L153:L157 |
| Standar isi (dus/pallet) | 108 / 132 / 96 / 120 / 96 | N153:N157, blok 163–168, kolom `Total P` |

---

## 5. Blok rata-rata (baris 161–168)

```excel
' E161:G161 = "Rata rata HP"    I161:K161 = "rata-rata pengambilan"

' --- Rata-rata HP (kiri) : kolom F = Hasil Produksi
F163 = AVERAGE(F150,F137:F138,F99,F57:F61,F2:F5)            ' 30X30 → 721.46 dus
F164 = AVERAGE(F63,F8:F34)                                   ' 25X40 → 3093.46
F165 = AVERAGE(F151,F139:F149,F100:F136,F64:F98,F62,F6:F7)   ' 40X40 → 336.51
F166 = AVERAGE(F35:F55)                                      ' 20X40 → 2476.57
F167 = AVERAGE(F56)                                          ' 30X60 → 0

G163 = F163/108    G164 = F164/132    G165 = F165/96    G166 = F166/120    G167 = F167/96
G168 = SUM(G163:G167)                                        ' 54.2589 pallet

' --- Rata-rata pengambilan (kanan) : kolom G = Spb (negatif)
J163 = AVERAGE(G150,G137:G138,G99,G57:G61,G2:G5)             ' −655.46 dus
J164 = AVERAGE(G63,G8:G34)                                   ' −1866.64
J165 = AVERAGE(G151,G139:G149,G100:G136,G64:G98,G62,G6:G7)   ' −608.52
J166 = AVERAGE(G35:G55)                                      ' −1405.67
J167 = AVERAGE(G56)                                          ' 0

K163 = ABS(J163:J167)     ' BUG — lihat §6
K164 = ABS(J164:J168)
K165 = ABS(J165:J169)
K166 = ABS(J166:J170)
K167 = ABS(J167:J171)

L163 = IF(0,0,ROUNDUP(K163/108,0))   ' 30X30 → 7
L164 = IF(0,0,ROUNDUP(K164/132,0))   ' 25X40 → 15
L165 = IF(0,0,ROUNDUP(K165/96,0))    ' 40X40 → 7
L166 = IF(0,0,ROUNDUP(K166/120,0))   ' 20X40 → 12
L167 = IF(0,0,ROUNDUP(K167/132,0))   ' 30X60 → 0  (divisor salah, harus 96)
L168 = SUM(L163:L167)                ' 41 pallet
```

Rumus bahasa manusia:

```
rata2 HP (dus)     = AVERAGE(Saldo Awal... bukan — AVERAGE(kolom Hasil Produksi) untuk baris berukuran X
rata2 HP (pallet)  = rata2 HP (dus) / standar isi(X)
rata2 pengambilan  = ABS(AVERAGE(kolom Spb) untuk baris berukuran X)
rata2 pengambilan (pallet) = rata2 pengambilan (dus) / standar isi(X)
```

> Perhatikan `AVERAGE` dihitung **per baris item**, bukan per hari. Jadi "54 pallet" itu artinya *rata-rata jumlah pallet per item pada periode 1–17 Okt*, bukan *per hari*. Angka inilah yang dipakai `Estimasi Penuh (Hari)` — kalibrasinya jadi tergantung jumlah baris item di cell. **Keputusan desain untuk aplikasi:** tampilkan keduanya (`per periode` dan `per hari` dengan pembagi jumlah hari), jangan diam diam meniru ambigu ini.

---

## 6. Bug & jebakan rumus

1. **`IF(0,0,...)`** — kondisi selalu FALSE. Sisa saklar lama; di aplikasi tulis langsung `ceil(x/isi)`.
2. **`ABS(J163:J167)`** — memakai *range* di dalam `ABS`, mengandalkan implicit intersection. Di Excel versi lama hasilnya benar (nilai barisnya sendiri); di Excel modern (dynamic array) bisa spill/`#VALUE!`. Aplikasi: `abs()` per nilai.
3. **Range `ABS` bergeser** — `J163:J167`, `J164:J168`, `J165:J169`, `J166:J170`, `J167:J171`. Akibat kopi-tengah. Tidak mengubah hasil karena implicit intersection mengambil satu nilai, tapi bukti file ini rentan salah salin.
4. **`L167` divisor salah** — `K167/132` untuk 30X60, seharusnya `96` (konsisten dengan `N157 = M157*96`). Dampak nol karena `K167 = 0` pada data contoh.
5. **Konstanta tempelan** — `C155 = 54`, `C156 = 41`, `C160 = 164`, `F157 = 31` bukan formula. Nilai sebenarnya dari `G168 = 54,2589` dan `L168 = 41` → `C155/C156` membulat/dipindah manual. Saat data berubah, indikator utama (`Estimasi Penuh`, `Pemasukan Bersih`) **tidak ikut berubah**. Aplikasi: hitung seluruhnya.
6. **Range baris hardcoded** per ukuran (§4.2) — basi kalau cell/filter/urutan berubah. Aplikasi: kelompokkan berdasarkan kolom `Ukuran` hasil ekstraksi dari `Item Name` (atau kolom `Ukuran` di `BEFORE`).
7. **`Total P` membulatkan per baris** — jumlah pallet sedikit melebihi kapasitas riil. Pertahankan (sudah jadi kebiasaan kerja), tapi tampilkan juga `Saldo Akhir / standar isi` tanpa pembulatan sebagai info.
8. **`AFTER` adalah nilai statis** — tidak ada kaitan hidup dengan `BEFORE`. Aplikasi menghitung ulang dari `BEFORE`, jadi hasilnya selalu sinkron.

---

## 7. Spesifikasi implementasi (Go, tanpa Excel)

```go
// Parameter — idealnya di-embed dari sheet BEFORE/lookup, bukan hardcode.
type StandarIsi map[string]int        // "30X30":108, "25X40":132, "40X40":96, "20X40":120, "30X60":96
type AlokasiBaris map[string]float64  // 0.05, 0.51, 0.15, 0.28, 0.01

func TotalP(saldoAkhir int, ukuran string) int {
    isi := standarIsi[ukuran]
    if isi <= 0 { return 0 }
    return int(math.Ceil(float64(saldoAkhir) / float64(isi)))
}

// Identitas saldo
saldoAkhir := saldoAwal + receiptHP + interOrgIn - interOrgOut - issuing +
    hasilProduksi + koreksiHP - pemakaian + koreksiPemakaian + transferHP +
    bpb - bpr + adjustment + spb + tacIn + tacOut + shipConfirm + other
```

Keluaran yang harus identik dengan `AFTER` untuk file contoh:

| Metrik | Nilai harapan |
|---|---|
| Baris data | 150 |
| Σ `Saldo Akhir` | 269.453 |
| Σ `Total P` | 2.279 |
| Total kapasitas | 4.341,08 pallet / 535.355,04 dus |
| Estimasi penuh | 38,186666… hari |
| Okupansi dus | 50,33% |

Test fixture: `excel/mutasi.xls`, cell `PKF-FG21` (nama file bebas — baca sheet `BEFORE`).
