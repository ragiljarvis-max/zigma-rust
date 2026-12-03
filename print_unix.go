//go:build !windows

// print_unix.go — print native Linux/macOS: daftar printer via CUPS (lpstat),
// cetak RAW via lp dengan media kertas + portrait.

package main

import (
	"bytes"
	"os/exec"
	"strings"
)

// cupMedia: kertas → nama media CUPS.
func cupMedia(paper string) string {
	switch paper {
	case "letter85":
		return "Letter"
	case "a4":
		return "A4"
	default:
		return "Custom.8x11in"
	}
}

func listPrinters() ([]string, error) {
	out, err := exec.Command("lpstat", "-a").Output()
	if err != nil {
		// CUPS tak terpasang / tak ada printer.
		return nil, err
	}
	var names []string
	for _, line := range strings.Split(string(out), "\n") {
		f := strings.Fields(line)
		if len(f) == 0 {
			continue
		}
		names = append(names, f[0])
	}
	return names, nil
}

func defaultPrinter() string {
	out, err := exec.Command("lpstat", "-d").Output()
	if err != nil {
		return ""
	}
	for _, line := range strings.Split(string(out), "\n") {
		if i := strings.Index(line, ":"); i >= 0 {
			return strings.TrimSpace(line[i+1:])
		}
	}
	return ""
}

// rawPrint: lp -d <printer> -o portrait -o media=... membaca teks dari stdin.
func rawPrint(printer string, data []byte, paper string) error {
	cmd := exec.Command("lp", "-d", printer, "-o", "portrait", "-o", "media="+cupMedia(paper), "-")
	cmd.Stdin = bytes.NewReader(data)
	return cmd.Run()
}
