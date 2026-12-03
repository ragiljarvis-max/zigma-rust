package importer

import (
	"encoding/binary"
	"math"
	"os"
	"strconv"
	"strings"
)

// FormulaCell adalah satu sel berformula dari workbook sumber.
type FormulaCell struct {
	Sheet     string
	Row       int    // 1-based (seperti source_row)
	Col       int    // 0-based
	Ref       string // mis. "I2"
	Formula   string // teks rumus, termasuk "="
	Value     string // nilai cache bila numerik
	Supported bool   // false = token tidak terdukung (teks tetap diisi)
}

// ── token BIFF8 ───────────────────────────────────────────────────────────

type biffToken struct {
	op   byte
	data []byte
}

const (
	ptgExp       = 0x01
	ptgTbl       = 0x02
	ptgAdd       = 0x03
	ptgSub       = 0x04
	ptgMul       = 0x05
	ptgDiv       = 0x06
	ptgPower     = 0x07
	ptgConcat    = 0x08
	ptgLT        = 0x09
	ptgLE        = 0x0A
	ptgEQ        = 0x0B
	ptgGE        = 0x0C
	ptgGT        = 0x0D
	ptgNE        = 0x0E
	ptgIsect     = 0x0F
	ptgUnion     = 0x10
	ptgRange     = 0x11
	ptgUplus     = 0x12
	ptgUminus    = 0x13
	ptgPercent   = 0x14
	ptgParen     = 0x15
	ptgMissArg   = 0x16
	ptgStr       = 0x17
	ptgAttr      = 0x19
	ptgErr       = 0x1C
	ptgBool      = 0x1D
	ptgInt       = 0x1E
	ptgNum       = 0x1F
	ptgArray     = 0x20
	ptgFunc      = 0x21
	ptgFuncVar   = 0x22
	ptgName      = 0x23
	ptgRef       = 0x24
	ptgArea      = 0x25
	ptgMemArea   = 0x26
	ptgMemErr    = 0x27
	ptgMemNoMem  = 0x28
	ptgMemFunc   = 0x29
	ptgRefErr    = 0x2A
	ptgAreaErr   = 0x2B
	ptgRefN      = 0x2C
	ptgAreaN     = 0x2D
	ptgNameX     = 0x39
	ptgRef3d     = 0x3A
	ptgArea3d    = 0x3B
	ptgRefErr3d  = 0x3C
	ptgAreaErr3d = 0x3D
)

// tokenDataLen mengembalikan panjang data (tanpa opcode) untuk token BIFF8.
// ok=false bila opcode tidak dikenal.
func tokenDataLen(rgce []byte, i int) (n int, ok bool) {
	op := rgce[i]
	switch op {
	case 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A, 0x0B, 0x0C,
		0x0D, 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x13, 0x14, 0x15, 0x16:
		return 0, true
	case ptgExp, ptgTbl:
		return 4, true
	case ptgStr:
		if i+2 >= len(rgce) {
			return 0, false
		}
		cch := int(rgce[i+1])
		flags := rgce[i+2]
		n := 2 + cch
		if flags&0x01 != 0 {
			n = 2 + cch*2
		}
		return n, i+1+n <= len(rgce)
	case ptgAttr:
		// BIFF8: grbit (2) + data (1). Ukuran tetap 3 byte data.
		return 3, true
	case 0x18, 0x1A, 0x1B:
		return 4, true
	case ptgErr, ptgBool:
		return 1, true
	case ptgInt:
		return 2, true
	case ptgNum:
		return 8, true
	case ptgArray:
		return 7, true
	case ptgFunc:
		return 2, true
	case ptgFuncVar:
		return 3, true
	case ptgName:
		return 4, true
	case ptgRef, ptgRefN, ptgRefErr:
		return 4, true
	case ptgArea, ptgAreaN, ptgAreaErr:
		return 8, true
	case ptgMemArea, ptgMemErr, ptgMemNoMem, ptgMemFunc:
		return 6, true
	case ptgNameX, ptgRef3d, ptgRefErr3d:
		return 6, true
	case ptgArea3d, ptgAreaErr3d:
		return 10, true
	}
	// kelas varian (ptg 0x41..0x7D) memakai ukuran sama dengan 0x21..0x3D
	if op >= 0x41 && op <= 0x7D {
		base := op - 0x20
		dummy := append([]byte{base}, rgce[i+1:]...)
		return tokenDataLen(dummy, 0)
	}
	return 0, false
}

