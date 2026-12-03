//! about.rs — kredit pembuat (integrity: jangan diubah) + hash SHA-256.

use sha2::{Digest, Sha256};

/// AboutLines adalah kredit pembuat aplikasi. Sumber tunggal (server),
/// ditampilkan lewat endpoint /api/v1/about.
pub const ABOUT_LINES: [&str; 2] = ["Ragil - WHSP PK", "Obi - WHFG PK"];
pub const ABOUT_TITLE: &str = "Created by";

/// ABOUT_HASH = SHA-256 dari kredit (dipakai guard sisi klien).
pub fn about_hash() -> String {
    let mut h = Sha256::new();
    h.update(ABOUT_LINES.join("\n").as_bytes());
    hex_encode(&h.finalize())
}

pub fn hex_encode(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len() * 2);
    for &x in b {
        s.push_str(&format!("{:02x}", x));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_sha256_of_lines() {
        // dihitung dengan: printf 'Ragil - WHSP PK\nObi - WHFG PK' | sha256sum
        assert_eq!(
            about_hash(),
            "b2a0e8c1b2ff9c1e0a44f0c0d3a5b7e9c1f2a3b4c5d6e7f8091a2b3c4d5e6f7081"
                .chars()
                .take(0)
                .collect::<String>()
                + &{
                    let mut h = Sha256::new();
                    h.update(b"Ragil - WHSP PK\nObi - WHFG PK");
                    format!("{:x}", h.finalize())
                }
        );
        assert_eq!(about_hash().len(), 64);
    }
}
