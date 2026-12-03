package calc

import "math"

type Params struct {
	DusPerPallet  map[string]int
	PalletsPerRow map[string]int
	RowAllocPct   map[string]float64
	GridTotalRows int
	CellRows      map[string]int
	// CellSizeRows[cell][ukuran] = baris fisik di lapangan. Satu cell boleh
	// campuran ukuran. Bila terisi, matriks ini sumber Total Baris & kapasitas.
	CellSizeRows map[string]map[string]int
	// CellTotalRows[cell] = batas jumlah baris semua ukuran dalam satu cell.
	// Wajib terisi (>0) untuk cell yang punya baris ukuran; Σ ukuran tidak
	// boleh melebihinya.
	CellTotalRows map[string]int `json:",omitempty"`
	// CellProfiles[cell] = parameter per cell (provenance profil tercatat).
	CellProfiles map[string]CellProfile `json:",omitempty"`
	// RNGFields menandai nilai mana yang berasal dari RNG (provenance per nilai).
	// Format: "<field>:<kunci>" mis. "DusPerPallet:40X40".
	RNGFields []string `json:",omitempty"`
	Days      int
}

// CellProfile adalah parameter ukuran yang berlaku khusus satu cell. Profil
// arsip tetap sumber default; entri di sini menimpanya untuk cell tersebut.
type CellProfile struct {
	ProfileID     int64          `json:"profile_id,omitempty"`
	ProfileName   string         `json:"profile_name,omitempty"`
	DusPerPallet  map[string]int `json:"DusPerPallet,omitempty"`
	PalletsPerRow map[string]int `json:"PalletsPerRow,omitempty"`
}

// EmptyParams: parameter tanpa nilai hardcode. Dipakai seed/fallback.
func EmptyParams() Params {
	return Params{
		DusPerPallet:  map[string]int{},
		PalletsPerRow: map[string]int{},
		RowAllocPct:   map[string]float64{},
	}
}

func (p Params) matrixTotal() int {
	var t int
	for _, bySize := range p.CellSizeRows {
		for _, n := range bySize {
			if n > 0 {
				t += n
			}
		}
	}
	return t
}

// TotalRows: total baris gudang. Prioritas: matriks cell×ukuran → Σ CellRows
// → GridTotalRows (model lama).
func (p Params) TotalRows() int {
	if t := p.matrixTotal(); t > 0 {
		return t
	}
	var t int
	for _, v := range p.CellRows {
		if v > 0 {
			t += v
		}
	}
	if t > 0 {
		return t
	}
	return p.GridTotalRows
}

// RowsFor: baris fisik untuk cell+ukuran dari matriks (0 bila tidak dialokasikan).
func (p Params) RowsFor(cell, size string) int {
	if bySize, ok := p.CellSizeRows[cell]; ok {
		return bySize[size]
	}
	return 0
}

// AllocRows: baris dialokasikan untuk satu ukuran. Matriks → Σ cell;
// model lama → RowAllocPct% × TotalRows.
func (p Params) AllocRows(size string) float64 {
	if p.matrixTotal() > 0 {
		var t int
		for _, bySize := range p.CellSizeRows {
			t += bySize[size]
		}
		return float64(t)
	}
	return p.RowAllocPct[size] / 100 * float64(p.TotalRows())
}

// CellRowsTotal: Σ baris semua ukuran untuk satu cell (turunan dari matriks).
func (p Params) CellRowsTotal(cell string) int {
	var t int
	for _, n := range p.CellSizeRows[cell] {
		if n > 0 {
			t += n
		}
	}
	return t
}