func splitTokens(rgce []byte) ([]biffToken, bool) {
	var toks []biffToken
	for i := 0; i < len(rgce); {
		n, ok := tokenDataLen(rgce, i)
		if !ok || i+1+n > len(rgce) {
			return toks, false
		}
		op := rgce[i]
		// ptg kelas varian (0x41..0x7D) dinormalkan ke kelas dasar (0x21..0x3D)
		if op >= 0x41 && op <= 0x7D {
			op -= 0x20
		}
		toks = append(toks, biffToken{op: op, data: rgce[i+1 : i+1+n]})
		i += 1 + n
	}
	return toks, true
}

// ── nama fungsi ──────────────────────────────────────────────────────────

var funcNames = map[int]string{
	0: "COUNT", 1: "IF", 2: "ISNA", 3: "ISERROR", 4: "SUM", 5: "AVERAGE",
	6: "MIN", 7: "MAX", 8: "ROW", 9: "COLUMN", 10: "NA", 11: "NPV",
	12: "STDEV", 13: "DOLLAR", 14: "FIXED", 15: "SIN", 16: "COS", 17: "TAN",
	18: "ATAN", 19: "PI", 20: "SQRT", 21: "EXP", 22: "LN", 23: "LOG10",
	24: "ABS", 25: "INT", 26: "SIGN", 27: "ROUND", 28: "LOOKUP", 29: "INDEX",
	30: "REPT", 31: "MID", 32: "LEN", 33: "VALUE", 34: "TRUE", 35: "FALSE",
	36: "AND", 37: "OR", 38: "NOT", 39: "MOD", 40: "DCOUNT", 41: "DSUM",
	42: "DAVERAGE", 43: "DMIN", 44: "DMAX", 45: "DSTDEV", 46: "VAR",
	47: "DVAR", 48: "TEXT", 49: "LINEST", 50: "TREND", 51: "LOGEST",
	52: "GROWTH", 56: "PV", 57: "FV", 58: "NPER", 59: "PMT", 60: "RATE",
	63: "RAND", 64: "MATCH", 65: "DATE", 66: "TIME", 67: "DAY", 68: "MONTH",
	69: "YEAR", 70: "WEEKDAY", 71: "HOUR", 72: "MINUTE", 73: "SECOND",
	74: "NOW", 75: "AREAS", 76: "ROWS", 77: "COLUMNS", 78: "OFFSET",
	82: "SEARCH", 83: "TRANSPOSE", 86: "TYPE", 97: "ATAN2", 98: "ASIN",
	99: "ACOS", 100: "CHOOSE", 101: "HLOOKUP", 102: "VLOOKUP", 105: "ISREF",
	109: "LOG", 111: "CHAR", 112: "LOWER", 113: "UPPER", 114: "PROPER",
	115: "LEFT", 116: "RIGHT", 117: "EXACT", 118: "TRIM", 119: "REPLACE",
	120: "SUBSTITUTE", 121: "CODE", 124: "FIND", 125: "CELL", 126: "ISERR",
	127: "ISTEXT", 128: "ISNUMBER", 129: "ISBLANK", 130: "T", 131: "N",
	140: "DATEVALUE", 141: "TIMEVALUE", 142: "SLN", 143: "SYD", 144: "DDB",
	148: "INDIRECT", 162: "CLEAN", 163: "MDETERM", 164: "MINVERSE",
	165: "MMULT", 169: "COUNTA", 183: "PRODUCT", 184: "FACT", 189: "DPRODUCT",
	190: "ISNONTEXT", 191: "STDEVP", 192: "VARP", 193: "DSTDEVP", 194: "DVARP",
	195: "TRUNC", 196: "ISLOGICAL", 197: "DCOUNTA", 204: "USDOLLAR",
	205: "FINDB", 206: "SEARCHB", 207: "REPLACEB", 208: "LEFTB", 209: "RIGHTB",
	210: "MIDB", 211: "LENB", 212: "ROUNDUP", 213: "ROUNDDOWN", 214: "ASC",
	215: "DBCS", 216: "RANK", 219: "ADDRESS", 220: "DAYS360", 221: "TODAY",
	222: "VDB", 227: "MEDIAN", 228: "SUMPRODUCT", 229: "SINH", 230: "COSH",
	231: "TANH", 232: "ASINH", 233: "ACOSH", 234: "ATANH", 235: "DGET",
	244: "INFO", 247: "DB", 252: "FREQUENCY", 261: "ERROR.TYPE",
	269: "AVEDEV", 270: "BETADIST", 271: "GAMMALN", 272: "BETAINV",
	273: "BINOMDIST", 274: "CHIDIST", 275: "CHIINV", 276: "COMBIN",
	277: "CONFIDENCE", 278: "CRITBINOM", 279: "EVEN", 280: "EXPONDIST",
	281: "FDIST", 282: "FINV", 283: "FISHER", 284: "FISHERINV",
	285: "FLOOR", 286: "GAMMADIST", 287: "GAMMAINV", 288: "CEILING",
	289: "HYPGEOMDIST", 290: "LOGNORMDIST", 291: "LOGINV", 292: "NEGBINOMDIST",
	293: "NORMDIST", 294: "NORMSDIST", 295: "NORMINV", 296: "NORMSINV",
	297: "STANDARDIZE", 298: "ODD", 299: "PERMUT", 300: "POISSON",
	301: "TDIST", 302: "WEIBULL", 303: "SUMXMY2", 304: "SUMX2MY2",
	305: "SUMX2PY2", 306: "CHITEST", 307: "CORREL", 308: "COVAR",
	309: "FORECAST", 310: "FTEST", 311: "INTERCEPT", 312: "PEARSON",
	313: "RSQ", 314: "STEYX", 315: "SLOPE", 316: "TTEST", 317: "PROB",
	318: "DEVSQ", 319: "GEOMEAN", 320: "HARMEAN", 321: "SUMSQ",
	322: "KURT", 323: "SKEW", 324: "ZTEST", 325: "LARGE", 326: "SMALL",
	327: "QUARTILE", 328: "PERCENTILE", 329: "PERCENTRANK", 330: "MODE",
	331: "TRIMMEAN", 332: "TINV", 336: "CONCATENATE", 337: "POWER",
	338: "RADIANS", 339: "DEGREES", 340: "SUBTOTAL", 341: "SUMIF",
	342: "COUNTIF", 343: "COUNTBLANK", 344: "ISPMT", 345: "DATEDIF",
	346: "DATESTRING", 347: "NUMBERSTRING", 348: "ROMAN", 349: "OPEN",
	350: "HYPERLINK", 351: "PHONETIC", 354: "AVERAGEA", 355: "MAXA",
	356: "MINA", 357: "STDEVPA", 358: "VARPA", 359: "STDEVA", 360: "VARA",
	362: "PHONETIC", 363: "BAHTTEXT", 366: "THAIDAYOFWEEK",
	370: "IFERROR", 371: "COUNTIFS", 372: "SUMIFS", 373: "AVERAGEIF",
	374: "AVERAGEIFS",
}

