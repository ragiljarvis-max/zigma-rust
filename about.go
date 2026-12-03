package main

import (
	"crypto/sha256"
	"encoding/hex"
	"strings"
)

// AboutLines adalah kredit pembuat aplikasi. Bersifat integrity: tidak boleh
// dihapus atau diubah. Nilai ini menjadi sumber tunggal (server) dan
// ditampilkan lewat endpoint /api/v1/about.
var AboutLines = []string{
	"Ragil - WHSP PK",
	"Obi - WHFG PK",
}

const AboutTitle = "Created by"

// AboutHash = SHA-256 dari kredit (dipakai guard sisi klien).
var AboutHash = func() string {
	sum := sha256.Sum256([]byte(strings.Join(AboutLines, "\n")))
	return hex.EncodeToString(sum[:])
}()
