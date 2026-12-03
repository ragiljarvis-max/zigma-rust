//! importer.rs — layout kolom Excel/CSV (port importer/layout.go).
//! FASE 1: hanya metadata layout (dipakai /api/v1/layout). Parser file
//! Excel/CSV diport lengkap pada FASE 2.

/// Layout: nama + daftar kolom berurutan (header wajib sama persis).
pub struct Layout {
    pub name: &'static str,
    pub columns: &'static [&'static str],
}

/// LayoutV1: 32 kolom, urutan wajib (port importer.LayoutV1).
pub const LAYOUT_V1: Layout = Layout {
    name: "v1",
    columns: &[
        "Io Id",
        "Nama Unit",
        "Nama Cell",
        "Io Value",
        "Sub Io Id",
        "At Id",
        "Item Code",
        "Item Name",
        "Tag No",
        "M",
        "T",
        "Ukuran",
        "Lot Number",
        "Saldo Awal",
        "Receipt Hasil Produksi",
        "Inter Org In",
        "Inter Org Out",
        "Issuing",
        "Hasil Produksi",
        "Koreksi Hasil Produksi",
        "Pemakaian Produksi",
        "Koreksi Pemakaian Produksi",
        "Transfer Hasil Produksi",
        "Bpb",
        "Bpr",
        "Adjustment",
        "Spb",
        "Tac In",
        "Tac Out",
        "Ship Confirm",
        "Other",
        "Saldo Akhir",
    ],
};

/// normalize: kecilkan huruf + rapikan spasi (port importer.normalize).
pub fn normalize(s: &str) -> String {
    s.split_whitespace()
        .map(|w| w.to_lowercase())
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_v1_has_32_columns() {
        assert_eq!(LAYOUT_V1.columns.len(), 32);
        assert_eq!(LAYOUT_V1.name, "v1");
        assert_eq!(LAYOUT_V1.columns[0], "Io Id");
        assert_eq!(LAYOUT_V1.columns[31], "Saldo Akhir");
    }

    #[test]
    fn normalize_collapses_whitespace() {
        assert_eq!(normalize("  Item   Name "), "item name");
    }
}
