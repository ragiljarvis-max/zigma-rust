//! print.rs — deteksi & cetak printer (port print_unix.go / print_windows.go).
//! FASE 1: stub. Enumerasi printer + pencetakan nyata diport pada FASE 4.

/// default_printer: nama printer default OS; None bila tak ada/tak didukung.
pub fn default_printer() -> Option<String> {
    None
}

/// list_printers: daftar nama printer terpasang (FASE 4 nyata).
pub fn list_printers() -> anyhow::Result<Vec<String>> {
    Ok(Vec::new())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stubs_are_empty() {
        assert!(list_printers().unwrap().is_empty());
        assert!(default_printer().is_none());
    }
}
