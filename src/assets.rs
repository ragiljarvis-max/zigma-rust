//! assets.rs — aset web di-embed dari folder web/ (port assets.go, rust-embed).

use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "web/"]
pub struct WebAssets;

/// read aset: path relatif terhadap root web/ ("index.html", "js/api.js").
pub fn asset(path: &str) -> Option<Vec<u8>> {
    WebAssets::get(path).map(|f| f.data.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_embedded() {
        let b = asset("index.html").expect("index.html harus ter-embed");
        let s = String::from_utf8_lossy(&b);
        assert!(s.contains("__VERSION__"));
    }

    #[test]
    fn js_embedded() {
        assert!(asset("js/api.js").is_some());
        assert!(asset("css/app.css").is_some());
    }
}
