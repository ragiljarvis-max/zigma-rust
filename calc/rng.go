package calc

import (
	"fmt"
	"strings"
)

// Provenance RNG: nilai yang lahir dari tombol dadu ditandai di RNGFields
// supaya UI bisa menampilkan indikator dan tombol "destroy all RNG" hanya
// menghapus nilai hasil RNG — nilai ketikan manual tidak tersentuh.
//
// Format penanda: "<field>:<kunci>" dengan kunci `cell|ukuran` untuk matriks
// cell×ukuran dan `ukuran` (atau `cell`) untuk field lain.
const (
	RNGDusPerPallet  = "DusPerPallet"
	RNGPalletsPerRow = "PalletsPerRow"
	RNGCellTotalRows = "CellTotalRows"
	RNGCellSizeRows  = "CellSizeRows"
)

func rngKey(field, key string) string { return field + ":" + key }

// MarkRNG menandai satu nilai sebagai hasil RNG (idempoten). Parameter
// dikembalikan sebagai salinan, jadi pemanggil wajib memakai hasilnya.
func (p Params) MarkRNG(field, key string) Params {
	k := rngKey(field, key)
	for _, f := range p.RNGFields {
		if f == k {
			return p
		}
	}
	out := p.clone()
	out.RNGFields = append(out.RNGFields, k)
	return out
}

// IsRNG: apakah nilai field+kunci berasal dari RNG.
func (p Params) IsRNG(field, key string) bool {
	k := rngKey(field, key)
	for _, f := range p.RNGFields {
		if f == k {
			return true
		}
	}
	return false
}

// RNGCount: jumlah nilai bertanda RNG (dipakai indikator topbar).
func (p Params) RNGCount() int { return len(p.RNGFields) }

// DestroyRNG mengosongkan semua nilai bertanda RNG dan membuang penandanya.
// Nilai ketikan manual tetap. Parameter asal tidak diubah. Mengembalikan
// salinan bersih + jumlah nilai yang dihapus.
func (p Params) DestroyRNG() (Params, int) {
	out := p.clone()
	removed := 0
	for _, f := range p.RNGFields {
		i := strings.Index(f, ":")
		if i <= 0 {
			continue
		}
		field, key := f[:i], f[i+1:]
		switch field {
		case RNGDusPerPallet:
			if _, ok := out.DusPerPallet[key]; ok {
				out.DusPerPallet[key] = 0
				removed++
			}
		case RNGPalletsPerRow:
			if _, ok := out.PalletsPerRow[key]; ok {
				out.PalletsPerRow[key] = 0
				removed++
			}
		case RNGCellTotalRows:
			if _, ok := out.CellTotalRows[key]; ok {
				out.CellTotalRows[key] = 0
				removed++
			}
		case RNGCellSizeRows:
			j := strings.Index(key, "|")
			if j <= 0 {
				continue
			}
			cell, size := key[:j], key[j+1:]
			if bySize, ok := out.CellSizeRows[cell]; ok {
				if _, ok := bySize[size]; ok {
					bySize[size] = 0
					removed++
				}
			}
		}
	}
	out.RNGFields = nil
	return out, removed
}

func RNGCount(p Params) int { return p.RNGCount() }

func DestroyRNG(p Params) Params {
	out, _ := p.DestroyRNG()
	return out
}

// IsRNG is a package-level convenience for callers that don't retain methods.
func IsRNG(p Params, field, key string) bool { return p.IsRNG(field, key) }

// NormalizeCellTotals mengisi CellTotalRows yang kosong/0 dengan Σ baris ukuran
// cell tersebut. Operator cukup mengisi matriks ukuran; total baris per cell
// diturunkan otomatis sehingga tidak lagi gagal simpan hanya karena field itu
// kosong. Nilai total yang sudah lebih besar dari Σ tidak diubah.
func NormalizeCellTotals(p *Params) {
	if p == nil {
		return
	}
	if p.CellTotalRows == nil {
		p.CellTotalRows = map[string]int{}
	}
	for cell, bySize := range p.CellSizeRows {
		sum := 0
		for _, rows := range bySize {
			if rows > 0 {
				sum += rows
			}
		}
		if sum > 0 && p.CellTotalRows[cell] < sum {
			p.CellTotalRows[cell] = sum
		}
	}
}

