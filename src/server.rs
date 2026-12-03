//! server.rs — router axum: rute API 1:1 dengan Go + SPA handler untuk web/.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use serde::Serialize;
use serde_json::{json, Value};

use crate::idletrack::IdleTracker;
use crate::store::Store;
use crate::{about, assets, version};

pub const DEFAULT_PORT: u16 = 40111;
pub const PORT_MIN: u16 = 10000;
pub const PORT_MAX: u16 = 65535;

#[derive(Clone)]
pub struct AppState {
    pub st: Arc<Store>,
    pub token: String,
    pub port: u16,
    pub paths: crate::paths::Paths,
    pub idle: IdleTracker,
}

pub fn write_json(status: StatusCode, v: Value) -> Response {
    let mut hm = HeaderMap::new();
    hm.insert(header::CONTENT_TYPE, HeaderValue::from_static("application/json; charset=utf-8"));
    hm.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    (status, hm, Json(v)).into_response()
}

pub fn err_json(status: StatusCode, msg: &str) -> Response {
    write_json(status, json!({"error": msg}))
}

/// scope_all: ?scope=all → abaikan seleksi cell tersimpan.
pub fn scope_all(q: Option<&[(String, String)]>) -> bool {
    q.map(|q| crate::filters::q_get(q, "scope").map(|v| v.eq_ignore_ascii_case("all")).unwrap_or(false))
        .unwrap_or(false)
}

/// selection_of: seleksi cell tersimpan arsip (port selectionOf).
pub fn selection_of(ar: &crate::store::Archive) -> Vec<String> {
    if ar.cell_selection.is_empty() {
        return Vec::new();
    }
    serde_json::from_str(&ar.cell_selection).unwrap_or_default()
}

impl AppState {
    /// computed_rows_sel: baris hasil perhitungan arsip (port computedRowsSel).
    /// ignore_selection=true melewati seleksi cell tersimpan (?scope=all).
    /// Arsip yang tidak ada bukan error: hasilnya kosong.
    pub fn computed_rows_sel(&self, id: i64, ignore_selection: bool) -> anyhow::Result<Vec<crate::calc::RowResult>> {
        let ar = match self.st.archive(id) {
            Ok(a) => a,
            Err(_) => return Ok(Vec::new()),
        };
        let raw = self.st.rows(id)?;
        let params = self.st.params_for(id).unwrap_or_default();
        let selected: Vec<String> = if ignore_selection { Vec::new() } else { selection_of(&ar) };
        let included = |cell: &str| selected.is_empty() || selected.iter().any(|s| s == cell);
        let inputs: Vec<crate::importer::Row> = raw
            .iter()
            .map(|r| r.to_importer_row())
            .filter(|r| included(&r.cell))
            .collect();
        let inputs = crate::importer::to_inputs(&inputs);
        Ok(crate::calc::compute(&inputs, &params))
    }

    /// computed_rows: baris hasil perhitungan (pakai seleksi tersimpan).
    pub fn computed_rows(&self, id: i64) -> anyhow::Result<Vec<crate::calc::RowResult>> {
        self.computed_rows_sel(id, false)
    }
}

/// serve_summary: susun respons ringkasan arsip (port serveSummary di handlers.go).
/// q = Some(query) berarti terapkan filter baris + what-if.
pub fn serve_summary(s: &AppState, id: i64, q: Option<&[(String, String)]>) -> Response {
    let scope = scope_all(q);
    let computed = match s.computed_rows_sel(id, scope) {
        Ok(c) => c,
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };
    let computed = match q {
        Some(q) => crate::filters::filter_rows_q(&computed, q),
        None => computed,
    };
    let (scope_cells, scoped) = summary_scope(s, id, q);
    let mut params = s.st.params_for(id).unwrap_or_default();
    params = params.scope_cells(&scope_cells);
    let mut summary = crate::calc::compute_summary(&computed, &params.flatten_cell_profiles());
    let mut whatif = false;
    if let Some(q) = q {
        if let Some(v) = crate::filters::q_get(q, "avg_hp_mult") {
            if let Ok(m) = v.parse::<f64>() {
                if m > 0.0 {
                    summary.avg_hp *= m;
                    whatif = true;
                }
            }
        }
        if let Some(v) = crate::filters::q_get(q, "pickup_mult") {
            if let Ok(m) = v.parse::<f64>() {
                if m >= 0.0 {
                    summary.avg_pickup *= m;
                    whatif = true;
                }
            }
        }
    }
    if whatif {
        summary.net = summary.avg_hp - summary.avg_pickup;
        summary.days = if summary.avg_hp > 0.0 { summary.available / summary.avg_hp } else { 0.0 };
    }
    let ar = s.st.archive(id).ok();
    // daftar mismatch teratas (maks 8) untuk kartu kualitas data.
    let mismatches: Vec<Value> = computed
        .iter()
        .filter(|c| c.mismatch)
        .take(8)
        .map(|c| {
            json!({
                "source_row": c.input.source_row, "cell": c.input.cell, "item_name": c.input.item_name,
                "lot": c.input.lot, "size": c.size_key, "saldo_file": c.input.saldo_akhir,
                "saldo_calc": c.saldo_calc, "delta": c.saldo_calc - c.input.saldo_akhir,
            })
        })
        .collect();
    let mismatch_pct = if computed.is_empty() { 0.0 } else { summary.mismatch as f64 / computed.len() as f64 * 100.0 };
    write_json(
        StatusCode::OK,
        json!({
            "archive": ar,
            "params": params,
            "summary": summary,
            "row_count": computed.len(),
            "whatif": whatif,
            "mismatches": mismatches,
            "mismatch_pct": mismatch_pct,
            "capacity_scoped": scoped,
            "capacity_known": summary.capacity_known,
        }),
    )
}

/// summary_scope: cell untuk lingkup kapasitas (port summaryScope). Kembalikan
/// (cell, benar-benar dibatasi).
fn summary_scope(s: &AppState, id: i64, q: Option<&[(String, String)]>) -> (Vec<String>, bool) {
    let qcells = q.map(|q| crate::filters::cells_from_q(q)).unwrap_or_default();
    if !qcells.is_empty() {
        return (qcells, true);
    }
    if !scope_all(q) {
        if let Ok(ar) = s.st.archive(id) {
            let sel = selection_of(&ar);
            if !sel.is_empty() {
                return (sel, true);
            }
        }
    }
    let cells = s.st.cells(id).unwrap_or_default();
    (cells, false)
}

/// Router lengkap — paritas 1:1 dengan `app.register` di handlers.go.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/archives", get(handlers::list_archives).post(handlers::import_file))
        .route("/import", post(handlers::import_file))
        .route("/inspect", post(handlers::inspect_file))
        .route("/archives/{id}", get(handlers::get_archive).patch(handlers::patch_archive).delete(handlers::soft_delete))
        .route("/archives/{id}/rows", get(handlers::rows))
        .route("/archives/{id}/before", get(handlers::before_rows))
        .route("/archives/{id}/summary", get(handlers::summary))
        .route("/archives/{id}/cells", get(handlers::cells).put(handlers::set_cells))
        .route("/archives/{id}/lock", post(handlers::lock_true))
        .route("/archives/{id}/unlock", post(handlers::lock_false))
        .route("/archives/{id}/duplicate", post(handlers::duplicate))
        .route("/archives/{id}/restore", post(handlers::restore))
        .route("/archives/{id}/hard-delete", post(handlers::hard_delete))
        .route("/archives/{id}/backup.zgb", get(handlers::download_zgb))
        .route("/restore", post(handlers::restore_upload))
        .route("/backups", get(handlers::list_backups).post(handlers::create_backup))
        .route("/export.xlsx", get(handlers::export_xlsx))
        .route("/export.zip", get(handlers::export_folder_zip))
        .route("/export.csv", get(handlers::export_csv))
        .route("/export.chart.xlsx", get(handlers::chart_xlsx))
        .route("/explore/export.xlsx", get(handlers::export_xlsx))
        .route("/report.txt", get(handlers_report::report_text))
        .route("/report.xlsx", get(handlers_report::report_xlsx))
        .route("/report.plain.xlsx", get(handlers_report::report_plain_xlsx))
        .route("/report.pdf", get(handlers_report::report_pdf))
        .route("/report.test.txt", get(handlers_report::report_test_text))
        .route("/printers", get(handlers_report::printers))
        .route("/report/print", post(handlers_report::report_print))
        .route("/report/test-print", post(handlers_report::report_test_print))
        .route("/archives/{id}/params", get(handlers::get_params).put(handlers::put_params))
        .route("/archives/{id}/prefs", get(handlers::get_prefs).put(handlers::put_prefs))
        .route("/archives/{id}/formulas", get(handlers::formulas))
        .route("/param-profiles", get(handlers::list_profiles).post(handlers::create_profile))
        .route("/param-profiles/{id}", patch(handlers::update_profile).delete(handlers::delete_profile))
        .route("/param-profiles/{id}/clone", post(handlers::clone_profile))
        .route("/rng/destroy-all", post(handlers::destroy_all_rng))
        .route("/about", get(handlers::about))
        .route("/layout", get(handlers::layout))
        .route("/audit", get(handlers::audit))
        .route("/series", get(handlers::series))
        .with_state(state.clone());

    let mut r = Router::new()
        .route("/healthz", get(healthz))
        .route("/api/v1/state", get(api_state))
        .nest("/api/v1", api)
        .with_state(state.clone())
        .fallback(spa);

    r = r.layer(axum::middleware::from_fn_with_state(state.idle.clone(), crate::idletrack::IdleTracker::middleware));
    r
}

async fn healthz(State(s): State<AppState>) -> Response {
    write_json(
        StatusCode::OK,
        json!({
            "app": version::APP_NAME,
            "version": version::APP_VERSION,
            "pid": crate::portinfo::pid(),
            "token": s.token,
        }),
    )
}

