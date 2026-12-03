package main

import "bytes"

// escp2.go — pembungkus RAW untuk printer dot-matrix Epson LQ-2190.
//
// Jalur cetak RAW mengirim teks apa adanya ke printer, jadi teks 10 cpi akan
// tercetak penuh selebar kertas. Owner meminta huruf jalur cetak diperkecil
// 50%: satu-satunya cara di ESC/P2 adalah mode condensed (SI, 0x0F) yang
// memampatkan lebar karakter menjadi ±50% pada pitch yang sama. DC2 (0x12)
// mengembalikan ke pitch normal.
//
// Yang diubah hanya byte yang dikirim ke printer. Pratinjau layar, TXT
// unduhan, XLSX, dan PDF tidak menyentuh fungsi ini.
const (
	escSI  = 0x0F // condensed on  (lebar karakter ±50%)
	escDC2 = 0x12 // condensed off (kembali ke pitch normal)
)

// escp2Condensed membungkus teks menjadi aliran ESC/P2 condensed.
// Baris kosong tetap dikirim; CRLF dinormalkan supaya umpan baris konsisten
// di printer dot-matrix.
func escp2Condensed(text string) []byte {
	var buf bytes.Buffer
	buf.WriteByte(escSI)
	for i := 0; i < len(text); i++ {
		c := text[i]
		switch c {
		case '\r':
			continue
		case '\n':
			buf.WriteString("\r\n")
		default:
			buf.WriteByte(c)
		}
	}
	buf.WriteByte(escDC2)
	// umpan kertas agar baris terakhir tidak tertahan di buffer printer
	buf.WriteString("\r\n\x0C")
	return buf.Bytes()
}
