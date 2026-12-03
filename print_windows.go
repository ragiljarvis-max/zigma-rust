//go:build windows

// print_windows.go — print native Windows: daftar printer via EnumPrintersW,
// cetak RAW via winspool (OpenPrinter/StartDocPrinter/WritePrinter) dengan
// DEVMODE kertas + portrait yang di-set lewat DocumentPropertiesW.

package main

import (
	"unsafe"

	"golang.org/x/sys/windows"
)

var (
	winspool      = windows.NewLazySystemDLL("winspool.dll")
	procEnumPrt   = winspool.NewProc("EnumPrintersW")
	procOpenPrt   = winspool.NewProc("OpenPrinterW")
	procClosePrt  = winspool.NewProc("ClosePrinter")
	procStartDoc  = winspool.NewProc("StartDocPrinterW")
	procEndDoc    = winspool.NewProc("EndDocPrinter")
	procStartPage = winspool.NewProc("StartPagePrinter")
	procEndPage   = winspool.NewProc("EndPagePrinter")
	procWritePrt  = winspool.NewProc("WritePrinter")
	procDocProps  = winspool.NewProc("DocumentPropertiesW")
	procGetDefPrt = winspool.NewProc("GetDefaultPrinterW")
	procGlobLock  = windows.NewLazySystemDLL("kernel32.dll").NewProc("GlobalLock")
	procGlobUnlck = windows.NewLazySystemDLL("kernel32.dll").NewProc("GlobalUnlock")
	procGlobFree  = windows.NewLazySystemDLL("kernel32.dll").NewProc("GlobalFree")
)

// PRINTER_INFO_4 (level 4): hanya nama printer + server + atribut.
type printerInfo4 struct {
	pPrinterName *uint16
	pServerName  *uint16
	Attributes   uint32
}

const (
	printerEnumLocal   = 0x00000002
	printerEnumConnect = 0x00000008
)

// listPrinters: nama printer lokal + koneksi yang terpasang.
func listPrinters() ([]string, error) {
	var needed, returned uint32
	procEnumPrt.Call(
		uintptr(printerEnumLocal|printerEnumConnect), 0, 4,
		uintptr(0), 0, uintptr(unsafe.Pointer(&needed)), uintptr(unsafe.Pointer(&returned)),
	)
	if needed == 0 {
		return nil, nil
	}
	buf := make([]byte, needed)
	ret, _, _ := procEnumPrt.Call(
		uintptr(printerEnumLocal|printerEnumConnect), 0, 4,
		uintptr(unsafe.Pointer(&buf[0])), uintptr(needed),
		uintptr(unsafe.Pointer(&needed)), uintptr(unsafe.Pointer(&returned)),
	)
	if ret == 0 {
		return nil, nil // EnumPrinters gagal → daftar kosong
	}
	var out []string
	items := (*[1 << 16]printerInfo4)(unsafe.Pointer(&buf[0]))[:returned:returned]
	for _, it := range items {
		if it.pPrinterName == nil {
			continue
		}
		out = append(out, windows.UTF16PtrToString(it.pPrinterName))
	}
	return dedupe(out), nil
}

func dedupe(in []string) []string {
	seen := map[string]bool{}
	var out []string
	for _, s := range in {
		if s == "" || seen[s] {
			continue
		}
		seen[s] = true
		out = append(out, s)
	}
	return out
}

// defaultPrinter: printer default Windows.
func defaultPrinter() string {
	var n uint32 = 0
	procGetDefPrt.Call(0, uintptr(unsafe.Pointer(&n)))
	if n == 0 {
		return ""
	}
	buf := make([]uint16, n)
	ret, _, _ := procGetDefPrt.Call(uintptr(unsafe.Pointer(&buf[0])), uintptr(n))
	if ret == 0 {
		return ""
	}
	return windows.UTF16ToString(buf)
}

// devmodeW: subset DEVMODEW yang dipakai (kertas + orientasi).
type devmodeW struct {
	dmDeviceName       [32]uint16
	dmSpecVersion      uint16
	dmDriverVersion    uint16
	dmSize             uint16
	dmDriverExtra      uint16
	dmFields           uint32
	dmOrientation      int16
	dmPaperSize        int16
	dmPaperLength      int16
	dmPaperWidth       int16
	dmScale            int16
	dmCopies           int16
	dmDefaultSource    int16
	dmPrintQuality     int16
	dmColor            int16
	dmDuplex           int16
	dmYResolution      int16
	dmTTOption         int16
	dmCollate          int16
	dmFormName         [32]uint16
	dmLogPixels        uint16
	dmBitsPerPel       uint32
	dmPelsWidth        uint32
	dmPelsHeight       uint32
	dmDisplayFlags     uint32
	dmDisplayFrequency uint32
	dmICMMethod        uint32
	dmICMIntent        uint32
	dmMediaType        uint32
	dmDitherType       uint32
	dmReserved1        uint32
	dmReserved2        uint32
	dmPanningWidth     uint32
	dmPanningHeight    uint32
}