async fn api_state(State(s): State<AppState>) -> Response {
    let count = s.st.stored_rng_count().unwrap_or(0);
    write_json(
        StatusCode::OK,
        json!({
            "app": version::APP_NAME,
            "version": version::APP_VERSION,
            "build": version::build_stamp(),
            "port": s.port,
            "data_dir": s.paths.data_dir.to_string_lossy(),
            "has_data": s.st.has_data(),
            "rng_count": count,
            "server_ms": chrono::Utc::now().to_rfc3339(),
            "idle": s.idle.info(),
        }),
    )
}

/// SPA handler: sajikan aset ter-embed; fallback ke index.html (hash router).
/// index.html memuat __VERSION__ yang diganti dengan versi aplikasi.
async fn spa(req: axum::extract::Request) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    if method != Method::GET && method != Method::HEAD {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    let clean = path.trim_start_matches('/');
    let clean = if clean.is_empty() { "index.html" } else { clean };
    // cegah path traversal
    if clean.contains("..") {
        return (StatusCode::NOT_FOUND, "not found").into_response();
    }
    if let Some(data) = assets::asset(clean) {
        let mime = mime_for(clean);
        let mut hm = HeaderMap::new();
        hm.insert(header::CONTENT_TYPE, HeaderValue::from_str(mime).unwrap_or(HeaderValue::from_static("application/octet-stream")));
        hm.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        let mut body = data.to_vec();
        if clean == "index.html" {
            body = String::from_utf8_lossy(&body).replace("__VERSION__", version::APP_VERSION).into_bytes();
        }
        return (hm, Body::from(body)).into_response();
    }
    // fallback index.html
    if let Some(data) = assets::asset("index.html") {
        let mut hm = HeaderMap::new();
        hm.insert(header::CONTENT_TYPE, HeaderValue::from_static("text/html; charset=utf-8"));
        hm.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
        let body = String::from_utf8_lossy(&data).replace("__VERSION__", version::APP_VERSION).into_bytes();
        return (hm, Body::from(body)).into_response();
    }
    (StatusCode::INTERNAL_SERVER_ERROR, "index.html tidak ditemukan").into_response()
}

pub fn mime_for(path: &str) -> &'static str {
    match path.rsplit('.').next() {
        Some("html") => "text/html; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("js") | Some("mjs") => "text/javascript; charset=utf-8",
        Some("json") => "application/json; charset=utf-8",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("ico") => "image/x-icon",
        Some("woff") => "font/woff",
        Some("woff2") => "font/woff2",
        Some("ttf") => "font/ttf",
        Some("webp") => "image/webp",
        Some("txt") => "text/plain; charset=utf-8",
        Some("map") => "application/json; charset=utf-8",
        _ => "application/octet-stream",
    }
}

// Handler stub sementara FASE 1 — akan dilengkapi FASE 2-4.
pub mod handlers {
    use super::*;

    // ── FASE 2: handler nyata untuk import/inspect/arsip/rows/cells/zgb ──

    /// Ambil file multipart (field "file") + field teks lain. Kembalikan
    /// (nama file, isi file, map field teks).
    async fn read_upload(mut mp: axum::extract::Multipart) -> Result<(String, Vec<u8>, std::collections::HashMap<String, String>), Response> {
        let mut fields: std::collections::HashMap<String, String> = Default::default();
        let mut file_name = String::new();
        let mut file_bytes: Vec<u8> = Vec::new();
        let mut has_file = false;
        while let Ok(Some(field)) = mp.next_field().await {
            let name = field.name().unwrap_or("").to_string();
            if name == "file" {
                file_name = field.file_name().unwrap_or("upload").to_string();
                match field.bytes().await {
                    Ok(b) => file_bytes = b.to_vec(),
                    Err(_) => return Err(err_json(StatusCode::BAD_REQUEST, "gagal membaca file")),
                }
                has_file = true;
            } else {
                if let Ok(v) = field.text().await {
                    fields.insert(name, v.trim().to_string());
                }
            }
        }
        if !has_file {
            return Err(err_json(StatusCode::BAD_REQUEST, "file belum dipilih"));
        }
        Ok((file_name, file_bytes, fields))
    }

