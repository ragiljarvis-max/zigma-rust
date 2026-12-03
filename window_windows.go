//go:build windows

// window_windows.go — jendela aplikasi native Windows memakai WebView2 (bukan
// Chrome/Edge). Binary dibangun dengan -H=windowsgui sehingga tidak ada jendela
// konsol; window WebView2 ini satu-satunya yang tampil.
package main

import (
	"log"
	"os"
	"os/exec"
	"path/filepath"
	"unsafe"

	webview2 "github.com/jchv/go-webview2"
	"golang.org/x/sys/windows"
)

const (
	wmSetIcon     = 0x0080
	iconSmall     = 0
	iconBig       = 1
	imageIcon     = 1
	lrLoadFile    = 0x0010
	lrDefaultSize = 0x0040
)

var (
	user32           = windows.NewLazySystemDLL("user32.dll")
	procSendMessageW = user32.NewProc("SendMessageW")
	procLoadImageW   = user32.NewProc("LoadImageW")
	iconFileReady    bool
)

// writeIconFile menulis ikon embedded ke folder data sekali saja, lalu
// mengembalikan path-nya. Dipakai LoadImageW (butuh file, bukan resource .syso).
func writeIconFile() string {
	if dataDir == "" {
		return ""
	}
	p := filepath.Join(dataDir, "zigma.ico")
	if st, err := os.Stat(p); err == nil && st.Size() == int64(len(zigmaICO)) {
		return p
	}
	if err := os.WriteFile(p, zigmaICO, 0o644); err != nil {
		return ""
	}
	return p
}

// applyIcon memasang ikon ZIGMA pada window (taskbar + judul), bukan ikon default.
func applyIcon(hwnd unsafe.Pointer) {
	p := writeIconFile()
	if p == "" || hwnd == nil {
		return
	}
	name, err := windows.UTF16PtrFromString(p)
	if err != nil {
		return
	}
	for _, kind := range []uintptr{iconBig, iconSmall} {
		h, _, _ := procLoadImageW.Call(0, uintptr(unsafe.Pointer(name)), imageIcon, 0, 0, lrLoadFile|lrDefaultSize)
		if h != 0 {
			procSendMessageW.Call(uintptr(hwnd), wmSetIcon, kind, h)
		}
	}
	iconFileReady = true
}

// openWindow membuka jendela aplikasi native (WebView2). Blok sampai window
// ditutup. Mengembalikan false bila runtime WebView2 tidak tersedia.
func openWindow(url string) bool {
	// Matikan fitur translate bawaan Chromium (WebView2/Edge).
	_ = os.Setenv("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
		"--disable-features=msEdgeTranslate,Translate,msTranslationUI")

	w := webview2.NewWithOptions(webview2.WebViewOptions{
		Debug:     false,
		AutoFocus: true,
		DataPath:  filepath.Join(dataDir, "webview2"),
		WindowOptions: webview2.WindowOptions{
			Title:  "ZIGMA",
			Width:  1280,
			Height: 860,
			Center: true,
		},
	})
	if w == nil {
		return fallbackWindow(url)
	}
	defer w.Destroy()
	applyIcon(w.Window())
	w.Navigate(url)
	w.Run()
	return true
}

// fallbackWindow dipakai hanya bila runtime WebView2 tidak terpasang.
func fallbackWindow(url string) bool {
	for _, name := range []string{"msedge.exe", "microsoft-edge", "chrome.exe", "google-chrome"} {
		path, err := exec.LookPath(name)
		if err != nil {
			continue
		}
		cmd := exec.Command(path,
			"--app="+url,
			"--window-size=1280,860",
			"--disable-features=msEdgeTranslate,Translate",
			"--disable-component-update",
			"--no-first-run",
			"--no-default-browser-check",
		)
		if err := cmd.Start(); err == nil {
			log.Printf("window: fallback %s (WebView2 tidak terpasang)", name)
			return true
		}
	}
	if err := exec.Command("rundll32", "url.dll,FileProtocolHandler", url).Start(); err == nil {
		return true
	}
	return false
}