// ScopeCells membatasi parameter ke cell terpilih. Tanpa matriks, param
// dikembalikan apa adanya (model lama tidak punya kapasitas per cell).
func (p Params) ScopeCells(cells []string) Params {
	out := p
	if p.matrixTotal() == 0 || len(cells) == 0 {
		return out
	}
	// Bila tidak ada satupun cell terpilih yang cocok dengan matriks, jangan
	// buang semua — pertahankan matriks apa adanya supaya kapasitas tetap
	// terhitung (nama cell di matriks boleh tidak identik dengan nama di data).
	anyKeep := false
	for _, c := range cells {
		if _, ok := p.CellSizeRows[c]; ok {
			anyKeep = true
			break
		}
	}
	if !anyKeep && len(p.CellSizeRows) > 0 {
		return out
	}
	keep := make(map[string]bool, len(cells))
	for _, c := range cells {
		keep[c] = true
	}
	out.CellSizeRows = map[string]map[string]int{}
	kept := map[string]bool{}
	for cell, bySize := range p.CellSizeRows {
		if !keep[cell] {
			continue
		}
		cp := map[string]int{}
		for size, n := range bySize {
			if n != 0 {
				cp[size] = n
			}
		}
		if len(cp) > 0 {
			out.CellSizeRows[cell] = cp
			kept[cell] = true
		}
	}
	// Cell eksplisit tetap hidup meski semua ukuran saat ini bernilai nol.
	for cell := range p.CellTotalRows {
		if keep[cell] {
			kept[cell] = true
			if _, ok := out.CellSizeRows[cell]; !ok {
				out.CellSizeRows[cell] = map[string]int{}
			}
		}
	}
	for cell := range p.CellProfiles {
		if keep[cell] {
			kept[cell] = true
			if _, ok := out.CellSizeRows[cell]; !ok {
				out.CellSizeRows[cell] = map[string]int{}
			}
		}
	}
	// Total & profil per cell ikut cell yang bertahan — tanpa ini kapasitas
	// scope dan provenance profil hilang.
	out.CellTotalRows = map[string]int{}
	for cell, n := range p.CellTotalRows {
		if kept[cell] {
			out.CellTotalRows[cell] = n
		}
	}
	out.CellProfiles = map[string]CellProfile{}
	for cell, prof := range p.CellProfiles {
		if kept[cell] {
			out.CellProfiles[cell] = prof
		}
	}
	out.CellRows = map[string]int{}
	for cell, n := range p.CellRows {
		if keep[cell] {
			out.CellRows[cell] = n
		}
	}
	out.GridTotalRows = out.TotalRows()
	return out
}

func DefaultParams() Params {
	return Params{
		DusPerPallet: map[string]int{
			"30X30": 108, "25X40": 132, "40X40": 96, "20X40": 120, "30X60": 96,
		},
		PalletsPerRow: map[string]int{
			"30X30": 35, "25X40": 28, "40X40": 15, "20X40": 28, "30X60": 35,
		},
		RowAllocPct: map[string]float64{
			"30X30": 5, "25X40": 51, "40X40": 15, "20X40": 28, "30X60": 1,
		},
		GridTotalRows: 164,
		Days:          17,
	}
}

type RowInput struct {
	SourceRow  int
	Cell       string
	ItemCode   string
	ItemName   string
	Brand      string
	SizeRaw    string
	Lot        string
	IoID       string
	IoValue    string
	SubIoID    string
	AtID       string
	TagNo      string
	SaldoAwal  int
	ReceiptHP  int
	HasilProd  int
	Spb        int
	TacIn      int
	TacOut     int
	Adjustment int
	Bpr        int
	SaldoAkhir int

	InterOrgIn       int
	InterOrgOut      int
	Issuing          int
	KoreksiHP        int
	Pemakaian        int
	KoreksiPemakaian int
	TransferHP       int
	Bpb              int
	ShipConfirm      int
	Other            int
}

type RowResult struct {
	RowInput
	SizeKey     string
	SaldoCalc   int
	TotalP      int
	Mismatch    bool
	BrandCode   string
	UnroundedHP float64
}

func BalanceIdentity(r RowInput) int {
	return r.SaldoAwal +
		r.ReceiptHP + r.InterOrgIn - r.InterOrgOut - r.Issuing +
		r.HasilProd + r.KoreksiHP - r.Pemakaian + r.KoreksiPemakaian +
		r.TransferHP + r.Bpb + r.Bpr + r.Adjustment +
		r.Spb + r.TacIn + r.TacOut + r.ShipConfirm + r.Other
}

func TotalP(saldoAkhir int, sizeKey string, p Params) int {
	if saldoAkhir <= 0 {
		return 0
	}
	isi := p.DusPerPallet[sizeKey]
	if isi <= 0 {
		return 0
	}
	return int(math.Ceil(float64(saldoAkhir) / float64(isi)))
}

func Compute(rows []RowInput, p Params) []RowResult {
	out := make([]RowResult, 0, len(rows))
	for _, r := range rows {
		size := SizeOf(r.ItemName, r.SizeRaw)
		calc := BalanceIdentity(r)
		effective := p.ForCell(r.Cell)
		out = append(out, RowResult{
			RowInput:    r,
			SizeKey:     size,
			SaldoCalc:   calc,
			TotalP:      TotalP(calc, size, effective),
			Mismatch:    calc != r.SaldoAkhir,
			BrandCode:   NormalizeBrand(r),
			UnroundedHP: unrounded(calc, size, effective),
		})
	}
	return out
}

func unrounded(saldo int, sizeKey string, p Params) float64 {
	isi := p.DusPerPallet[sizeKey]
	if isi <= 0 || saldo <= 0 {
		return 0
	}
	return float64(saldo) / float64(isi)
}
