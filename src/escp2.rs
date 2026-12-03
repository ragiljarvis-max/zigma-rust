//! escp2.rs — pembungkus RAW untuk printer dot-matrix Epson LQ-2190 (port escp2.go).
//!
//! Jalur cetak RAW mengirim teks apa adanya ke printer, jadi teks 10 cpi akan
//! tercetak penuh selebar kertas. Huruf jalur cetak diperkecil 50% lewat mode
//! condensed (SI, 0x0F); DC2 (0x12) mengembalikan pitch normal.
//!
//! Yang diubah hanya byte yang dikirim ke printer. Pratinjau layar, TXT
//! unduhan, XLSX, dan PDF tidak menyentuh fungsi ini.

pub const ESC_SI: u8 = 0x0F; // condensed on  (lebar karakter ±50%)
pub const ESC_DC2: u8 = 0x12; // condensed off (kembali ke pitch normal)

/// escp2_condensed membungkus teks menjadi aliran ESC/P2 condensed.
/// Baris kosong tetap dikirim; CRLF dinormalkan supaya umpan baris konsisten
/// di printer dot-matrix.
pub fn escp2_condensed(text: &str) -> Vec<u8> {
    let mut buf: Vec<u8> = Vec::with_capacity(text.len() + 4);
    buf.push(ESC_SI);
    for &c in text.as_bytes() {
        match c {
            b'\r' => continue,
            b'\n' => buf.extend_from_slice(b"\r\n"),
            _ => buf.push(c),
        }
    }
    buf.push(ESC_DC2);
    // umpan kertas agar baris terakhir tidak tertahan di buffer printer
    buf.extend_from_slice(b"\r\n\x0C");
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_with_condensed_mode() {
        let out = escp2_condensed("A\nB");
        assert!(out.len() >= 6);
        assert_eq!(out[0], ESC_SI);
        assert!(out.contains(&ESC_DC2));
        assert!(out.windows(4).any(|w| w == b"A\r\nB"));
        assert!(!out.windows(2).any(|w| w == b"\r\r"));
    }

    #[test]
    fn keeps_plain_text_untouched() {
        let out = escp2_condensed("KOLOM 1 2 3");
        assert!(out.windows(11).any(|w| w == b"KOLOM 1 2 3"));
    }

    #[test]
    fn ends_with_form_feed() {
        let out = escp2_condensed("X");
        assert_eq!(out.last(), Some(&0x0C));
    }
}