// ── util ─────────────────────────────────────────────────────────────────

func colName(idx int) string {
	if idx < 0 {
		return "?"
	}
	name := ""
	for idx >= 0 {
		name = string(rune('A'+idx%26)) + name
		idx = idx/26 - 1
	}
	return name
}

func cellName(row, col int) string {
	if row < 1 || col < 0 {
		return "#REF"
	}
	return colName(col) + strconv.Itoa(row)
}

// ptgRef: row (2) col (2) — 0-based, flag relatif di bit 15/14.
func parseRef(data []byte, baseRow int) (string, bool) {
	if len(data) < 4 {
		return "", false
	}
	rw := int(binary.LittleEndian.Uint16(data[0:2]))
	col := int(binary.LittleEndian.Uint16(data[2:4]))
	rowRel := col&0x8000 != 0
	col &= 0x3FFF
	if !rowRel {
		rw &= 0x3FFF
	}
	row := rw + 1
	_ = rowRel
	_ = baseRow
	return cellName(row, col), true
}

func parseArea(data []byte) (string, bool) {
	if len(data) < 8 {
		return "", false
	}
	r1 := int(binary.LittleEndian.Uint16(data[0:2]))
	r2 := int(binary.LittleEndian.Uint16(data[2:4]))
	c1raw := binary.LittleEndian.Uint16(data[4:6])
	c2raw := binary.LittleEndian.Uint16(data[6:8])
	c1 := int(c1raw & 0x3FFF)
	c2 := int(c2raw & 0x3FFF)
	r1 &= 0x3FFF
	r2 &= 0x3FFF
	if r1 == r2 && c1 == c2 {
		return cellName(r1+1, c1), true
	}
	return cellName(r1+1, c1) + ":" + cellName(r2+1, c2), true
}