    /// import_file: POST /api/v1/import — baca file, hitung, simpan arsip.
    pub async fn import_file(State(s): State<AppState>, mp: axum::extract::Multipart) -> Response {
        let (file_name, bytes, fields) = match read_upload(mp).await {
            Ok(v) => v,
            Err(resp) => return resp,
        };
        let period_start = fields.get("period_start").cloned().unwrap_or_default();
        let period_end = fields.get("period_end").cloned().unwrap_or_default();
        if period_start.is_empty() || period_end.is_empty() {
            return err_json(StatusCode::BAD_REQUEST, "PERIOD_REQUIRED: periode wajib diisi");
        }
        let days = match crate::calc::period_days(&period_start, &period_end) {
            Ok(d) => d,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &format!("PERIOD_INVALID: {e}")),
        };
        let wb = match crate::importer::import_bytes(&file_name, &bytes) {
            Ok(w) => w,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        // Parameter: field form "params" (JSON) bila ada, else profil default.
        let (params, prof_id, prof_name) = match fields.get("params") {
            Some(raw) if !raw.trim().is_empty() => match serde_json::from_str::<crate::calc::Params>(raw) {
                Ok(p) => {
                    let pid = fields.get("profile_id").and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
                    (p, pid, String::new())
                }
                Err(_) => match s.st.default_profile_params() {
                    Ok(p) => (p, 0i64, String::new()),
                    Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
                },
            },
            _ => match s.st.default_profile_params() {
                Ok(p) => (p, 0i64, String::new()),
                Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
            },
        };
        let mut params = params;
        params.days = days;
        crate::calc::normalize_cell_totals(&mut params);
        if let Err(e) = crate::calc::validate_cell_size_rows(&params) {
            return err_json(StatusCode::BAD_REQUEST, &e.to_string());
        }
        let inputs = crate::importer::to_inputs(&wb.rows);
        let computed = crate::calc::compute(&inputs, &params);
        let name = {
            let n = fields.get("name").cloned().unwrap_or_default();
            if n.trim().is_empty() {
                std::path::Path::new(&file_name)
                    .file_stem()
                    .map(|x| x.to_string_lossy().to_string())
                    .unwrap_or_else(|| file_name.clone())
            } else {
                n.trim().to_string()
            }
        };
        let id = match s.st.create_archive(&wb.file, &wb.sheet, &wb.layout, &name, &period_start, &period_end, &params, &computed, "") {
            Ok(id) => id,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        if let Err(e) = s.st.save_params_for(id, &params, prof_id, &prof_name, "") {
            eprintln!("peringatan: simpan parameter arsip {id}: {e}");
        }
        let _ = s.st.audit("archive", &id.to_string(), "import", "", &file_name, "operator");
        serve_summary(&s, id, None)
    }

    /// inspect_file: POST /api/v1/inspect — baca file TANPA menulis DB.
    pub async fn inspect_file(State(_s): State<AppState>, mp: axum::extract::Multipart) -> Response {
        let (file_name, bytes, _fields) = match read_upload(mp).await {
            Ok(v) => v,
            Err(resp) => return resp,
        };
        let wb = match crate::importer::import_bytes(&file_name, &bytes) {
            Ok(w) => w,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let info = crate::importer::inspect(&wb);
        write_json(StatusCode::OK, serde_json::to_value(&info).unwrap_or(json!({})))
    }

    /// list_archives: GET /api/v1/archives?trash=1
    pub async fn list_archives(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let include_trash = crate::filters::q_get(&q, "trash").map(|v| v == "1").unwrap_or(false);
        match s.st.list_archives(include_trash) {
            Ok(list) => write_json(StatusCode::OK, json!({ "archives": list, "has_data": s.st.has_data() })),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// get_archive: GET /api/v1/archives/{id}
    pub async fn get_archive(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        match s.st.archive(id) {
            Ok(a) => write_json(StatusCode::OK, serde_json::to_value(&a).unwrap_or(json!({}))),
            Err(e) => {
                if e.to_string().contains("tidak ditemukan") {
                    return err_json(StatusCode::NOT_FOUND, "arsip tidak ditemukan");
                }
                err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string())
            }
        }
    }

    /// rows: GET /api/v1/archives/{id}/rows — baris hasil perhitungan.
    pub async fn rows(State(s): State<AppState>, Path(id): Path<i64>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let computed = match s.computed_rows(id) {
            Ok(c) => c,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let filtered = crate::filters::filter_rows_q(&computed, &q);
        let rows: Vec<Value> = filtered
            .iter()
            .map(|c| {
                json!({
                    "cell": c.input.cell, "item_name": c.input.item_name, "brand": c.brand_code, "lot": c.input.lot,
                    "size": c.size_key, "saldo_awal": c.input.saldo_awal, "hasil_produksi": c.input.receipt_hp,
                    "spb": c.input.spb, "tac_in": c.input.tac_in, "tac_out": c.input.tac_out,
                    "saldo_akhir": c.saldo_calc, "total_pallet": c.total_p, "mismatch": c.mismatch,
                    "source_row": c.input.source_row,
                })
            })
            .collect();
        write_json(StatusCode::OK, json!({ "total": rows.len(), "rows": rows }))
    }

    /// summary: GET /api/v1/archives/{id}/summary — ringkasan arsip.
    pub async fn summary(State(s): State<AppState>, Path(id): Path<i64>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let qb: Vec<(String, String)> = q;
        serve_summary(&s, id, Some(&qb))
    }

    /// before_rows: GET /api/v1/archives/{id}/before — baris mentah 32 kolom.
    pub async fn before_rows(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        match s.st.before_rows(id) {
            Ok(rows) => {
                let out: Vec<Value> = rows
                    .iter()
                    .map(|r| serde_json::to_value(r).unwrap_or(json!({})))
                    .collect();
                write_json(StatusCode::OK, json!({ "total": out.len(), "rows": out, "columns": crate::importer::LAYOUT_V1.columns }))
            }
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// cells: GET /api/v1/archives/{id}/cells — daftar cell unik + seleksi.
    pub async fn cells(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        let list = match s.st.cells(id) {
            Ok(l) => l,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let selection = s.st.archive(id).map(|ar| selection_of(&ar)).unwrap_or_default();
        write_json(StatusCode::OK, json!({ "cells": list, "selection": selection }))
    }

    /// set_cells: PUT /api/v1/archives/{id}/cells — simpan pilihan cell.
    pub async fn set_cells(State(s): State<AppState>, Path(id): Path<i64>, axum::Json(body): axum::Json<Value>) -> Response {
        let ar = match s.st.archive(id) {
            Ok(a) => a,
            Err(_) => return err_json(StatusCode::NOT_FOUND, "arsip tidak ditemukan"),
        };
        if ar.locked == 1 {
            return err_json(StatusCode::FORBIDDEN, "arsip terkunci — buka kunci dulu");
        }
        let cells: Vec<String> = body
            .get("cells")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if let Err(e) = s.st.set_cell_selection(id, &cells) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        let _ = s.st.audit(
            "archive",
            &id.to_string(),
            "cell_selection",
            &ar.cell_selection,
            &serde_json::to_string(&cells).unwrap_or_default(),
            "operator",
        );
        write_json(StatusCode::OK, json!({ "success": true, "cells": cells }))
    }

    /// download_zgb: GET /api/v1/archives/{id}/backup.zgb
    pub async fn download_zgb(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        match s.st.export_zgb(id) {
            Ok(bytes) => {
                let name = s.st.archive(id).map(|a| a.name).unwrap_or_else(|_| "arsip".into());
                let safe: String = name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
                let mut hm = axum::http::HeaderMap::new();
                hm.insert(axum::http::header::CONTENT_TYPE, axum::http::HeaderValue::from_static("application/octet-stream"));
                if let Ok(v) = axum::http::HeaderValue::from_str(&format!("attachment; filename=\"{safe}.zgb\"")) {
                    hm.insert(axum::http::header::CONTENT_DISPOSITION, v);
                }
                (StatusCode::OK, hm, bytes).into_response()
            }
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    // ── FASE 3: handler parameter, preferensi, profil, audit, series ──────

    /// soft_delete: DELETE /api/v1/archives/{id}
    pub async fn soft_delete(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        let ar = match s.st.archive(id) {
            Ok(a) => a,
            Err(_) => return err_json(StatusCode::NOT_FOUND, "arsip tidak ditemukan"),
        };
        if ar.locked == 1 {
            return err_json(StatusCode::FORBIDDEN, "arsip terkunci — buka kunci dulu");
        }
        if let Err(e) = s.st.set_deleted(id, true) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        let _ = s.st.audit("archive", &id.to_string(), "soft_delete", "", "", "operator");
        write_json(StatusCode::OK, json!({"success": true}))
    }

    /// patch_archive: PATCH /api/v1/archives/{id} — ubah nama/induk.
    pub async fn patch_archive(State(s): State<AppState>, Path(id): Path<i64>, axum::Json(body): axum::Json<Value>) -> Response {
        if let Some(name) = body.get("name").and_then(|v| v.as_str()) {
            if let Err(e) = s.st.rename(id, name) {
                return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
            }
        }
        if let Some(pid) = body.get("parent_id") {
            let parent = if pid.is_null() { None } else { pid.as_i64() };
            if let Err(e) = s.st.move_to(id, parent) {
                return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
            }
        }
        let _ = s.st.audit("archive", &id.to_string(), "patch", "", "", "operator");
        write_json(StatusCode::OK, json!({"success": true}))
    }

    /// lock/unlock: POST /api/v1/archives/{id}/lock|unlock
    pub async fn lock_true(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        lock_handler(&s, id, true).await
    }
    pub async fn lock_false(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        lock_handler(&s, id, false).await
    }

    /// duplicate: POST /api/v1/archives/{id}/duplicate
    pub async fn duplicate(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        let new_id = match s.st.duplicate(id) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let _ = s.st.audit("archive", &id.to_string(), "duplicate", "", &new_id.to_string(), "operator");
        write_json(StatusCode::OK, json!({"success": true, "id": new_id}))
    }

    /// restore: POST /api/v1/archives/{id}/restore
    pub async fn restore(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        if let Err(e) = s.st.set_deleted(id, false) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        let _ = s.st.audit("archive", &id.to_string(), "restore", "", "", "operator");
        write_json(StatusCode::OK, json!({"success": true}))
    }

    /// hard_delete: POST /api/v1/archives/{id}/hard-delete
    pub async fn hard_delete(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        if let Err(e) = s.st.hard_delete(id) {
            return err_json(StatusCode::BAD_REQUEST, &e.to_string());
        }
        let _ = s.st.audit("archive", &id.to_string(), "hard_delete", "", "", "operator");
        write_json(StatusCode::OK, json!({"success": true}))
    }

    /// restore_upload: POST /api/v1/restore — pulihkan berkas .zgb.
    pub async fn restore_upload(State(s): State<AppState>, mp: axum::extract::Multipart) -> Response {
        let (_name, bytes, _fields) = match read_upload(mp).await {
            Ok(v) => v,
            Err(resp) => return resp,
        };
        let id = match s.st.restore_zgb(&bytes, None) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let _ = s.st.audit("archive", &id.to_string(), "restore_zgb", "", "", "operator");
        write_json(StatusCode::OK, json!({"success": true, "id": id}))
    }

    /// list_backups: GET /api/v1/backups
    pub async fn list_backups(State(s): State<AppState>) -> Response {
        match s.st.list_backups(&s.paths.backup_dir()) {
            Ok(list) => write_json(StatusCode::OK, json!({"backups": list})),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// create_backup: POST /api/v1/backups
    pub async fn create_backup(State(s): State<AppState>) -> Response {
        let path = match s.st.backup_db(&s.paths.backup_dir()) {
            Ok(p) => p,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let base = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let _ = s.st.audit("db", "global", "backup", "", &base, "operator");
        write_json(StatusCode::OK, json!({"success": true, "file": base}))
    }

    /// get_params: GET /api/v1/archives/{id}/params
    pub async fn get_params(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        if id == 0 {
            return err_json(StatusCode::BAD_REQUEST, "archive wajib");
        }
        let p = match s.st.params_for(id) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let name = s.st.archive_profile_name(id);
        let cells = s.st.cells(id).unwrap_or_default();
        let mut sizes: Vec<Value> = Vec::new();
        if let Ok(computed) = s.computed_rows(id) {
            let mut seen: std::collections::BTreeSet<String> = Default::default();
            for c in &computed {
                if !c.size_key.is_empty() && seen.insert(c.size_key.clone()) {
                    sizes.push(json!({"size": c.size_key, "standard": crate::calc::is_canonical_size(&c.size_key)}));
                }
            }
            sizes.sort_by(|a, b| {
                a.get("size").and_then(|v| v.as_str()).unwrap_or("").cmp(b.get("size").and_then(|v| v.as_str()).unwrap_or(""))
            });
        }
        let profile_missing = !name.is_empty() && !s.st.profile_exists_by_name(&name);
        write_json(
            StatusCode::OK,
            json!({
                "params": p,
                "profile_name": name,
                "profile_missing": profile_missing,
                "sizes": sizes,
                "cells": cells,
            }),
        )
    }

    /// put_params: PUT /api/v1/archives/{id}/params
    pub async fn put_params(State(s): State<AppState>, Path(id): Path<i64>, axum::Json(body): axum::Json<Value>) -> Response {
        if id == 0 {
            return err_json(StatusCode::BAD_REQUEST, "archive wajib");
        }
        let mut p: crate::calc::Params = match body.get("params") {
            Some(v) => match serde_json::from_value(v.clone()) {
                Ok(p) => p,
                Err(_) => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
            },
            None => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
        };
        let profile_id = body.get("profile_id").and_then(|v| v.as_i64()).unwrap_or(0);
        let profile_name = body.get("profile_name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let archive = match s.st.archive(id) {
            Ok(a) => a,
            Err(_) => return err_json(StatusCode::NOT_FOUND, "arsip tidak ditemukan"),
        };
        if archive.locked == 1 {
            return err_json(StatusCode::FORBIDDEN, "arsip terkunci — buka kunci dulu");
        }
        if !archive.period_start.is_empty() && !archive.period_end.is_empty() {
            match crate::calc::period_days(&archive.period_start, &archive.period_end) {
                Ok(days) => p.days = days,
                Err(e) => return err_json(StatusCode::CONFLICT, &format!("periode arsip tidak valid: {e}")),
            }
        }
        crate::calc::normalize_cell_totals(&mut p);
        if let Err(e) = crate::calc::validate_cell_size_rows(&p) {
            return err_json(StatusCode::BAD_REQUEST, &e.to_string());
        }
        if let Err(e) = s.st.save_params_for(id, &p, profile_id, &profile_name, "operator") {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        write_json(StatusCode::OK, json!({"success": true, "params": p}))
    }

    /// get_prefs: GET /api/v1/archives/{id}/prefs
    pub async fn get_prefs(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        if id == 0 {
            return err_json(StatusCode::BAD_REQUEST, "archive wajib");
        }
        match s.st.archive_prefs(id) {
            Ok(prefs) => write_json(StatusCode::OK, json!({"prefs": prefs})),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// put_prefs: PUT /api/v1/archives/{id}/prefs
    pub async fn put_prefs(State(s): State<AppState>, Path(id): Path<i64>, axum::Json(body): axum::Json<Value>) -> Response {
        if id == 0 {
            return err_json(StatusCode::BAD_REQUEST, "archive wajib");
        }
        let prefs: BTreeMap<String, String> = match body.get("prefs") {
            Some(v) => match serde_json::from_value(v.clone()) {
                Ok(p) => p,
                Err(_) => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
            },
            None => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
        };
        if let Err(e) = s.st.save_archive_prefs(id, &prefs) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        write_json(StatusCode::OK, json!({"success": true, "prefs": prefs}))
    }

    /// formulas: GET /api/v1/archives/{id}/formulas?sheet=AFTER
    pub async fn formulas(State(s): State<AppState>, Path(id): Path<i64>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let mut sheet = crate::filters::q_get(&q, "sheet").unwrap_or("").trim().to_uppercase();
        if sheet.is_empty() {
            sheet = "AFTER".into();
        }
        let rows = match s.st.formulas(id, &sheet) {
            Ok(r) => r,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let out: BTreeMap<String, Vec<crate::store::FormulaRow>> = rows
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        write_json(StatusCode::OK, json!({"sheet": sheet, "total": s.st.formula_count(id), "rows": out}))
    }

    /// list_profiles: GET /api/v1/param-profiles
    pub async fn list_profiles(State(s): State<AppState>) -> Response {
        match s.st.list_profiles() {
            Ok(list) => write_json(StatusCode::OK, json!({"profiles": list})),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// create_profile: POST /api/v1/param-profiles
    pub async fn create_profile(State(s): State<AppState>, axum::Json(body): axum::Json<Value>) -> Response {
        let name = body.get("name").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if name.is_empty() {
            return err_json(StatusCode::BAD_REQUEST, "nama profil wajib");
        }
        let params: crate::calc::Params = match body.get("params") {
            Some(v) => serde_json::from_value(v.clone()).unwrap_or_default(),
            None => crate::calc::Params::default(),
        };
        let is_default = body.get("is_default").and_then(|v| v.as_bool()).unwrap_or(false);
        match s.st.create_profile(&name, &params, is_default) {
            Ok(id) => write_json(StatusCode::OK, json!({"id": id})),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// update_profile: PATCH /api/v1/param-profiles/{id}
    pub async fn update_profile(State(s): State<AppState>, Path(id): Path<i64>, axum::Json(body): axum::Json<Value>) -> Response {
        let name = body.get("name").and_then(|v| v.as_str()).map(|v| v.trim().to_string()).unwrap_or_default();
        match body.get("params") {
            Some(v) => {
                let p: crate::calc::Params = match serde_json::from_value(v.clone()) {
                    Ok(p) => p,
                    Err(_) => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
                };
                let name = if name.is_empty() {
                    s.st.profile(id).map(|(_, n, _)| n).unwrap_or_default()
                } else {
                    name
                };
                if let Err(e) = s.st.update_profile(id, &name, &p) {
                    return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
                }
            }
            None => {
                if !name.is_empty() {
                    if let Err(e) = s.st.rename_profile(id, &name) {
                        return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
                    }
                }
            }
        }
        write_json(StatusCode::OK, json!({"success": true}))
    }

    /// delete_profile: DELETE /api/v1/param-profiles/{id}
    pub async fn delete_profile(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        if let Err(e) = s.st.delete_profile(id) {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        write_json(StatusCode::OK, json!({"success": true}))
    }

    /// clone_profile: POST /api/v1/param-profiles/{id}/clone
    pub async fn clone_profile(State(s): State<AppState>, Path(id): Path<i64>, body: Option<axum::Json<Value>>) -> Response {
        let name = body
            .and_then(|axum::Json(v)| v.get("name").and_then(|n| n.as_str()).map(|s| s.trim().to_string()))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Salinan".into());
        match s.st.clone_profile(id, &name) {
            Ok(new_id) => write_json(StatusCode::OK, json!({"id": new_id})),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// destroy_all_rng: POST /api/v1/rng/destroy-all
    pub async fn destroy_all_rng(State(s): State<AppState>) -> Response {
        let profiles = match s.st.list_profiles() {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let mut profile_count = 0usize;
        for profile in &profiles {
            if profile.params.rng_count() == 0 {
                continue;
            }
            let before = profile.params.rng_count();
            let (clean, _) = profile.params.destroy_rng();
            if let Err(e) = s.st.update_profile(profile.id, &profile.name, &clean) {
                return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
            }
            profile_count += before;
        }
        let mut ids: Vec<i64> = Vec::new();
        for trash in [true, false] {
            if let Ok(list) = s.st.list_archives(trash) {
                ids.extend(list.iter().map(|a| a.id));
            }
        }
        let mut seen: std::collections::HashSet<i64> = Default::default();
        let mut archive_count = 0usize;
        for id in ids {
            if !seen.insert(id) {
                continue;
            }
            let p = match s.st.params_for(id) {
                Ok(v) => v,
                Err(_) => continue,
            };
            let count = p.rng_count();
            if count == 0 {
                continue;
            }
            let (clean, _) = p.destroy_rng();
            if let Err(e) = s.st.save_params_for(id, &clean, 0, "", "rng-destroy-all") {
                return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
            }
            archive_count += count;
        }
        write_json(StatusCode::OK, json!({"profiles": profile_count, "archives": archive_count}))
    }

    /// audit: GET /api/v1/audit
    pub async fn audit(State(s): State<AppState>) -> Response {
        match s.st.audit_list(200) {
            Ok(list) => write_json(StatusCode::OK, json!({"audit": list})),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// series: GET /api/v1/series?group=cell&metric=pallet[&by=…][&scope=trend]
    pub async fn series(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let group = crate::filters::q_get(&q, "group").unwrap_or("cell").to_string();
        let metric = crate::filters::q_get(&q, "metric").unwrap_or("pallet").to_string();
        if crate::filters::q_get(&q, "scope").map(|v| v == "trend").unwrap_or(false) {
            return series_trend(&s, &q, &metric);
        }
        let id = crate::filters::q_get(&q, "archive").and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        let computed = match s.computed_rows_sel(id, scope_all(Some(&q))) {
            Ok(c) => c,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let computed = crate::filters::filter_rows_q(&computed, &q);
        if let Some(by) = crate::filters::q_get(&q, "by") {
            return series_matrix(&computed, &group, by, &metric);
        }
        let mut order: Vec<String> = Vec::new();
        let mut pallet: BTreeMap<String, i64> = Default::default();
        let mut dus: BTreeMap<String, i64> = Default::default();
        let mut rows_n: BTreeMap<String, i64> = Default::default();
        for c in &computed {
            let k = group_key(c, &group);
            if !pallet.contains_key(&k) {
                order.push(k.clone());
            }
            *pallet.entry(k.clone()).or_default() += c.total_p;
            *dus.entry(k.clone()).or_default() += c.saldo_calc;
            *rows_n.entry(k).or_default() += 1;
        }
        order.sort();
        let labels: Vec<String> = order.clone();
        let values: Vec<f64> = order
            .iter()
            .map(|k| metric_value(&metric, pallet.get(k).copied().unwrap_or(0), dus.get(k).copied().unwrap_or(0), rows_n.get(k).copied().unwrap_or(0)))
            .collect();
        write_json(StatusCode::OK, json!({"group": group, "metric": metric, "labels": labels, "values": values}))
    }

    async fn lock_handler(s: &AppState, id: i64, locked: bool) -> Response {
        if let Err(e) = s.st.set_locked(id, locked, "operator") {
            return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string());
        }
        let _ = s.st.audit("archive", &id.to_string(), "locked", "", &locked.to_string(), "operator");
        write_json(StatusCode::OK, json!({"success": true, "locked": locked}))
    }

    fn group_key(c: &crate::calc::RowResult, group: &str) -> String {
        match group {
            "size" => c.size_key.clone(),
            "brand" => {
                if c.brand_code.is_empty() {
                    "(?)".into()
                } else {
                    c.brand_code.clone()
                }
            }
            _ => c.input.cell.clone(),
        }
    }

    fn metric_value(metric: &str, pallet: i64, dus: i64, rows: i64) -> f64 {
        match metric {
            "dus" => dus as f64,
            "rows" => rows as f64,
            _ => pallet as f64,
        }
    }

    /// series_matrix: rekap dua dimensi (heatmap) group × by.
    fn series_matrix(computed: &[crate::calc::RowResult], group: &str, by: &str, metric: &str) -> Response {
        let mut mat: BTreeMap<String, BTreeMap<String, [i64; 3]>> = Default::default();
        let mut cells_set: std::collections::BTreeSet<String> = Default::default();
        let mut cols_set: std::collections::BTreeSet<String> = Default::default();
        for c in computed {
            let row = group_key(c, group);
            let col = group_key(c, by);
            cells_set.insert(row.clone());
            cols_set.insert(col.clone());
            let v = mat.entry(row).or_default().entry(col).or_insert([0, 0, 0]);
            v[0] += c.total_p;
            v[1] += c.saldo_calc;
            v[2] += 1;
        }
        let labels: Vec<String> = cells_set.into_iter().collect();
        let cols: Vec<String> = cols_set.into_iter().collect();
        let series: Vec<Value> = cols
            .iter()
            .map(|col| {
                let values: Vec<f64> = labels
                    .iter()
                    .map(|row| {
                        let def: [i64; 3] = [0, 0, 0];
                        let v = mat.get(row).and_then(|m| m.get(col)).unwrap_or(&def);
                        metric_value(metric, v[0], v[1], v[2])
                    })
                    .collect();
                json!({"label": col, "values": values})
            })
            .collect();
        write_json(
            StatusCode::OK,
            json!({"kind": "heatmap", "x": labels, "xlabel": group, "ylabel": by, "series": series, "metric": metric}),
        )
    }

    /// series_trend: satu titik per arsip (urut periode), opsional filter cell.
    fn series_trend(s: &AppState, q: &[(String, String)], metric: &str) -> Response {
        let cells = crate::filters::cells_from_q(q);
        let in_cells = |c: &str| cells.is_empty() || cells.iter().any(|x| x == c);
        let all = match s.st.list_archives(false) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let mut ars: Vec<_> = all.into_iter().filter(|a| a.kind == "archive").collect();
        ars.sort_by(|a, b| a.period_start.cmp(&b.period_start));
        let mut labels: Vec<String> = Vec::new();
        let mut values: Vec<f64> = Vec::new();
        for ar in ars {
            let computed = match s.computed_rows(ar.id) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let (mut pallet, mut dus, mut rows) = (0i64, 0i64, 0i64);
            for c in computed {
                if !in_cells(&c.input.cell) {
                    continue;
                }
                pallet += c.total_p;
                dus += c.saldo_calc;
                rows += 1;
            }
            labels.push(ar.period_start);
            values.push(metric_value(metric, pallet, dus, rows));
        }
        let cell = cells.join(",");
        write_json(
            StatusCode::OK,
            json!({"kind": "trend", "group": "period", "metric": metric, "cell": cell, "labels": labels, "values": values}),
        )
    }

    // ── FASE 4: ekspor xlsx / zip / csv / chart ───────────────────────────

    /// to_export_rows: baris hasil hitung → baris sheet AFTER (port Go).
    fn to_export_rows(computed: &[crate::calc::RowResult]) -> Vec<crate::exporter::Row> {
        computed
            .iter()
            .map(|c| crate::exporter::Row {
                cell: c.input.cell.clone(),
                item_name: c.input.item_name.clone(),
                brand: c.brand_code.clone(),
                lot: c.input.lot.clone(),
                size_key: c.size_key.clone(),
                saldo_awal: c.input.saldo_awal,
                hasil_prod: c.input.receipt_hp,
                spb: c.input.spb,
                tac_in: c.input.tac_in,
                tac_out: c.input.tac_out,
                saldo_akhir: c.saldo_calc,
                total_p: c.total_p,
                mismatch: c.mismatch,
            })
            .collect()
    }

    /// export_xlsx: GET /api/v1/export.xlsx | /api/v1/explore/export.xlsx.
    pub async fn export_xlsx(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let id = q_get_i64(&q, "archive");
        let computed = match s.computed_rows(id) {
            Ok(c) => c,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let computed = crate::filters::filter_rows_q(&computed, &q);
        let params = s.st.params_for(id).unwrap_or_default();
        let summary = crate::calc::compute_summary(&computed, &params.flatten_cell_profiles());
        let ar = s.st.archive(id).ok();
        let before_rows = s.st.before_rows(id).unwrap_or_default();
        let rows = to_export_rows(&computed);
        let period = match &ar {
            Some(a) => format!("{}_{}", a.period_start, a.period_end),
            None => String::new(),
        };
        let bytes = match crate::exporter::build(
            &rows,
            &params,
            &summary,
            &crate::exporter::Options {
                archive_name: ar.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
                period: period.clone(),
                mode: crate::filters::q_get(&q, "mode").unwrap_or("").to_string(),
                version: crate::version::APP_VERSION.into(),
                before: before_rows,
            },
        ) {
            Ok(b) => b,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let name = format!(
            "BEFORE_AFTER_{}_{}.xlsx",
            crate::report::sanitize(&ar.as_ref().map(|a| a.name.clone()).unwrap_or_default()),
            crate::report::sanitize(&period)
        );
        download_response(StatusCode::OK, XLSX_MIME, &name, true, bytes)
    }

    /// export_folder_zip: GET /api/v1/export.zip — semua arsip di satu folder.
    pub async fn export_folder_zip(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let folder_id = q_get_i64(&q, "folder");
        if folder_id == 0 {
            return err_json(StatusCode::BAD_REQUEST, "folder wajib");
        }
        let all = match s.st.list_archives(false) {
            Ok(a) => a,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let mut children: std::collections::HashMap<i64, Vec<crate::store::Archive>> = std::collections::HashMap::new();
        for ar in &all {
            if let Some(pid) = ar.parent_id {
                children.entry(pid).or_default().push(ar.clone());
            }
        }
        let mut targets: Vec<crate::store::Archive> = Vec::new();
        fn walk(children: &std::collections::HashMap<i64, Vec<crate::store::Archive>>, id: i64, targets: &mut Vec<crate::store::Archive>) {
            if let Some(ch) = children.get(&id) {
                for c in ch {
                    if c.kind == "archive" {
                        targets.push(c.clone());
                    } else {
                        walk(children, c.id, targets);
                    }
                }
            }
        }
        walk(&children, folder_id, &mut targets);
        if targets.is_empty() {
            return err_json(StatusCode::BAD_REQUEST, "tidak ada arsip di folder itu");
        }
        let mut zw = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        let opts: zip::write::FileOptions<'_, ()> = zip::write::FileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let mut manifest = String::new();
        manifest.push_str(&format!("AFTER export folder {}\n", chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ")));
        for ar in &targets {
            let computed = match s.computed_rows(ar.id) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let rows = to_export_rows(&computed);
            let params = s.st.params_for(ar.id).unwrap_or_default();
            let sm = crate::calc::compute_summary(&computed, &params.flatten_cell_profiles());
            let before_rows = s.st.before_rows(ar.id).unwrap_or_default();
            let bytes = match crate::exporter::build(
                &rows,
                &params,
                &sm,
                &crate::exporter::Options {
                    archive_name: ar.name.clone(),
                    mode: "combined".into(),
                    version: crate::version::APP_VERSION.into(),
                    before: before_rows,
                    ..Default::default()
                },
            ) {
                Ok(b) => b,
                Err(_) => continue,
            };
            let name = format!(
                "AFTER_{}_{}.xlsx",
                crate::report::sanitize(&ar.name),
                crate::report::sanitize(&ar.period_start)
            );
            use std::io::Write;
            if zw.start_file(name, opts).is_err() {
                continue;
            }
            if zw.write_all(&bytes).is_err() {
                continue;
            }
            use sha2::Digest;
            let mut hasher = sha2::Sha256::new();
            hasher.update(&bytes);
            manifest.push_str(&format!(
                "{}\t{}\t{}\tsha256={:x}\n",
                ar.name,
                ar.period_start,
                ar.period_end,
                hasher.finalize()
            ));
        }
        use std::io::Write;
        if zw.start_file("MANIFEST.txt", opts).is_ok() {
            let _ = zw.write_all(manifest.as_bytes());
        }
        let bytes = match zw.finish() {
            Ok(c) => c.into_inner(),
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        download_response(StatusCode::OK, "application/zip", "AFTER_folder.zip", true, bytes)
    }

    /// export_csv: GET /api/v1/export.csv.
    pub async fn export_csv(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let id = q_get_i64(&q, "archive");
        let computed = match s.computed_rows(id) {
            Ok(c) => c,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let computed = crate::filters::filter_rows_q(&computed, &q);
        let rows = to_export_rows(&computed);
        download_response(StatusCode::OK, "text/csv; charset=utf-8", "AFTER.csv", true, crate::exporter::csv(&rows).into_bytes())
    }

    /// chart_xlsx: GET /api/v1/export.chart.xlsx — sheet GRAFIK (matriks grup × by).
    pub async fn chart_xlsx(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let id = q_get_i64(&q, "archive");
        if id == 0 {
            return err_json(StatusCode::BAD_REQUEST, "archive wajib");
        }
        let group = crate::filters::q_get(&q, "group").unwrap_or("cell").to_string();
        let metric = crate::filters::q_get(&q, "metric").unwrap_or("pallet").to_string();
        let computed = match s.computed_rows(id) {
            Ok(c) => c,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let computed = crate::filters::filter_rows_q(&computed, &q);
        let mut wb = rust_xlsxwriter::Workbook::new();
        let ws = match wb.add_worksheet().set_name("GRAFIK") {
            Ok(ws) => ws,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let title = format!("ZIGMA · {} · {}", metric, group);
        let _ = ws.write_string(0, 0, &title);
        let _ = ws.write_string(1, 0, &format!("dibuat {}", chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ")));
        let by = crate::filters::q_get(&q, "by").unwrap_or("").to_string();
        if !by.is_empty() {
            // matriks: baris = group, kolom = by, sel = metrik.
            let mut mat: std::collections::BTreeMap<String, std::collections::BTreeMap<String, [i64; 3]>> = std::collections::BTreeMap::new();
            for c in &computed {
                let row = crate::exporter::group_key(c, &group);
                let col = crate::exporter::group_key(c, &by);
                let v = mat.entry(row).or_default().entry(col).or_insert([0, 0, 0]);
                v[0] += c.total_p;
                v[1] += c.saldo_calc;
                v[2] += 1;
            }
            let _ = ws.write_string(3, 0, &format!("{group} / {by}"));
            let cols: Vec<String> = mat.values().flat_map(|m| m.keys().cloned()).collect();
            for (j, col) in cols.iter().enumerate() {
                let _ = ws.write_string(3, (1 + j) as u16, col);
            }
            for (i, (row, colsmap)) in mat.iter().enumerate() {
                let rr = (4 + i) as u32;
                let _ = ws.write_string(rr, 0, row);
                for (j, col) in cols.iter().enumerate() {
                    let v = colsmap.get(col).copied().unwrap_or([0, 0, 0]);
                    let _ = ws.write_number(rr, (1 + j) as u16, crate::exporter::metric_value(&metric, v[0], v[1], v[2]));
                }
            }
        } else {
            let mut agg: std::collections::BTreeMap<String, [i64; 3]> = std::collections::BTreeMap::new();
            for c in &computed {
                let k = crate::exporter::group_key(c, &group);
                let v = agg.entry(k).or_insert([0, 0, 0]);
                v[0] += c.total_p;
                v[1] += c.saldo_calc;
                v[2] += 1;
            }
            let _ = ws.write_string(3, 0, &group);
            let _ = ws.write_string(3, 1, &metric);
            for (i, (k, v)) in agg.iter().enumerate() {
                let rr = (4 + i) as u32;
                let _ = ws.write_string(rr, 0, k);
                let _ = ws.write_number(rr, 1, crate::exporter::metric_value(&metric, v[0], v[1], v[2]));
            }
        }
        let bytes = match wb.save_to_buffer() {
            Ok(b) => b,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        download_response(StatusCode::OK, XLSX_MIME, "zigma_chart.xlsx", true, bytes)
    }

    pub async fn about() -> Response {
        write_json(
            StatusCode::OK,
            json!({
                "title": about::ABOUT_TITLE,
                "lines": about::ABOUT_LINES,
                "hash": about::about_hash(),
                "version": version::APP_VERSION,
            }),
        )
    }

    pub async fn layout() -> Response {
        write_json(
            StatusCode::OK,
            json!({
                "version": crate::importer::LAYOUT_V1.name,
                "columns": crate::importer::LAYOUT_V1.columns,
                "count": crate::importer::LAYOUT_V1.columns.len(),
                "sheet": "BEFORE",
                "note": "Urutan kolom harus sama; header tidak peka huruf besar/kecil. Sheet bernama BEFORE (Excel) atau file CSV dengan header ini.",
            }),
        )
    }
}

pub mod handlers_report {
    use super::*;

    const TEXT_PLAIN: &str = "text/plain; charset=utf-8";
    const PDF_MIME: &str = "application/pdf";

    /// ReportQuery: arsip + pilihan tampilan laporan (port reportQuery).
    struct ReportQuery {
        archive: i64,
        cells: Vec<String>,
        paper: String,
        cpi: i64,
        lines: bool,
        start: String,
        end: String,
        per_sheet: bool,
    }

    fn parse_report_query(req: &axum::extract::Request) -> ReportQuery {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        ReportQuery {
            archive: q_get_i64(&q, "archive"),
            cells: crate::filters::cells_from_q(&q),
            paper: crate::report::valid_paper(&crate::filters::q_get(&q, "paper").unwrap_or("").to_lowercase()).to_string(),
            cpi: crate::report::valid_cpi(q_get_i64(&q, "cpi")),
            lines: crate::filters::q_get(&q, "lines") == Some("1"),
            start: crate::filters::q_get(&q, "start").unwrap_or("").to_string(),
            end: crate::filters::q_get(&q, "end").unwrap_or("").to_string(),
            per_sheet: crate::filters::q_get(&q, "sheet") == Some("cell"),
        }
    }

    /// parse_pdf_opts: opsi pratinjau/unduh PDF dari query string.
    fn parse_pdf_opts(req: &axum::extract::Request) -> crate::pdf::PdfOpts {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let gv = |k: &str| crate::filters::q_get(&q, k).unwrap_or("").to_string();
        let mut orient = gv("orient").to_lowercase();
        if orient != "landscape" {
            orient = "portrait".into();
        }
        crate::pdf::PdfOpts {
            paper: crate::report::valid_paper(&gv("paper").to_lowercase()).to_string(),
            margin: gv("margin").parse().unwrap_or(0.0),
            font: gv("font").parse().unwrap_or(0.0),
            orient,
        }
    }

    /// report_period: periode dari query, fallback ke periode arsip.
    fn report_period(rq: &ReportQuery, ar: Option<&crate::store::Archive>) -> (String, String) {
        let mut start = rq.start.clone();
        let mut end = rq.end.clone();
        if start.is_empty() {
            start = ar.map(|a| a.period_start.clone()).unwrap_or_default();
        }
        if end.is_empty() {
            end = ar.map(|a| a.period_end.clone()).unwrap_or_default();
        }
        (start, end)
    }

    /// report_file_name: Mutasi_<cell terpilih>_<dd-mm-yy>[_plain].<ext>
    fn report_file_name(cells: &[String], ext: &str, plain: bool) -> String {
        let seg = match cells.len() {
            0 => "semua-cell".to_string(),
            1 => crate::report::sanitize(&cells[0]),
            2 | 3 => cells.iter().map(|c| crate::report::sanitize(c)).collect::<Vec<_>>().join("+"),
            n => format!("{n}-cell"),
        };
        let date = chrono::Local::now().format("%d-%m-%y");
        let mut name = format!("Mutasi_{seg}_{date}");
        if plain {
            name.push_str("_plain");
        }
        format!("{name}.{ext}")
    }

    /// report_data: hitung baris terfilter + blok per cell.
    fn report_data(s: &AppState, rq: &ReportQuery) -> anyhow::Result<(Vec<crate::calc::RowResult>, crate::calc::Params, Vec<crate::report::ReportBlock>, Option<crate::store::Archive>)> {
        if rq.archive == 0 {
            anyhow::bail!("archive wajib");
        }
        let mut computed = s.computed_rows_sel(rq.archive, true)?;
        if !rq.cells.is_empty() {
            computed.retain(|c| rq.cells.iter().any(|x| x == &c.input.cell));
        }
        let params = s.st.params_for(rq.archive).unwrap_or_default();
        let ar = s.st.archive(rq.archive).ok();
        let blocks = crate::report::build_report_blocks(&computed, &params);
        Ok((computed, params, blocks, ar))
    }

    /// report_test_text: halaman uji 2 baris sintetis — tak butuh arsip.
    pub async fn report_test_text(State(_s): State<AppState>, req: axum::extract::Request) -> Response {
        let rq = parse_report_query(&req);
        let layout = crate::report::pick_layout(&rq.paper, rq.cpi);
        let text = crate::report::render_report(
            "HALAMAN UJI CETAK",
            &format!("zigma-go v{}", crate::version::APP_VERSION),
            &crate::report::build_test_blocks(),
            layout,
            true,
        );
        download_response(StatusCode::OK, TEXT_PLAIN, "Uji_cetak_zigma.txt", false, text.into_bytes())
    }

    /// report_text: GET /api/v1/report.txt — laporan dot-matrix.
    pub async fn report_text(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let rq = parse_report_query(&req);
        let (_rows, _params, blocks, ar) = match report_data(&s, &rq) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let (start, end) = report_period(&rq, ar.as_ref());
        let layout = crate::report::pick_layout(&rq.paper, rq.cpi);
        let text = crate::report::render_report(
            &ar.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
            &crate::report::report_title_period(&start, &end),
            &blocks,
            layout,
            rq.lines,
        );
        download_response(StatusCode::OK, TEXT_PLAIN, &report_file_name(&rq.cells, "txt", false), false, text.into_bytes())
    }

    /// report_xlsx: GET /api/v1/report.xlsx — laporan berhias (blok per cell).
    pub async fn report_xlsx(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let rq = parse_report_query(&req);
        let (_rows, _params, blocks, ar) = match report_data(&s, &rq) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let (start, end) = report_period(&rq, ar.as_ref());
        let (d_blocks, total) = blocks_to_export(&blocks);
        let data = crate::exporter::ReportData {
            archive: ar.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
            period: crate::report::report_title_period(&start, &end),
            version: crate::version::APP_VERSION.into(),
            blocks: d_blocks,
            grand_rows: total as i64,
            per_sheet: rq.per_sheet,
            ..Default::default()
        };
        let bytes = match crate::exporter::build_report(&data) {
            Ok(b) => b,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        download_response(StatusCode::OK, XLSX_MIME, &report_file_name(&rq.cells, "xlsx", false), true, bytes)
    }

    /// report_plain_xlsx: sheet DATA — 13 kolom apa adanya (tanpa blok/KPI).
    pub async fn report_plain_xlsx(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let rq = parse_report_query(&req);
        let (rows, _params, _blocks, ar) = match report_data(&s, &rq) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let (start, end) = report_period(&rq, ar.as_ref());
        let prows: Vec<crate::exporter::PlainRow> = rows
            .iter()
            .map(|c| crate::exporter::PlainRow {
                src: c.input.source_row,
                cell: c.input.cell.clone(),
                item_name: c.input.item_name.clone(),
                brand: c.brand_code.clone(),
                lot: c.input.lot.clone(),
                size: c.size_key.clone(),
                saldo_awal: c.input.saldo_awal,
                hp: c.input.receipt_hp,
                spb: c.input.spb,
                tac_in: c.input.tac_in,
                tac_out: c.input.tac_out,
                saldo_akhir: c.saldo_calc,
                total_p: c.total_p,
            })
            .collect();
        let data = crate::exporter::PlainData {
            archive: ar.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
            period: crate::report::report_title_period(&start, &end),
            version: crate::version::APP_VERSION.into(),
            rows: prows,
            per_sheet: rq.per_sheet,
        };
        let bytes = match crate::exporter::build_report_plain(&data) {
            Ok(b) => b,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        download_response(StatusCode::OK, XLSX_MIME, &report_file_name(&rq.cells, "xlsx", true), true, bytes)
    }

    /// report_pdf: laporan teks → PDF (Courier) dengan opsi margin/font/orientasi.
    pub async fn report_pdf(State(s): State<AppState>, req: axum::extract::Request) -> Response {
        let q = crate::filters::parse_query(req.uri().query().unwrap_or(""));
        let rq = parse_report_query(&req);
        let opts = parse_pdf_opts(&req);
        let (_rows, _params, blocks, ar) = match report_data(&s, &rq) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let (start, end) = report_period(&rq, ar.as_ref());
        let layout = crate::report::pick_layout(&rq.paper, rq.cpi);
        let text = crate::report::render_report(
            &ar.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
            &crate::report::report_title_period(&start, &end),
            &blocks,
            layout,
            rq.lines,
        );
        let plan = crate::pdf::pdf_plan_for(&opts, layout.total);
        let pages = crate::pdf::pdf_pages(&text, &plan);
        let bytes = crate::pdf::build_pdf(&pages, &plan);
        let dl = crate::filters::q_get(&q, "dl") == Some("1");
        download_response(StatusCode::OK, PDF_MIME, &report_file_name(&rq.cells, "pdf", false), dl, bytes)
    }

    /// printers: GET /api/v1/printers.
    pub async fn printers(State(_s): State<AppState>) -> Response {
        match crate::print::list_printers() {
            Ok(mut list) => {
                list.sort();
                write_json(StatusCode::OK, json!({"printers": list, "default": crate::print::default_printer()}))
            }
            Err(e) => write_json(StatusCode::OK, json!({"printers": [], "error": e.to_string()})),
        }
    }

    /// report_test_print: POST /api/v1/report/test-print — halaman uji ke printer.
    pub async fn report_test_print(State(s): State<AppState>, body: Option<axum::Json<serde_json::Value>>) -> Response {
        let body = match body {
            Some(axum::Json(v)) => v,
            None => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
        };
        let paper_in = body.get("paper").and_then(|v| v.as_str()).unwrap_or("").trim().to_lowercase();
        let cpi = body.get("cpi").and_then(|v| v.as_i64()).unwrap_or(0);
        let lines = body.get("lines").and_then(|v| v.as_bool()).unwrap_or(false);
        let printer = body.get("printer").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        let printer = if printer.is_empty() { crate::print::default_printer().unwrap_or_default() } else { printer };
        if printer.is_empty() {
            return write_json(StatusCode::CONFLICT, json!({"error": "printer tidak ditemukan — pakai Export .xlsx", "printers": []}));
        }
        let paper = crate::report::valid_paper(&paper_in);
        let layout = crate::report::pick_layout(paper, crate::report::valid_cpi(cpi));
        let text = crate::report::render_report(
            "HALAMAN UJI CETAK",
            &format!("zigma-go v{}", crate::version::APP_VERSION),
            &crate::report::build_test_blocks(),
            layout,
            lines,
        );
        if let Err(e) = crate::print::raw_print(&printer, &crate::escp2::escp2_condensed(&text), paper) {
            return write_json(StatusCode::INTERNAL_SERVER_ERROR, json!({"error": format!("gagal cetak ke {printer}: {e}")}));
        }
        let _ = s.st.audit("report", "0", "test-print", &printer, "", "operator");
        write_json(StatusCode::OK, json!({"success": true, "printer": printer}))
    }

    /// report_print: POST /api/v1/report/print — cetak laporan arsip.
    pub async fn report_print(State(s): State<AppState>, body: Option<axum::Json<serde_json::Value>>) -> Response {
        let body = match body {
            Some(axum::Json(v)) => v,
            None => return err_json(StatusCode::BAD_REQUEST, "JSON tidak valid"),
        };
        let gs = |k: &str| body.get(k).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let rq = ReportQuery {
            archive: body.get("archive").and_then(|v| v.as_i64()).unwrap_or(0),
            cells: body.get("cells").and_then(|v| v.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
            paper: crate::report::valid_paper(&gs("paper").to_lowercase()).to_string(),
            cpi: crate::report::valid_cpi(body.get("cpi").and_then(|v| v.as_i64()).unwrap_or(0)),
            lines: body.get("lines").and_then(|v| v.as_bool()).unwrap_or(false),
            start: gs("start"),
            end: gs("end"),
            per_sheet: false,
        };
        let (_rows, _params, blocks, ar) = match report_data(&s, &rq) {
            Ok(v) => v,
            Err(e) => return err_json(StatusCode::BAD_REQUEST, &e.to_string()),
        };
        let printer = gs("printer").trim().to_string();
        let printer = if printer.is_empty() { crate::print::default_printer().unwrap_or_default() } else { printer };
        if printer.is_empty() {
            return write_json(StatusCode::CONFLICT, json!({"error": "printer tidak ditemukan — pakai Export .xlsx", "printers": []}));
        }
        let (start, end) = report_period(&rq, ar.as_ref());
        let layout = crate::report::pick_layout(&rq.paper, rq.cpi);
        let text = crate::report::render_report(
            &ar.as_ref().map(|a| a.name.clone()).unwrap_or_default(),
            &crate::report::report_title_period(&start, &end),
            &blocks,
            layout,
            rq.lines,
        );
        if let Err(e) = crate::print::raw_print(&printer, &crate::escp2::escp2_condensed(&text), &rq.paper) {
            return write_json(StatusCode::INTERNAL_SERVER_ERROR, json!({"error": format!("gagal cetak ke {printer}: {e}")}));
        }
        let _ = s.st.audit("report", &rq.archive.to_string(), "print", &printer, "", "operator");
        write_json(StatusCode::OK, json!({"success": true, "printer": printer}))
    }

    /// blocks_to_export: blok internal → struct exporter (port reportBlocksToExport).
    fn blocks_to_export(blocks: &[crate::report::ReportBlock]) -> (Vec<crate::exporter::ReportBlock>, usize) {
        let mut total = 0usize;
        let mut out = Vec::with_capacity(blocks.len());
        for b in blocks {
            let rows: Vec<crate::exporter::ReportRow> = b
                .rows
                .iter()
                .map(|r| crate::exporter::ReportRow {
                    cell: r.input.cell.clone(),
                    item_name: r.input.item_name.clone(),
                    brand: r.brand_code.clone(),
                    lot: r.input.lot.clone(),
                    saldo_awal: r.input.saldo_awal,
                    hp: r.input.receipt_hp,
                    spb: r.input.spb,
                    tac_in: r.input.tac_in,
                    tac_out: r.input.tac_out,
                    saldo_akhir: r.saldo_calc,
                })
                .collect();
            total += rows.len();
            out.push(crate::exporter::ReportBlock {
                cell: b.cell.clone(),
                rows,
                sub: b.sub,
                kpis: b.kpis.iter().map(|k| crate::exporter::ReportKpi { label: k.label.clone(), value: k.value.clone() }).collect(),
            });
        }
        (out, total)
    }
}

#[derive(Serialize)]
pub struct _Unused {
    _p: (),
}

/// XLSX_MIME: content-type workbook Excel.
pub const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";

/// q_get_i64: baca satu query param sebagai i64 (0 bila absen/tak valid).
pub fn q_get_i64(q: &[(String, String)], key: &str) -> i64 {
    crate::filters::q_get(q, key).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

/// percent_encode_utf8: escape RFC 5987 (filename*) tanpa dependency tambahan.
fn percent_encode_utf8(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// download_response: biner + Content-Type + Content-Disposition (port setDownload).
/// dl=true → attachment (unduh), selain itu inline (pratinjau).
pub fn download_response(status: StatusCode, content_type: &str, name: &str, dl: bool, bytes: Vec<u8>) -> Response {
    let mut hm = HeaderMap::new();
    if let Ok(v) = HeaderValue::from_str(content_type) {
        hm.insert(header::CONTENT_TYPE, v);
    }
    let disp = if dl { "attachment" } else { "inline" };
    let ascii: String = name.chars().map(|c| if c.is_ascii() && c != '"' && c != '\\' { c } else { '_' }).collect();
    let escaped = percent_encode_utf8(name);
    if let Ok(v) = HeaderValue::from_str(&format!("{disp}; filename=\"{ascii}\"; filename*=UTF-8''{escaped}")) {
        hm.insert(header::CONTENT_DISPOSITION, v);
    }
    hm.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    (status, hm, bytes).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    use crate::calc::{compute, RowInput, Params};
    use crate::idletrack::IdleTracker;
    use crate::store::Store;
    use std::time::Duration;

    fn test_state() -> AppState {
        use std::sync::atomic::{AtomicU32, Ordering};
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let data_dir = std::env::temp_dir().join(format!("zigma-test-{}-{n}", std::process::id()));
        let _ = std::fs::create_dir_all(&data_dir);
        let paths = crate::paths::Paths {
            data_dir: data_dir.clone(),
            db_path: data_dir.join("zigma.db"),
            port_path: data_dir.join("zigma.port"),
            lock_path: data_dir.join("zigma.lock"),
            log_path: data_dir.join("zigma.log"),
        };
        let _ = std::fs::remove_file(&paths.db_path);
        AppState {
            st: Arc::new(Store::open(&paths.db_path).expect("store")),
            token: "testtoken".into(),
            port: 40111,
            paths,
            idle: IdleTracker::new(Duration::from_secs(3600)),
        }
    }

    /// Seed satu arsip + parameter terisi, kembalikan id.
    fn seed_archive(state: &AppState) -> i64 {
        let mut params = crate::calc::default_params();
        params.days = 17;
        let inputs = vec![
            RowInput { source_row: 1, cell: "PKF-FG21".into(), item_name: "K ALPHA 30X30".into(), brand: "ASIA".into(), saldo_awal: 108, receipt_hp: 20, spb: -10, saldo_akhir: 118, ..Default::default() },
            RowInput { source_row: 2, cell: "PKF-FG22".into(), item_name: "K BETA 40X40".into(), brand: "PLATINUM".into(), saldo_awal: 96, saldo_akhir: 96, ..Default::default() },
        ];
        let computed = compute(&inputs, &params);
        let id = state
            .st
            .create_archive("uji.xlsx", "BEFORE", "v1", "Uji", "2026-01-01", "2026-01-17", &params, &computed, "")
            .expect("create archive");
        state.st.save_params_for(id, &params, 0, "", "").expect("save params");
        id
    }

    async fn get(router: Router, uri: &str) -> (StatusCode, Value) {
        let resp = router.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap()).await.unwrap();
        let status = resp.status();
        let bytes = axum::body::to_bytes(resp.into_body(), 1 << 20).await.unwrap();
        let v = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, v)
    }

    #[tokio::test]
    async fn summary_endpoint_returns_capacity_and_contract() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        let (status, body) = get(router, &format!("/api/v1/archives/{id}/summary")).await;
        assert_eq!(status, StatusCode::OK);
        // Kontrak respons persis Go.
        for key in ["archive", "params", "summary", "row_count", "whatif", "mismatches", "mismatch_pct", "capacity_scoped", "capacity_known"] {
            assert!(body.get(key).is_some(), "kunci {key} hilang");
        }
        let summary = body.get("summary").unwrap();
        assert_eq!(summary.get("CapacityKnown").and_then(|v| v.as_bool()), Some(true), "kapasitas harus terhitung");
        assert!(summary.get("CapacityPallet").and_then(|v| v.as_f64()).unwrap_or(0.0) > 0.0, "kapasitas tidak boleh 0");
        assert_eq!(body.get("row_count").and_then(|v| v.as_i64()), Some(2));
        // bentuk SizeRecap pakai nama field PascalCase ala Go.
        let sizes = summary.get("Sizes").and_then(|v| v.as_array()).unwrap();
        let first = &sizes[0];
        assert!(first.get("PalletsPerRow").is_some() && first.get("DusPerPallet").is_some());
        assert_eq!(first.get("Size").and_then(|v| v.as_str()), Some("30X30"));
    }

    #[tokio::test]
    async fn params_put_then_summary_capacity_nonzero() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        // kosongkan parameter → kapasitas 0
        let empty: Params = crate::calc::empty_params();
        let payload = serde_json::to_string(&serde_json::json!({"params": empty})).unwrap();
        let resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(&format!("/api/v1/archives/{id}/params"))
                    .header("content-type", "application/json")
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let (_, body) = get(router.clone(), &format!("/api/v1/archives/{id}/summary")).await;
        assert_eq!(body.get("summary").unwrap().get("CapacityKnown").and_then(|v| v.as_bool()), Some(false));
        // isi parameter → kapasitas > 0
        let mut full = crate::calc::default_params();
        full.days = 17;
        let payload = serde_json::to_string(&serde_json::json!({"params": full})).unwrap();
        let resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(&format!("/api/v1/archives/{id}/params"))
                    .header("content-type", "application/json")
                    .body(Body::from(payload))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let (_, body) = get(router.clone(), &format!("/api/v1/archives/{id}/summary")).await;
        let s = body.get("summary").unwrap();
        assert_eq!(s.get("CapacityKnown").and_then(|v| v.as_bool()), Some(true));
        assert!(s.get("CapacityPallet").and_then(|v| v.as_f64()).unwrap_or(0.0) > 0.0);
    }

    /// GET yang mengembalikan status + byte mentah + header (untuk endpoint unduh).
    async fn get_bytes(router: Router, uri: &str) -> (StatusCode, Vec<u8>, axum::http::HeaderMap) {
        let resp = router.oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap()).await.unwrap();
        let status = resp.status();
        let headers = resp.headers().clone();
        let bytes = axum::body::to_bytes(resp.into_body(), 1 << 24).await.unwrap().to_vec();
        (status, bytes, headers)
    }

    fn header<'a>(h: &'a axum::http::HeaderMap, name: &str) -> String {
        h.get(name).and_then(|v| v.to_str().ok()).unwrap_or("").to_string()
    }

    #[tokio::test]
    async fn cells_put_get_and_param_profiles_roundtrip() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        // PUT cells
        let resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(&format!("/api/v1/archives/{id}/cells"))
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"cells":["PKF-FG21"]}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let (_, body) = get(router.clone(), &format!("/api/v1/archives/{id}/cells")).await;
        assert_eq!(body.get("selection").and_then(|v| v.as_array()).map(|a| a.len()), Some(1));
        // param-profiles: create + list
        let resp = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/v1/param-profiles")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"name":"Profil Uji","is_default":false,"params":{"DusPerPallet":{"30X30":108}}}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let (_, listed) = get(router.clone(), "/api/v1/param-profiles").await;
        assert!(listed.get("profiles").and_then(|v| v.as_array()).map(|a| !a.is_empty()).unwrap_or(false));
        // audit tercatat
        let (_, audit) = get(router, "/api/v1/audit").await;
        assert!(audit.get("audit").and_then(|v| v.as_array()).map(|a| !a.is_empty()).unwrap_or(false));
    }

    #[tokio::test]
    async fn report_txt_contains_data_and_download_header() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        let (status, bytes, hdr) = get_bytes(router, &format!("/api/v1/report.txt?archive={id}&cells=PKF-FG21")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(bytes.len() > 0, "report.txt harus berisi");
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.contains("K ALPHA 30X30"), "report.txt harus memuat nama item");
        assert_eq!(header(&hdr, "content-type"), "text/plain; charset=utf-8");
        let cd = header(&hdr, "content-disposition");
        assert!(cd.contains("inline"), "report.txt pratinjau: inline — dapat {cd}");
        assert!(cd.contains(".txt"));
    }

    #[tokio::test]
    async fn export_csv_format_roundtrip() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        let (status, bytes, hdr) = get_bytes(router, &format!("/api/v1/export.csv?archive={id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(bytes.len() > 0);
        let text = String::from_utf8(bytes).unwrap();
        assert!(text.starts_with("Cell,Item Name,M,Lot,Saldo Awal,Hasil Produksi,Spb,Tac In,Tac Out,Saldo Akhir,Total P\n"));
        assert!(text.contains("PKF-FG21"));
        assert_eq!(header(&hdr, "content-type"), "text/csv; charset=utf-8");
        assert!(header(&hdr, "content-disposition").contains(".csv"));
    }

    #[tokio::test]
    async fn export_xlsx_and_report_xlsx_roundtrip_calamine() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        use calamine::Reader as _;
        for uri in [
            format!("/api/v1/export.xlsx?archive={id}"),
            format!("/api/v1/report.xlsx?archive={id}"),
        ] {
            let (status, bytes, hdr) = get_bytes(router.clone(), &uri).await;
            assert_eq!(status, StatusCode::OK, "{uri}");
            assert!(bytes.len() > 0);
            assert_eq!(header(&hdr, "content-type"), "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet");
            assert!(header(&hdr, "content-disposition").contains(".xlsx"));
            let mut book = calamine::open_workbook_from_rs::<calamine::Xlsx<_>, _>(std::io::Cursor::new(&bytes)).unwrap();
            let names = book.sheet_names();
            assert!(!names.is_empty(), "{uri} harus punya sheet");
            let first = names[0].clone();
            let range = book.worksheet_range(&first).unwrap();
            assert!(range.get_size().0 > 0 && range.get_size().1 > 0, "{uri} sheet kosong");
        }
    }

    #[tokio::test]
    async fn report_pdf_opens_with_valid_header() {
        let state = test_state();
        let id = seed_archive(&state);
        let router = router(state.clone());
        let (status, bytes, hdr) = get_bytes(router, &format!("/api/v1/report.pdf?archive={id}&cells=PKF-FG21")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(bytes.len() > 0);
        assert!(bytes.starts_with(b"%PDF-"), "PDF harus diawali %PDF-");
        assert!(bytes.windows(5).any(|w| w == b"%%EOF"), "PDF harus diakhiri %%EOF");
        assert_eq!(header(&hdr, "content-type"), "application/pdf");
        assert!(header(&hdr, "content-disposition").contains(".pdf"));
    }

    #[tokio::test]
    async fn export_zip_contains_expected_files() {
        let state = test_state();
        let _ = seed_archive(&state);
        // folder bulan otomatis dibuat saat seed — ambil dari parent_id arsip.
        let archives = state.st.list_archives(false).unwrap();
        let ar = archives.iter().find(|a| a.kind == "archive").expect("arsip harus ada").clone();
        let folder_id = ar.parent_id.expect("arsip harus punya folder induk");
        assert!(folder_id > 0, "folder otomatis harus ada");
        let router = router(state.clone());
        let (status, bytes, hdr) = get_bytes(router, &format!("/api/v1/export.zip?folder={folder_id}")).await;
        assert_eq!(status, StatusCode::OK);
        assert!(bytes.len() > 0);
        assert_eq!(header(&hdr, "content-type"), "application/zip");
        assert!(header(&hdr, "content-disposition").contains("AFTER_folder.zip"));
        let mut zip = zip::ZipArchive::new(std::io::Cursor::new(&bytes)).unwrap();
        let names: Vec<String> = (0..zip.len()).map(|i| zip.by_index(i).unwrap().name().to_string()).collect();
        assert!(names.iter().any(|n| n.ends_with(".xlsx")), "zip harus berisi xlsx: {names:?}");
        assert!(names.iter().any(|n| n == "MANIFEST.txt"), "zip harus berisi MANIFEST.txt: {names:?}");
    }

    #[tokio::test]
    async fn export_zip_requires_folder_param() {
        let state = test_state();
        let router = router(state.clone());
        let (status, _, _) = get_bytes(router, "/api/v1/export.zip").await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn printers_endpoint_lists_without_error() {
        let state = test_state();
        let router = router(state.clone());
        let (status, body) = get(router, "/api/v1/printers").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.get("printers").and_then(|v| v.as_array()).is_some());
    }
}
