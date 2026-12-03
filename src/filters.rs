//! filters.rs — filter multi-baris untuk Eksplorasi Data (port filters.go).
//! Baris filter dikirim berulang sebagai ?f=kolom|mode|nilai; semua baris AND.

use crate::calc::RowResult;

pub struct FilterCol {
    pub id: &'static str,
    pub label: &'static str,
    pub num: bool,
}

/// filterCols: kolom yang bisa difilter. num=true → mode angka.
pub const FILTER_COLS: [FilterCol; 12] = [
    FilterCol { id: "source_row", label: "Src", num: true },
    FilterCol { id: "cell", label: "Cell", num: false },
    FilterCol { id: "item_name", label: "Item Name", num: false },
    FilterCol { id: "brand", label: "M", num: false },
    FilterCol { id: "lot", label: "Lot", num: false },
    FilterCol { id: "size", label: "Ukuran", num: false },
    FilterCol { id: "saldo_awal", label: "S.Awal", num: true },
    FilterCol { id: "hasil_produksi", label: "HP", num: true },
    FilterCol { id: "spb", label: "Spb", num: true },
    FilterCol { id: "tac_in", label: "T.in", num: true },
    FilterCol { id: "tac_out", label: "T.Out", num: true },
    FilterCol { id: "saldo_akhir", label: "S.Akhir", num: true },
    // total_pallet ditambah belakangan (lihat known_filter_col)
];

#[derive(Clone, Debug)]
pub struct FilterRule {
    pub col: String,
    pub mode: String,
    pub val: String,
}

pub fn known_filter_col(col: &str) -> bool {
    FILTER_COLS.iter().any(|c| c.id == col) || col == "total_pallet"
}

pub fn filter_col_is_num(col: &str) -> bool {
    if col == "total_pallet" {
        return true;
    }
    FILTER_COLS.iter().find(|c| c.id == col).map(|c| c.num).unwrap_or(false)
}

/// known_filter_mode: mode teks & angka (alias Indonesia diterima juga).
pub fn known_filter_mode(mode: &str, col: &str) -> bool {
    let text = ["contains", "mengandung", "eq", "sama", "starts", "diawali", "ends", "diakhiri", "filled", "ada", "empty", "kosong"];
    let num = ["eq", "gt", "gte", "lt", "lte", "filled", "ada", "empty", "kosong"];
    if filter_col_is_num(col) {
        num.contains(&mode)
    } else {
        text.contains(&mode)
    }
}

/// parse_filter_rules: "f" berulang → daftar aturan; baris tak lengkap/tak dikenal dilewati.
pub fn parse_filter_rules(vals: &[String]) -> Vec<FilterRule> {
    let mut out = Vec::new();
    for raw in vals {
        let parts: Vec<&str> = raw.splitn(3, '|').collect();
        if parts.len() < 2 {
            continue;
        }
        let col = parts[0].trim().to_string();
        let mode = parts[1].trim().to_lowercase();
        let val = parts.get(2).map(|s| s.trim().to_string()).unwrap_or_default();
        if col.is_empty() || !known_filter_col(&col) || !known_filter_mode(&mode, &col) {
            continue;
        }
        out.push(FilterRule { col, mode, val });
    }
    out
}

/// filter_value_of: nilai kolom sebagai teks + angka (NaN = bukan angka).
pub fn filter_value_of(r: &RowResult, col: &str) -> (String, f64) {
    let i = &r.input;
    match col {
        "source_row" => (i.source_row.to_string(), i.source_row as f64),
        "cell" => (i.cell.clone(), f64::NAN),
        "item_name" => (i.item_name.clone(), f64::NAN),
        "brand" => (r.brand_code.clone(), f64::NAN),
        "lot" => (i.lot.clone(), f64::NAN),
        "size" => (r.size_key.clone(), f64::NAN),
        "saldo_awal" => (i.saldo_awal.to_string(), i.saldo_awal as f64),
        "hasil_produksi" => (i.receipt_hp.to_string(), i.receipt_hp as f64),
        "spb" => (i.spb.to_string(), i.spb as f64),
        "tac_in" => (i.tac_in.to_string(), i.tac_in as f64),
        "tac_out" => (i.tac_out.to_string(), i.tac_out as f64),
        "saldo_akhir" => (r.saldo_calc.to_string(), r.saldo_calc as f64),
        "total_pallet" => (r.total_p.to_string(), r.total_p as f64),
        _ => (String::new(), f64::NAN),
    }
}