// ── render RPN → teks ────────────────────────────────────────────────────

type fxVal struct {
	text  string
	isErr bool
}

func renderTokens(toks []biffToken) (string, bool) {
	var stack []fxVal
	pop := func() (fxVal, fxVal, bool) {
		if len(stack) < 2 {
			return fxVal{}, fxVal{}, false
		}
		b := stack[len(stack)-1]
		a := stack[len(stack)-2]
		stack = stack[:len(stack)-2]
		return a, b, true
	}
	popN := func(n int) ([]fxVal, bool) {
		if len(stack) < n {
			return nil, false
		}
		items := stack[len(stack)-n:]
		stack = stack[:len(stack)-n]
		return items, true
	}

	for _, t := range toks {
		op := t.op
		switch {
		// operator biner
		case op >= 0x03 && op <= 0x11:
			a, b, ok := pop()
			if !ok {
				return "", false
			}
			sym := map[byte]string{
				ptgAdd: "+", ptgSub: "-", ptgMul: "*", ptgDiv: "/", ptgPower: "^",
				ptgConcat: "&", ptgLT: "<", ptgLE: "<=", ptgEQ: "=", ptgGE: ">=",
				ptgGT: ">", ptgNE: "<>", ptgIsect: " ", ptgUnion: ",", ptgRange: ":",
			}[op]
			if op == ptgRange {
				stack = append(stack, fxVal{text: a.text + ":" + b.text})
			} else {
				stack = append(stack, fxVal{text: a.text + sym + b.text})
			}
		// operator uner
		case op == ptgUplus || op == ptgUminus || op == ptgPercent:
			if len(stack) == 0 {
				return "", false
			}
			v := stack[len(stack)-1]
			switch op {
			case ptgUplus:
				v.text = "+" + v.text
			case ptgUminus:
				v.text = "-" + v.text
			default:
				v.text = v.text + "%"
			}
			stack[len(stack)-1] = v
		case op == ptgParen:
			if len(stack) == 0 {
				return "", false
			}
			v := stack[len(stack)-1]
			v.text = "(" + v.text + ")"
			stack[len(stack)-1] = v
		case op == ptgMissArg:
			stack = append(stack, fxVal{text: ""})
		case op == ptgInt:
			if len(t.data) < 2 {
				return "", false
			}
			stack = append(stack, fxVal{text: strconv.Itoa(int(binary.LittleEndian.Uint16(t.data)))})
		case op == ptgNum:
			if len(t.data) < 8 {
				return "", false
			}
			bits := binary.LittleEndian.Uint64(t.data)
			f := math.Float64frombits(bits)
			stack = append(stack, fxVal{text: formatNum(f)})
		case op == ptgStr:
			if len(t.data) < 2 {
				return "", false
			}
			cch := int(t.data[0])
			flags := t.data[1]
			var s string
			if flags&0x01 != 0 {
				if len(t.data) < 2+cch*2 {
					return "", false
				}
				raw := make([]uint16, cch)
				for i := 0; i < cch; i++ {
					raw[i] = binary.LittleEndian.Uint16(t.data[2+i*2:])
				}
				s = decodeUTF16Bytes(raw)
			} else {
				if len(t.data) < 2+cch {
					return "", false
				}
				s = string(t.data[2 : 2+cch])
			}
			stack = append(stack, fxVal{text: `"` + strings.ReplaceAll(s, `"`, `""`) + `"`})
		case op == ptgBool:
			if len(t.data) < 1 {
				return "", false
			}
			if t.data[0] != 0 {
				stack = append(stack, fxVal{text: "TRUE"})
			} else {
				stack = append(stack, fxVal{text: "FALSE"})
			}
		case op == ptgErr:
			if len(t.data) < 1 {
				return "", false
			}
			stack = append(stack, fxVal{text: errText(t.data[0]), isErr: true})
		case op == ptgRef || op == ptgRefN:
			ref, ok := parseRef(t.data, 0)
			if !ok {
				return "", false
			}
			stack = append(stack, fxVal{text: ref})
		case op == ptgArea || op == ptgAreaN:
			ref, ok := parseArea(t.data)
			if !ok {
				return "", false
			}
			stack = append(stack, fxVal{text: ref})
		case op == ptgRef3d:
			if len(t.data) < 6 {
				return "", false
			}
			ref, ok := parseRef(t.data[2:], 0)
			if !ok {
				return "", false
			}
			stack = append(stack, fxVal{text: ref})
		case op == ptgArea3d:
			if len(t.data) < 10 {
				return "", false
			}
			ref, ok := parseArea(t.data[2:])
			if !ok {
				return "", false
			}
			stack = append(stack, fxVal{text: ref})
		case op == ptgRefErr || op == ptgRefErr3d:
			stack = append(stack, fxVal{text: "#REF!", isErr: true})
		case op == ptgAreaErr || op == ptgAreaErr3d:
			stack = append(stack, fxVal{text: "#REF!", isErr: true})
		case op == ptgFunc:
			if len(t.data) < 2 {
				return "", false
			}
			id := int(binary.LittleEndian.Uint16(t.data))
			argc, okArity := funcArity[id]
			if !okArity {
				return "", false
			}
			args, ok := popN(argc)
			if !ok {
				return "", false
			}
			parts := make([]string, 0, len(args))
			for _, a := range args {
				parts = append(parts, a.text)
			}
			stack = append(stack, fxVal{text: funcName(id) + "(" + strings.Join(parts, ",") + ")"})
		case op == ptgFuncVar:
			if len(t.data) < 3 {
				return "", false
			}
			argc := int(t.data[0])
			id := int(binary.LittleEndian.Uint16(t.data[1:]))
			args, ok := popN(argc)
			if !ok {
				return "", false
			}
			parts := make([]string, 0, len(args))
			for _, a := range args {
				parts = append(parts, a.text)
			}
			stack = append(stack, fxVal{text: funcName(id) + "(" + strings.Join(parts, ",") + ")"})
		case op == ptgName || op == ptgNameX:
			stack = append(stack, fxVal{text: "#NAME?"})
		case op == ptgArray:
			stack = append(stack, fxVal{text: "{...}"})
		case op == ptgAttr || op == ptgExp || op == ptgTbl ||
			op == ptgMemArea || op == ptgMemErr || op == ptgMemNoMem || op == ptgMemFunc ||
			op == 0x18 || op == 0x1A || op == 0x1B:
			// kendali/metadata: tidak menghasilkan nilai
		default:
			return "", false
		}
	}
	if len(stack) != 1 {
		return "", false
	}
	return stack[0].text, true
}