func ValidateCellSizeRows(p Params) error {
	for cell, bySize := range p.CellSizeRows {
		total := 0
		for size, rows := range bySize {
			if rows < 0 {
				return fmt.Errorf("jumlah baris tidak boleh negatif: cell %q ukuran %q", cell, size)
			}
			total += rows
		}
		if total > 0 {
			limit := p.CellTotalRows[cell]
			if limit <= 0 {
				return fmt.Errorf("cell %q memiliki %d baris ukuran tetapi total baris per cell kosong/0", cell, total)
			}
			if total > limit {
				return fmt.Errorf("cell %q memiliki %d baris, melebihi total baris per cell %d", cell, total, limit)
			}
		}
	}
	return ValidateCellProfiles(p)
}

// ValidateCellProfiles: override per cell tidak boleh bernilai negatif dan
// wajib punya nama cell. Menjaga agar parameter per cell tidak diam-diam
// tidak berpengaruh karena salah kunci.
func ValidateCellProfiles(p Params) error {
	for cell, prof := range p.CellProfiles {
		if strings.TrimSpace(cell) == "" {
			return fmt.Errorf("parameter per cell tanpa nama cell")
		}
		for size, v := range prof.DusPerPallet {
			if v < 0 {
				return fmt.Errorf("cell %q ukuran %q: dus/pallet tidak boleh negatif", cell, size)
			}
		}
		for size, v := range prof.PalletsPerRow {
			if v < 0 {
				return fmt.Errorf("cell %q ukuran %q: pallet/baris tidak boleh negatif", cell, size)
			}
		}
	}
	return nil
}

// ForCell: parameter efektif satu cell — profil per cell (bila ada) menimpa
// nilai global. Parameter asal tidak diubah.
func (p Params) ForCell(cell string) Params {
	out := p
	cp, ok := p.CellProfiles[cell]
	if !ok {
		return out
	}
	if len(cp.DusPerPallet) > 0 {
		out.DusPerPallet = map[string]int{}
		for k, v := range p.DusPerPallet {
			out.DusPerPallet[k] = v
		}
		for k, v := range cp.DusPerPallet {
			out.DusPerPallet[k] = v
		}
	}
	if len(cp.PalletsPerRow) > 0 {
		out.PalletsPerRow = map[string]int{}
		for k, v := range p.PalletsPerRow {
			out.PalletsPerRow[k] = v
		}
		for k, v := range cp.PalletsPerRow {
			out.PalletsPerRow[k] = v
		}
	}
	return out
}

// FlattenCellProfiles: gabungkan semua CellProfiles menjadi map global
// DusPerPallet/PalletsPerRow per ukuran (dipakai ComputeSummary yang bekerja
// per ukuran, bukan per cell). Profil per cell menimpa nilai global.
func (p Params) FlattenCellProfiles() Params {
	out := p
	if len(p.CellProfiles) == 0 {
		return out
	}
	dus := map[string]int{}
	for k, v := range p.DusPerPallet {
		dus[k] = v
	}
	ppr := map[string]int{}
	for k, v := range p.PalletsPerRow {
		ppr[k] = v
	}
	for _, prof := range p.CellProfiles {
		for k, v := range prof.DusPerPallet {
			if v > 0 {
				dus[k] = v
			}
		}
		for k, v := range prof.PalletsPerRow {
			if v > 0 {
				ppr[k] = v
			}
		}
	}
	out.DusPerPallet = dus
	out.PalletsPerRow = ppr
	return out
}

// clone: salinan dalam (map baru) supaya operasi RNG tidak merusak asal.
func (p Params) clone() Params {
	out := p
	out.DusPerPallet = copyIntMap(p.DusPerPallet)
	out.PalletsPerRow = copyIntMap(p.PalletsPerRow)
	out.RowAllocPct = map[string]float64{}
	for k, v := range p.RowAllocPct {
		out.RowAllocPct[k] = v
	}
	out.CellRows = copyIntMap(p.CellRows)
	out.CellTotalRows = copyIntMap(p.CellTotalRows)
	out.CellSizeRows = map[string]map[string]int{}
	for c, bySize := range p.CellSizeRows {
		cp := map[string]int{}
		for k, v := range bySize {
			cp[k] = v
		}
		out.CellSizeRows[c] = cp
	}
	out.CellProfiles = map[string]CellProfile{}
	for c, prof := range p.CellProfiles {
		pc := prof
		pc.DusPerPallet = copyIntMap(prof.DusPerPallet)
		pc.PalletsPerRow = copyIntMap(prof.PalletsPerRow)
		out.CellProfiles[c] = pc
	}
	if p.RNGFields != nil {
		out.RNGFields = append([]string{}, p.RNGFields...)
	}
	return out
}

func copyIntMap(in map[string]int) map[string]int {
	out := map[string]int{}
	for k, v := range in {
		out[k] = v
	}
	return out
}
