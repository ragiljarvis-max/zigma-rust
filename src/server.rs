//! server.rs — router axum: rute API 1:1 dengan Go + SPA handler untuk web/.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, Query, State};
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

/// serve_archive_summary: susun respons ringkasan arsip (port serveSummary di
/// handlers.go, tanpa what-if). Dipakai /import, /summary, /duplicate, /restore.
pub fn serve_archive_summary(s: &AppState, id: i64) -> Response {
    let ar = match s.st.archive(id) {
        Ok(a) => a,
        Err(_) => return err_json(StatusCode::NOT_FOUND, "arsip tidak ditemukan"),
    };
    let raw = match s.st.rows(id) {
        Ok(r) => r,
        Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };
    let mut params = s.st.params_for(id).unwrap_or_default();
    // scope sel berdasarkan pilihan cell tersimpan.
    let selected: Vec<String> = serde_json::from_str(&ar.cell_selection).unwrap_or_default();
    let scoped = !selected.is_empty();
    params = params.scope_cells(&selected);
    let computed = crate::calc::compute(&crate::importer::to_inputs(&raw.iter().map(|r| r.to_importer_row()).collect::<Vec<_>>()), &params);
    let summary = crate::calc::compute_summary(&computed, &params.flatten_cell_profiles());
    // daftar mismatch teratas (maks 8).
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
            "whatif": false,
            "mismatches": mismatches,
            "mismatch_pct": mismatch_pct,
            "capacity_scoped": scoped,
            "capacity_known": summary.capacity_known,
        }),
    )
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
        serve_archive_summary(&s, id)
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
    pub async fn list_archives(State(s): State<AppState>, Query(q): Query<Value>) -> Response {
        let include_trash = q.get("trash").and_then(|v| v.as_str()).map(|v| v == "1" || v == "true").unwrap_or(false);
        match s.st.list_archives(include_trash) {
            Ok(list) => write_json(StatusCode::OK, json!({ "archives": list })),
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
        let raw = match s.st.rows(id) {
            Ok(r) => r,
            Err(e) => return err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        };
        let params = s.st.params_for(id).unwrap_or_default();
        let computed = crate::calc::compute(&crate::importer::to_inputs(&raw.iter().map(|r| r.to_importer_row()).collect::<Vec<_>>()), &params);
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
    pub async fn summary(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        serve_archive_summary(&s, id)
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

    /// cells: GET /api/v1/archives/{id}/cells — daftar cell unik.
    pub async fn cells(State(s): State<AppState>, Path(id): Path<i64>) -> Response {
        match s.st.cells(id) {
            Ok(list) => write_json(StatusCode::OK, json!({ "cells": list })),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
    }

    /// set_cells: PUT /api/v1/archives/{id}/cells — simpan pilihan cell.
    pub async fn set_cells(State(s): State<AppState>, Path(id): Path<i64>, axum::Json(body): axum::Json<Value>) -> Response {
        let cells: Vec<String> = body
            .get("cells")
            .and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect())
            .unwrap_or_default();
        match s.st.set_cell_selection(id, &cells) {
            Ok(()) => write_json(StatusCode::OK, json!({ "ok": true, "cells": cells })),
            Err(e) => err_json(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        }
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

    // ── stub FASE 3-4 (belum diport) ──────────────────────────────────────
    macro_rules! stub {
        ($name:ident, $($arg:tt)*) => {
            pub async fn $name($($arg)*) -> Response {
                err_json(StatusCode::NOT_IMPLEMENTED, "belum diimplementasikan (fase berikutnya)")
            }
        };
    }

    stub!(soft_delete, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(patch_archive, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(lock_true, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(lock_false, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(duplicate, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(restore, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(hard_delete, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(restore_upload, State(_s): State<AppState>, _req: axum::extract::Request);
    stub!(list_backups, State(_s): State<AppState>);
    stub!(create_backup, State(_s): State<AppState>);
    stub!(export_xlsx, State(_s): State<AppState>, Query(_q): Query<Value>);
    stub!(export_folder_zip, State(_s): State<AppState>, Query(_q): Query<Value>);
    stub!(export_csv, State(_s): State<AppState>, Query(_q): Query<Value>);
    stub!(chart_xlsx, State(_s): State<AppState>, Query(_q): Query<Value>);
    stub!(get_params, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(put_params, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(get_prefs, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(put_prefs, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(formulas, State(_s): State<AppState>, Path(_id): Path<i64>, Query(_q): Query<Value>);
    stub!(list_profiles, State(_s): State<AppState>);
    stub!(create_profile, State(_s): State<AppState>, _req: axum::extract::Request);
    stub!(update_profile, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(delete_profile, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(clone_profile, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(destroy_all_rng, State(_s): State<AppState>);
    stub!(audit, State(_s): State<AppState>);
    stub!(series, State(_s): State<AppState>, Query(_q): Query<Value>);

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

    pub async fn report_text(State(_s): State<AppState>, Query(_q): Query<Value>) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
    pub async fn report_xlsx(State(_s): State<AppState>, Query(_q): Query<Value>) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
    pub async fn report_plain_xlsx(State(_s): State<AppState>, Query(_q): Query<Value>) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
    pub async fn report_pdf(State(_s): State<AppState>, Query(_q): Query<Value>) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
    pub async fn report_test_text(State(_s): State<AppState>, Query(_q): Query<Value>) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
    pub async fn printers(State(_s): State<AppState>) -> Response {
        match crate::print::list_printers() {
            Ok(list) => write_json(StatusCode::OK, json!({"printers": list, "default": crate::print::default_printer()})),
            Err(e) => write_json(StatusCode::OK, json!({"printers": [], "error": e.to_string()})),
        }
    }
    pub async fn report_print(State(_s): State<AppState>, _req: axum::extract::Request) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
    pub async fn report_test_print(State(_s): State<AppState>, _req: axum::extract::Request) -> Response {
        err_json(StatusCode::NOT_IMPLEMENTED, "fase 4")
    }
}

#[derive(Serialize)]
pub struct _Unused {
    _p: (),
}