// funcArity: jumlah argumen tetap untuk fungsi yang dikodekan sebagai ptgFunc
// (MS-XLS 2.5.198.17 / iftab). Fungsi variadik memakai ptgFuncVar.
var funcArity = map[int]int{
	2: 1, 3: 1, 8: 0, 9: 0, 10: 0, 15: 1, 16: 1, 17: 1, 18: 1, 19: 0,
	20: 1, 21: 1, 22: 1, 23: 1, 24: 1, 25: 1, 26: 1, 27: 2, 30: 2, 31: 3,
	32: 1, 33: 1, 34: 0, 35: 0, 38: 1, 39: 2, 48: 2, 63: 0, 65: 3, 66: 3,
	67: 1, 68: 1, 69: 1, 70: 1, 71: 1, 72: 1, 73: 1, 74: 0, 75: 1, 76: 1,
	77: 1, 82: 3, 86: 1, 97: 2, 98: 1, 99: 1, 105: 1, 109: 2, 111: 1,
	112: 1, 113: 1, 114: 1, 115: 2, 116: 2, 117: 2, 118: 1, 119: 4, 120: 3,
	121: 1, 124: 3, 126: 1, 127: 1, 128: 1, 129: 1, 130: 1, 131: 1,
	140: 1, 141: 1, 142: 3, 143: 4, 144: 4, 148: 2, 162: 1, 163: 1,
	164: 1, 165: 2, 169: 1, 183: 1, 184: 1, 190: 1, 191: 1, 192: 1,
	195: 2, 196: 1, 212: 2, 213: 2, 214: 1, 215: 1, 216: 3, 219: 4,
	220: 2, 221: 0, 227: 1, 229: 1, 230: 1, 231: 1, 232: 1, 233: 1, 234: 1,
	269: 1, 279: 1, 280: 1, 285: 2, 288: 2, 298: 1, 322: 1, 323: 1,
	330: 1, 337: 2, 338: 1, 339: 1, 343: 1, 344: 4, 348: 1,
}

