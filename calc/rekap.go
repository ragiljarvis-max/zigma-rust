package calc

import (
	"math"
	"sort"
)

type SizeRecap struct {
	Size           string
	Pallets        int
	Dus            int
	Rows           int
	SharePallet    float64
	ShareDus       float64
	CapacityPallet float64
	CapacityDus    float64
	RowAlloc       float64
	// Turunan langsung dari parameter + angka terisi (kolom H/L sheet PERHITUNGAN).
	PalletsPerRow int     `json:"PalletsPerRow"`
	DusPerPallet  int     `json:"DusPerPallet"`
	UsedRows      float64 `json:"UsedRows"`  // H = Pallets / PalletsPerRow
	AllocRows     float64 `json:"AllocRows"` // L = RowAlloc/100 × TotalRows
	// Canonical menandai 5 ukuran standar (punya standar isi 1 pallet).
	Canonical bool `json:"Canonical"`
}

type Summary struct {
	Rows           int
	Filled         int
	CapacityPallet float64
	CapacityDus    float64
	Available      float64
	AvgHP          float64
	AvgPickup      float64
	Net            float64
	Days           float64
	TotalRows      int
	DusTotal       int
	Occupancy      float64
	Mismatch       int
	Sizes          []SizeRecap
	OtherSizes     int
	// CapacityKnown false bila kapasitas belum bisa dihitung (parameter kosong).
	CapacityKnown bool
}

var sizeOrder = []string{"30X30", "25X40", "40X40", "20X40", "30X60"}

// sizeList: 5 ukuran kanonik dulu (urutan tetap), lalu ukuran lain yang muncul
// di data (urut abjad). Semua ukuran masuk rekap supaya Σ kolom == total.
func sizeList(agg map[string]*SizeRecap) []string {
	out := make([]string, 0, len(agg))
	for _, s := range sizeOrder {
		if _, ok := agg[s]; ok {
			out = append(out, s)
		}
	}
	var extra []string
	for s := range agg {
		if !isCanonical(s) {
			extra = append(extra, s)
		}
	}
	sort.Strings(extra)
	return append(out, extra...)
}

func isCanonical(size string) bool {
	return IsCanonicalSize(size)
}

// IsCanonicalSize: true bila ukuran termasuk 5 standar (30X30,25X40,40X40,20X40,30X60).
func IsCanonicalSize(size string) bool {
	for _, s := range sizeOrder {
		if s == size {
			return true
		}
	}
	return false
}

func ComputeSummary(rows []RowResult, p Params) Summary {
	s := Summary{CapacityPallet: 0, CapacityDus: 0, TotalRows: p.TotalRows()}
	agg := map[string]*SizeRecap{}
	for _, size := range sizeOrder {
		agg[size] = &SizeRecap{Size: size, Canonical: true}
	}
	// Ukuran yang hanya ada di matriks (belum ada baris data) tetap masuk rekap
	// bila punya alokasi baris > 0, supaya kapasitasnya tidak hilang.
	matrixSizes := map[string]bool{}
	for _, bySize := range p.CellSizeRows {
		for size := range bySize {
			matrixSizes[size] = true
		}
	}
	for size := range matrixSizes {
		if _, ok := agg[size]; !ok && p.AllocRows(size) > 0 {
			agg[size] = &SizeRecap{Size: size, Canonical: IsCanonicalSize(size)}
		}
	}

	for _, r := range rows {
		s.Rows++
		s.Filled += r.TotalP
		s.DusTotal += r.SaldoCalc
		if r.Mismatch {
			s.Mismatch++
		}
		a := agg[r.SizeKey]
		if a == nil {
			a = &SizeRecap{Size: r.SizeKey}
			agg[r.SizeKey] = a
		}
		a.Pallets += r.TotalP
		a.Dus += r.SaldoCalc
		a.Rows++
	}

	hpDus := map[string]float64{}
	hpCnt := map[string]int{}
	pickDus := map[string]float64{}
	pickCnt := map[string]int{}
	for _, r := range rows {
		hpDus[r.SizeKey] += float64(r.ReceiptHP)
		hpCnt[r.SizeKey]++
		pickDus[r.SizeKey] += float64(r.Spb)
		pickCnt[r.SizeKey]++
	}

	for _, size := range sizeList(agg) {
		a := agg[size]
		ppr := p.PalletsPerRow[size]
		isi := p.DusPerPallet[size]
		a.AllocRows = p.AllocRows(size)
		if tr := p.TotalRows(); tr > 0 {
			a.RowAlloc = a.AllocRows / float64(tr) * 100
		} else {
			a.RowAlloc = p.RowAllocPct[size]
		}
		a.PalletsPerRow = ppr
		a.DusPerPallet = isi
		a.CapacityPallet = a.AllocRows * float64(ppr)
		a.CapacityDus = a.CapacityPallet * float64(isi)
		if ppr > 0 {
			a.UsedRows = float64(a.Pallets) / float64(ppr)
		}
		s.CapacityPallet += a.CapacityPallet
		s.CapacityDus += a.CapacityDus

		if isi > 0 && hpCnt[size] > 0 {
			s.AvgHP += (hpDus[size] / float64(hpCnt[size])) / float64(isi)
		}
		if isi > 0 && pickCnt[size] > 0 {
			s.AvgPickup += math.Ceil(math.Abs(pickDus[size]/float64(pickCnt[size])) / float64(isi))
		}
		if !a.Canonical && a.Rows > 0 {
			s.OtherSizes++
		}
	}

	s.CapacityKnown = s.CapacityPallet > 0
	s.Available = s.CapacityPallet - float64(s.Filled)
	s.Net = s.AvgHP - s.AvgPickup
	if !s.CapacityKnown {
		s.Available = 0
		s.Occupancy = 0
		s.Days = 0
	} else {
		if s.AvgHP > 0 {
			s.Days = s.Available / s.AvgHP
		}
		if s.CapacityDus > 0 {
			s.Occupancy = float64(s.DusTotal) / s.CapacityDus * 100
		}
	}

	for _, size := range sizeList(agg) {
		a := agg[size]
		if s.Filled > 0 {
			a.SharePallet = float64(a.Pallets) / float64(s.Filled) * 100
		}
		if s.DusTotal > 0 {
			a.ShareDus = float64(a.Dus) / float64(s.DusTotal) * 100
		}
		s.Sizes = append(s.Sizes, *a)
	}
	return s
}
