package main

import (
	"errors"
	"flag"
	"fmt"
	"log"
	"net"
	"net/http"
	"os"
	"os/signal"
	"strings"
	"syscall"
	"time"

	"github.com/ragiljarvis-max/zigma-go/store"
)

const defaultPort = 40111
const portMin = 10000
const portMax = 65535

func main() {
	port := flag.Int("port", defaultPort, "port HTTP (5 digit)")
	host := flag.String("host", "127.0.0.1", "host bind (daftar dipisah koma: 127.0.0.1,100.x.y.z)")
	dataFlag := flag.String("data", "", "folder data (default: samping binary / folder OS)")
	dbFlag := flag.String("db", "", "path file database")
	importFlag := flag.String("import", "", "import satu file Excel lalu keluar")
	periodStart := flag.String("period-start", "", "periode mulai (YYYY-MM-DD) untuk -import")
	periodEnd := flag.String("period-end", "", "periode akhir (YYYY-MM-DD) untuk -import")
	noWindow := flag.Bool("no-window", false, "jalan sebagai server saja")
	idle := flag.Duration("idle", 3*time.Hour, "auto-stop setelah idle (0 = nonaktif)")
	showVersion := flag.Bool("version", false, "cetak versi & build lalu keluar")
	flag.Parse()

	if *showVersion {
		fmt.Printf("%s (build %s)\n", AppVersionString(), BuildStamp)
		return
	}

	if *port < portMin || *port > portMax {
		log.Fatalf("port %d tidak valid: wajib 5 digit (%d-%d)", *port, portMin, portMax)
	}

	if err := resolvePaths(*dataFlag); err != nil {
		log.Fatalf("%v", err)
	}
	if *dbFlag != "" {
		dbPath = *dbFlag
	}

	st, err := store.Open(dbPath)
	if err != nil {
		log.Fatalf("gagal membuka database: %v", err)
	}
	defer st.Close()

	if *importFlag != "" {
		if err := runImport(st, *importFlag, *periodStart, *periodEnd); err != nil {
			log.Fatalf("import gagal: %v", err)
		}
		return
	}

	if reuseExisting(*port, *noWindow) {
		return
	}

	hosts := splitHosts(*host)
	lns, err := bindAll(hosts, *port)
	if err != nil {
		log.Fatalf("gagal memulai server: %v", err)
	}
	defer func() {
		for _, ln := range lns {
			_ = ln.Close()
		}
	}()
	actual := *port

	token := newToken()
	if err := writePortInfo(portInfo{
		Port:      actual,
		PID:       pid(),
		Token:     token,
		Exe:       exePath(),
		StartedAt: time.Now().UTC().Format(time.RFC3339),
		Version:   AppVersion,
	}); err != nil {
		log.Printf("peringatan: gagal menulis %s: %v", portPath, err)
	}
	defer removePortInfo()

	tracker := newIdleTracker(*idle)
	srv := &http.Server{
		Handler:           tracker.wrap(newRouter(token, actual, st, tracker)),
		ReadHeaderTimeout: 10 * time.Second,
	}

	localURL := fmt.Sprintf("http://127.0.0.1:%d", actual)
	fmt.Printf("🚀 %s (build %s) — %s\n", AppVersionString(), BuildStamp, localURL)
	fmt.Printf("🌐 Bind: %s\n", strings.Join(hosts, ", "))
	for _, h := range hosts {
		if h != "127.0.0.1" && h != "localhost" {
			fmt.Printf("   → http://%s:%d\n", h, actual)
		}
	}
	if *idle > 0 {
		fmt.Printf("⏱  Auto-stop idle: %s\n", idle.String())
	}
	fmt.Println("📁 Data:", dataDir)

	if !*noWindow {
		if openWindow(localURL) {
			fmt.Println("🪟  Window dibuka (mode --app)")
		} else {
			fmt.Println("i️  Browser tidak ditemukan — buka manual:", localURL)
		}
	} else {
		fmt.Println("i️  Mode server (-no-window). Buka manual:", localURL)
	}

	stop := make(chan struct{})
	idleCh := make(chan string, 1)
	go tracker.watch(idleCh, stop)

	go func() {
		sig := make(chan os.Signal, 1)
		signal.Notify(sig, os.Interrupt, syscall.SIGTERM)
		select {
		case <-sig:
			fmt.Println("\nserver dihentikan")
		case reason := <-idleCh:
			fmt.Println("\nauto-stop: " + reason)
		}
		close(stop)
		_ = srv.Close()
	}()

	errc := make(chan error, len(lns))
	for _, ln := range lns {
		ln := ln
		go func() {
			err := srv.Serve(ln)
			if err != nil && err != http.ErrServerClosed && !errors.Is(err, net.ErrClosed) {
				errc <- err
				return
			}
			errc <- nil
		}()
	}
	for range lns {
		if err := <-errc; err != nil {
			log.Fatalf("server error: %v", err)
		}
	}
}

func reuseExisting(port int, noWindow bool) bool {
	if h, ok := probeHealth(port); ok {
		if info, ok := readPortInfo(); ok && info.Port == port && h.Token == info.Token {
			url := fmt.Sprintf("http://127.0.0.1:%d", port)
			fmt.Printf("i️  Instance ZIGMA sudah jalan — memakai %s\n", url)
			if !noWindow {
				openWindow(url)
			}
			return true
		}
	}
	return false
}

// bindAll membuka listener untuk semua host pada port yang SAMA. Port tidak
// pernah diganti: kalau terpakai, hentikan pemegang port (SIGTERM→3s→SIGKILL /
// taskkill /T /F) lalu bind ulang. Proses sistem tidak pernah dimatikan.
func bindAll(hosts []string, port int) ([]net.Listener, error) {
	try := func() []net.Listener {
		var out []net.Listener
		for _, h := range hosts {
			ln, err := net.Listen("tcp", addr(h, port))
			if err != nil {
				for _, o := range out {
					_ = o.Close()
				}
				return nil
			}
			out = append(out, ln)
		}
		return out
	}

	if lns := try(); lns != nil {
		return lns, nil
	}

	// Pemegang port: instance ZIGMA (zombie) atau proses lain — sama-sama
	// dihentikan paksa, kecuali proses sistem (session 0 / SYSTEM / PID ≤ 4).
	owner := "proses lain"
	pid := portOwnerPID(port)
	if info, ok := readPortInfo(); ok && info.Port == port &&
		processAlive(info.PID) && isOwnProcess(info.PID, info.Exe) {
		pid = info.PID
		owner = "instance ZIGMA lama"
	}
	if pid > 0 {
		if n := portOwnerName(pid); n != "" {
			owner = fmt.Sprintf("%s (PID %d)", shortName(n), pid)
		} else if owner == "proses lain" {
			owner = fmt.Sprintf("PID %d", pid)
		}
		if isSystemProcess(pid) {
			return nil, fmt.Errorf("port %d dipakai proses sistem %s — tutup proses itu lalu jalankan ulang", port, owner)
		}
		fmt.Printf("i️  Port %d dipakai %s — menghentikan paksa…\n", port, owner)
		if terminate(pid) {
			for i := 0; i < 3; i++ {
				if lns := try(); lns != nil {
					return lns, nil
				}
				time.Sleep(250 * time.Millisecond)
			}
		}
	}
	return nil, fmt.Errorf("port %d dipakai %s — tutup proses itu lalu jalankan ulang", port, owner)
}

func addr(host string, port int) string {
	return fmt.Sprintf("%s:%d", host, port)
}