func funcName(id int) string {
	if n, ok := funcNames[id]; ok {
		return n
	}
	return "FUNC" + strconv.Itoa(id)
}

func errText(code byte) string {
	switch code {
	case 0x00:
		return "#NULL!"
	case 0x07:
		return "#DIV/0!"
	case 0x0F:
		return "#VALUE!"
	case 0x17:
		return "#REF!"
	case 0x1D:
		return "#NAME?"
	case 0x24:
		return "#NUM!"
	case 0x2A:
		return "#N/A"
	}
	return "#ERR"
}

func decodeUTF16Bytes(u []uint16) string {
	b := make([]byte, len(u)*2)
	for i, v := range u {
		binary.LittleEndian.PutUint16(b[i*2:], v)
	}
	return decodeUTF16(b)
}

func formatNum(f float64) string {
	if math.IsNaN(f) || math.IsInf(f, 0) {
		return "0"
	}
	if f == math.Trunc(f) && math.Abs(f) < 1e15 {
		return strconv.FormatFloat(f, 'f', -1, 64)
	}
	return strconv.FormatFloat(f, 'g', 15, 64)
}

// ── ekstraksi .xls ───────────────────────────────────────────────────────

func extractXLSFormulas(path string) ([]FormulaCell, error) {
	data, err := os.ReadFile(path)
	if err != nil {
		return nil, err
	}
	ole, err := openOLE(data)
	if err != nil {
		return nil, err
	}
	wb, err := ole.stream("Workbook")
	if err != nil {
		wb, err = ole.stream("Book")
		if err != nil {
			return nil, err
		}
	}

	// Kumpulkan record beserta offsetnya.
	type rec struct {
		off int
		id  int
		len int
	}
	var recs []rec
	for i := 0; i+4 <= len(wb); {
		id := int(binary.LittleEndian.Uint16(wb[i : i+2]))
		ln := int(binary.LittleEndian.Uint16(wb[i+2 : i+4]))
		if ln > 8224 {
			break
		}
		recs = append(recs, rec{off: i, id: id, len: ln})
		i += 4 + ln
	}

	// Nama sheet dari BOUNDSHEET (posisi stream → nama).
	type bound struct {
		pos  int
		name string
	}
	var bounds []bound
	for _, r := range recs {
		if r.id != 0x0085 || r.len < 8 {
			continue
		}
		pos := int(binary.LittleEndian.Uint32(wb[r.off+4 : r.off+8]))
		cch := int(wb[r.off+10])
		flags := wb[r.off+11]
		start := r.off + 12
		if start+cch > len(wb) {
			continue
		}
		var name string
		if flags&0x01 != 0 {
			name = decodeUTF16(wb[start : start+cch*2])
		} else {
			name = string(wb[start : start+cch])
		}
		bounds = append(bounds, bound{pos: pos, name: name})
	}
	if len(bounds) > 1 {
		for i := 0; i < len(bounds); i++ {
			for j := i + 1; j < len(bounds); j++ {
				if bounds[j].pos < bounds[i].pos {
					bounds[i], bounds[j] = bounds[j], bounds[i]
				}
			}
		}
	}
	sheetOf := func(off int) string {
		name := ""
		for _, b := range bounds {
			if off >= b.pos {
				name = b.name
			}
		}
		return name
	}

	var out []FormulaCell
	for _, r := range recs {
		if r.id != 0x0006 || r.len < 22 {
			continue
		}
		row := int(binary.LittleEndian.Uint16(wb[r.off+4:r.off+6])) + 1
		col := int(binary.LittleEndian.Uint16(wb[r.off+6 : r.off+8]))
		numBits := binary.LittleEndian.Uint64(wb[r.off+10 : r.off+18])
		cce := int(binary.LittleEndian.Uint16(wb[r.off+24 : r.off+26]))
		if cce <= 0 || r.off+26+cce > len(wb) {
			continue
		}
		rgce := wb[r.off+26 : r.off+26+cce]

		toks, ok := splitTokens(rgce)
		text := ""
		supported := ok
		if ok {
			// ptgExp (referensi ke master) → tampilkan sebagai referensi sel induk
			if len(toks) == 1 && toks[0].op == ptgExp {
				text = "(shared)"
				supported = true
			} else {
				text, supported = renderTokens(toks)
			}
		}
		if text == "" {
			text = "(tidak didukung)"
		}
		value := ""
		f := math.Float64frombits(numBits)
		if !math.IsNaN(f) && math.Abs(f) > 0 && !math.IsInf(f, 0) {
			value = formatNum(f)
		} else if math.Abs(f) < 1e-12 {
			value = "0"
		}
		out = append(out, FormulaCell{
			Sheet:     sheetOf(r.off),
			Row:       row,
			Col:       col,
			Ref:       cellName(row, col),
			Formula:   "=" + text,
			Value:     value,
			Supported: supported,
		})
	}

	// Ekspansi ptgExp: salin rumus master + offset baris relatif.
	return expandShared(out), nil
}

