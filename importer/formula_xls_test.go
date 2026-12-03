package importer

import (
	"math"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/ragiljarvis-max/zigma-go/calc"
)

// TestExtractXLSFormulas memastikan seluruh formula fixture ter-decode
// (bukan placeholder) dan polanya sesuai isi file.
func TestExtractXLSFormulas(t *testing.T) {
	cells, err := extractXLSFormulas("../excel/mutasi.xls")
	if err != nil {
		t.Fatalf("extract: %v", err)
	}
	if len(cells) != 377 {
		t.Fatalf("total formula = %d, mau 377", len(cells))
	}
	perSheet := map[string]int{}
	for _, c := range cells {
		perSheet[c.Sheet]++
		if !c.Supported {
			t.Fatalf("%s!%s ditandai tidak didukung: %s", c.Sheet, c.Ref, c.Formula)
		}
		if !strings.HasPrefix(c.Formula, "=") || len(c.Formula) < 3 {
			t.Fatalf("%s!%s rumus tidak valid: %q", c.Sheet, c.Ref, c.Formula)
		}
		for _, bad := range []string{"tidak didukung", "(shared)", "{...}", "#NAME?"} {
			if strings.Contains(c.Formula, bad) {
				t.Fatalf("%s!%s masih placeholder %q: %s", c.Sheet, c.Ref, bad, c.Formula)
			}
		}
	}
	if perSheet["AFTER"] != 150 || perSheet["PERHITUNGAN"] != 227 {
		t.Fatalf("distribusi formula per sheet berubah: %v", perSheet)
	}

	// AFTER!J<n> = IF(0,0,ROUNDUP(I<n>/<dus>,0))
	re := regexp.MustCompile(`^=IF\(0,0,ROUNDUP\(I([0-9]+)/([0-9]+),0\)\)$`)
	count := 0
	divisors := map[int]bool{}
	for _, c := range cells {
		if c.Sheet != "AFTER" {
			continue
		}
		if c.Col != 9 {
			t.Fatalf("%s!%s kolom %d, mau kolom J (9)", c.Sheet, c.Ref, c.Col)
		}
		m := re.FindStringSubmatch(c.Formula)
		if m == nil {
			t.Fatalf("pola tak terduga %s!%s: %s", c.Sheet, c.Ref, c.Formula)
		}
		if m[1] != strconv.Itoa(c.Row) {
			t.Fatalf("%s merujuk baris %s, mau %d", c.Ref, m[1], c.Row)
		}
		d, _ := strconv.Atoi(m[2])
		divisors[d] = true
		count++
	}
	if count != 150 {
		t.Fatalf("formula AFTER kolom J = %d, mau 150", count)
	}
	// Dus/pallet default yang muncul di fixture: 96, 108, 132
	for _, want := range []int{96, 108, 132} {
		if !divisors[want] {
			t.Fatalf("pembagi %d tidak ditemukan (ada: %v)", want, divisors)
		}
	}
}

// TestFormulaAccuracy membandingkan Total P hasil kalkulasi ZIGMA dengan nilai
// cache formula Excel pada fixture yang sama.
func TestFormulaAccuracy(t *testing.T) {
	wb, err := Import("../excel/mutasi.xls")
	if err != nil {
		t.Fatalf("import: %v", err)
	}
	computed := calc.Compute(toInputsForTest(wb.Rows), calc.DefaultParams())

	cells, err := extractXLSFormulas("../excel/mutasi.xls")
	if err != nil {
		t.Fatalf("extract: %v", err)
	}
	cache := map[int]float64{}
	for _, c := range cells {
		if c.Sheet == "AFTER" && c.Col == 9 {
			v, err := strconv.ParseFloat(c.Value, 64)
			if err != nil {
				t.Fatalf("%s nilai cache bukan angka: %q", c.Ref, c.Value)
			}
			cache[c.Row] = v
		}
	}
	if len(cache) != 150 {
		t.Fatalf("cache AFTER!J hanya %d baris", len(cache))
	}

	checked := 0
	for _, row := range computed {
		want, ok := cache[row.SourceRow]
		if !ok {
			continue
		}
		got := float64(row.TotalP)
		if math.Abs(want-got) > 1e-9 {
			t.Fatalf("baris %d (%s): TotalP=%v, Excel=%v", row.SourceRow, row.SizeKey, got, want)
		}
		checked++
	}
	if checked < 140 {
		t.Fatalf("hanya %d baris dibandingkan, mau >=140", checked)
	}
}

func toInputsForTest(rows []Row) []calc.RowInput {
	out := make([]calc.RowInput, 0, len(rows))
	for _, r := range rows {
		out = append(out, calc.RowInput{
			SourceRow: r.SourceRow, Cell: r.Cell, ItemCode: r.ItemCode, ItemName: r.ItemName,
			Brand: r.Brand, SizeRaw: r.SizeRaw, Lot: r.Lot,
			SaldoAwal: r.SaldoAwal, ReceiptHP: r.ReceiptHP, HasilProd: r.HasilProduksi, Spb: r.Spb,
			TacIn: r.TacIn, TacOut: r.TacOut, Adjustment: r.Adjustment, Bpr: r.Bpr, SaldoAkhir: r.SaldoAkhirFile,
			InterOrgIn: r.InterOrgIn, InterOrgOut: r.InterOrgOut, Issuing: r.Issuing,
			KoreksiHP: r.KoreksiHP, Pemakaian: r.Pemakaian, KoreksiPemakaian: r.KoreksiPemakaian,
			TransferHP: r.TransferHP, Bpb: r.Bpb, ShipConfirm: r.ShipConfirm, Other: r.Other,
		})
	}
	return out
}