pub fn match_filter_rule(r: &RowResult, f: &FilterRule) -> bool {
    let (text, num) = filter_value_of(r, &f.col);
    if filter_col_is_num(&f.col) {
        match f.mode.as_str() {
            "filled" | "ada" => return !num.is_nan() && num != 0.0,
            "empty" | "kosong" => return num.is_nan() || num == 0.0,
            _ => {}
        }
        let want: f64 = match f.val.replace(',', ".").parse() {
            Ok(v) => v,
            Err(_) => return false,
        };
        match f.mode.as_str() {
            "eq" => num == want,
            "gt" => num > want,
            "gte" => num >= want,
            "lt" => num < want,
            "lte" => num <= want,
            _ => false,
        }
    } else {
        let hay = text.trim().to_lowercase();
        match f.mode.as_str() {
            "filled" | "ada" => return hay != "",
            "empty" | "kosong" => return hay == "",
            _ => {}
        }
        let val = f.val.to_lowercase();
        match f.mode.as_str() {
            "contains" | "mengandung" => {
                if val.is_empty() {
                    return true;
                }
                val.split_whitespace().all(|tok| hay.contains(tok))
            }
            "eq" | "sama" => hay == val,
            "starts" | "diawali" => !val.is_empty() && hay.starts_with(&val),
            "ends" | "diakhiri" => !val.is_empty() && hay.ends_with(&val),
            _ => false,
        }
    }
}

/// apply_filters: semua aturan AND.
pub fn apply_filters(rows: &[RowResult], rules: &[FilterRule]) -> Vec<RowResult> {
    if rules.is_empty() {
        return rows.to_vec();
    }
    rows.iter()
        .filter(|r| rules.iter().all(|f| match_filter_rule(r, f)))
        .cloned()
        .collect()
}

/// apply_filters_any: satu baris lolos bila MINIMAL satu aturan cocok (OR).
pub fn apply_filters_any(rows: &[RowResult], rules: &[FilterRule]) -> Vec<RowResult> {
    if rules.is_empty() {
        return rows.to_vec();
    }
    rows.iter()
        .filter(|r| rules.iter().any(|f| match_filter_rule(r, f)))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::calc::{RowInput, RowResult};

    fn row() -> RowResult {
        RowResult {
            input: RowInput { source_row: 2, cell: "C1".into(), item_name: "K ALPHA 30X30".into(), saldo_awal: 10, receipt_hp: 5, saldo_akhir: 15, ..Default::default() },
            size_key: "30X30".into(),
            saldo_calc: 15,
            total_p: 1,
            brand_code: "A".into(),
            ..Default::default()
        }
    }

    #[test]
    fn parse_rules_skips_invalid() {
        let vals = vec![
            "cell|contains|c1".to_string(),
            "bad|eq|x".to_string(),
            "saldo_awal|gte|10".to_string(),
            "onlyone".to_string(),
        ];
        let rules = parse_filter_rules(&vals);
        assert_eq!(rules.len(), 2);
        assert_eq!(rules[0].col, "cell");
        assert_eq!(rules[1].mode, "gte");
    }

    #[test]
    fn text_modes() {
        let r = row();
        let f = FilterRule { col: "item_name".into(), mode: "contains".into(), val: "alpha 30x30".into() };
        assert!(match_filter_rule(&r, &f));
        let f = FilterRule { col: "cell".into(), mode: "eq".into(), val: "c1".into() };
        assert!(match_filter_rule(&r, &f));
        let f = FilterRule { col: "cell".into(), mode: "starts".into(), val: "c".into() };
        assert!(match_filter_rule(&r, &f));
        let f = FilterRule { col: "lot".into(), mode: "empty".into(), val: "".into() };
        assert!(match_filter_rule(&r, &f));
    }

    #[test]
    fn num_modes() {
        let r = row();
        let f = FilterRule { col: "saldo_awal".into(), mode: "gte".into(), val: "10,0".into() };
        assert!(match_filter_rule(&r, &f));
        let f = FilterRule { col: "saldo_awal".into(), mode: "lt".into(), val: "10".into() };
        assert!(!match_filter_rule(&r, &f));
        let f = FilterRule { col: "saldo_akhir".into(), mode: "filled".into(), val: "".into() };
        assert!(match_filter_rule(&r, &f));
    }

    #[test]
    fn and_or() {
        let rows = vec![row(), row()];
        let rules = vec![FilterRule { col: "cell".into(), mode: "eq".into(), val: "C1".into() }];
        assert_eq!(apply_filters(&rows, &rules).len(), 2);
        let rules2 = vec![
            FilterRule { col: "cell".into(), mode: "eq".into(), val: "C1".into() },
            FilterRule { col: "cell".into(), mode: "eq".into(), val: "C9".into() },
        ];
        assert_eq!(apply_filters(&rows, &rules2).len(), 0);
        assert_eq!(apply_filters_any(&rows, &rules2).len(), 2);
    }
}