// expandShared mengisi sel yang hanya berisi ptgExp dengan rumus master
// (dengan penyesuaian referensi relatif baris/kolom).
func expandShared(cells []FormulaCell) []FormulaCell {
	type key struct{ sheet, ref string }
	masters := map[key]FormulaCell{}
	tokByCell := map[key][]biffToken{}
	for _, c := range cells {
		masters[key{c.Sheet, c.Ref}] = c
	}
	// ptgExp sudah tidak membawa info master di struct; gunakan pola: sel
	// dengan formula "(shared)" akan diisi dari master terdekat pada kolom yang
	// sama (perilaku Excel untuk shared formula vertikal).
	byCol := map[string][]FormulaCell{}
	for _, c := range cells {
		k := c.Sheet + "|" + strconv.Itoa(c.Col)
		byCol[k] = append(byCol[k], c)
	}
	for k := range byCol {
		list := byCol[k]
		// urutkan menurut baris
		for i := 0; i < len(list); i++ {
			for j := i + 1; j < len(list); j++ {
				if list[j].Row < list[i].Row {
					list[i], list[j] = list[j], list[i]
				}
			}
		}
		var lastMaster *FormulaCell
		for i := range list {
			c := &list[i]
			if c.Formula != "=(shared)" {
				lastMaster = c
				continue
			}
			if lastMaster == nil {
				continue
			}
			shift := c.Row - lastMaster.Row
			c.Formula = shiftFormula(lastMaster.Formula, shift)
			c.Supported = lastMaster.Supported
		}
		byCol[k] = list
	}
	var out []FormulaCell
	for _, list := range byCol {
		out = append(out, list...)
	}
	for i := 0; i < len(out); i++ {
		for j := i + 1; j < len(out); j++ {
			if out[j].Sheet < out[i].Sheet ||
				(out[j].Sheet == out[i].Sheet && (out[j].Row < out[i].Row ||
					(out[j].Row == out[i].Row && out[j].Col < out[i].Col))) {
				out[i], out[j] = out[j], out[i]
			}
		}
	}
	_ = tokByCell
	return out
}