const (
	dmOrientationPortrait = 1
	dmPaperLetter         = 1
	dmPaperA4             = 9
	dmFieldPaperSize      = 0x00000002
	dmFieldPaperLength    = 0x00000004
	dmFieldPaperWidth     = 0x00000008
	dmFieldOrientation    = 0x00000001
	dmOutBuffer           = 0x00000002
	dmInBuffer            = 0x00000008
)

// paperDevMode: isi DEVMODE sesuai kertas pilihan; 8×11 lewat custom length/width
// (bergantung driver — kalau tak didukung, driver memakai kertas defaultnya).
func paperDevMode(dm *devmodeW, paper string) {
	dm.dmOrientation = dmOrientationPortrait
	dm.dmFields |= dmFieldOrientation | dmFieldPaperSize | dmFieldPaperLength | dmFieldPaperWidth
	switch paper {
	case "letter85":
		dm.dmPaperSize = dmPaperLetter
		dm.dmPaperLength = 2794 // 11 in
		dm.dmPaperWidth = 2159  // 8.5 in
	case "a4":
		dm.dmPaperSize = dmPaperA4
		dm.dmPaperLength = 2970 // 297 mm
		dm.dmPaperWidth = 2100  // 210 mm
	default: // letter8: Letter 8×11
		dm.dmPaperSize = dmPaperLetter
		dm.dmPaperLength = 2794 // 11 in
		dm.dmPaperWidth = 2032  // 8 in
	}
}

type docInfoW struct {
	pDocName    *uint16
	pOutputFile *uint16
	pDataType   *uint16
}

// rawPrint: kirim teks (sudah termasuk form feed) ke printer sebagai data RAW.
func rawPrint(printer string, data []byte, paper string) error {
	name, err := windows.UTF16PtrFromString(printer)
	if err != nil {
		return err
	}
	var h windows.Handle
	ret, _, e := procOpenPrt.Call(uintptr(unsafe.Pointer(name)), uintptr(unsafe.Pointer(&h)), 0)
	if ret == 0 {
		if e == windows.ERROR_SUCCESS {
			e = windows.ERROR_ACCESS_DENIED
		}
		return e
	}
	defer procClosePrt.Call(uintptr(h))

	if err := setPrinterPaper(h, printer, paper); err != nil {
		return err
	}

	docName, _ := windows.UTF16PtrFromString("ZIGMA Laporan Mutasi Stock")
	dataType, _ := windows.UTF16PtrFromString("RAW")
	di := docInfoW{pDocName: docName, pOutputFile: nil, pDataType: dataType}
	job, _, e := procStartDoc.Call(uintptr(h), 1, uintptr(unsafe.Pointer(&di)))
	if job == 0 {
		return e
	}
	if ret, _, _ := procStartPage.Call(uintptr(h)); ret == 0 {
		procEndDoc.Call(uintptr(h))
		return windows.ERROR_PRINT_CANCELLED
	}
	var written uint32
	ret, _, e = procWritePrt.Call(uintptr(h), uintptr(unsafe.Pointer(&data[0])), uintptr(len(data)), uintptr(unsafe.Pointer(&written)))
	procEndPage.Call(uintptr(h))
	procEndDoc.Call(uintptr(h))
	if ret == 0 {
		return e
	}
	return nil
}

// setPrinterPaper: DEVMODE default printer → portrait + kertas pilihan.
func setPrinterPaper(h windows.Handle, printer, paper string) error {
	name, err := windows.UTF16PtrFromString(printer)
	if err != nil {
		return err
	}
	hm, _, e := procDocProps.Call(0, uintptr(h), uintptr(unsafe.Pointer(name)), 0, 0, dmOutBuffer)
	if hm == 0 {
		return e
	}
	ptr, _, _ := procGlobLock.Call(hm)
	if ptr == 0 {
		procGlobFree.Call(hm)
		return windows.ERROR_ACCESS_DENIED
	}
	dm := (*devmodeW)(unsafe.Pointer(ptr))
	paperDevMode(dm, paper)
	procGlobUnlck.Call(hm)
	// Commit perubahan ke driver (DM_IN_BUFFER + DM_OUT_BUFFER).
	if ret, _, e := procDocProps.Call(0, uintptr(h), uintptr(unsafe.Pointer(name)), hm, hm, dmInBuffer|dmOutBuffer); ret < 0 {
		procGlobFree.Call(hm)
		return e
	}
	procGlobFree.Call(hm)
	return nil
}