// shiftFormula menggeser referensi relatif baris sebesar delta.
func shiftFormula(formula string, delta int) string {
	if delta == 0 || formula == "" {
		return formula
	}
	var b strings.Builder
	body := formula
	if strings.HasPrefix(body, "=") {
		body = body[1:]
	}
	i := 0
	for i < len(body) {
		// string literal
		if body[i] == '"' {
			j := i + 1
			for j < len(body) {
				if body[j] == '"' {
					if j+1 < len(body) && body[j+1] == '"' {
						j += 2
						continue
					}
					break
				}
				j++
			}
			if j >= len(body) {
				b.WriteString(body[i:])
				return "=" + b.String()
			}
			b.WriteString(body[i : j+1])
			i = j + 1
			continue
		}
		// referensi sel / area
		if body[i] >= 'A' && body[i] <= 'Z' {
			j := i
			for j < len(body) && body[j] >= 'A' && body[j] <= 'Z' {
				j++
			}
			letters := body[i:j]
			k := j
			for k < len(body) && body[k] >= '0' && body[k] <= '9' {
				k++
			}
			// bukan ref bila diikuti '(' (nama fungsi) atau tidak ada angka
			if k == j || (k < len(body) && (body[k] == '(')) {
				b.WriteString(body[i:k])
				i = k
				continue
			}
			row, err := strconv.Atoi(body[j:k])
			if err != nil {
				b.WriteString(body[i:k])
				i = k
				continue
			}
			newRow := row + delta
			if newRow >= 1 {
				// pertahankan bentuk kolom; $ absolut tidak dideteksi di sini,
				// sehingga hanya dipakai untuk shared formula vertikal.
				b.WriteString(letters + strconv.Itoa(newRow))
			} else {
				b.WriteString("#REF!")
			}
			i = k
			continue
		}
		b.WriteByte(body[i])
		i++
	}
	return "=" + b.String()
}
