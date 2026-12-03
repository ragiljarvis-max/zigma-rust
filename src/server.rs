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

/// Router lengkap — paritas 1:1 dengan `app.register` di handlers.go.
pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/archives", get(handlers::list_archives).post(handlers::import_file))
        .route("/import", post(handlers::inspect_or_import_import))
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

    macro_rules! stub {
        ($name:ident, $($arg:tt)*) => {
            pub async fn $name($($arg)*) -> Response {
                err_json(StatusCode::NOT_IMPLEMENTED, "belum diimplementasikan (fase berikutnya)")
            }
        };
    }

    stub!(list_archives, State(_s): State<AppState>, Query(_q): Query<Value>);
    stub!(import_file, State(_s): State<AppState>, _req: axum::extract::Request);
    stub!(inspect_or_import_import, State(_s): State<AppState>, _req: axum::extract::Request);
    stub!(inspect_file, State(_s): State<AppState>, _req: axum::extract::Request);
    stub!(get_archive, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(patch_archive, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(soft_delete, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(rows, State(_s): State<AppState>, Path(_id): Path<i64>, Query(_q): Query<Value>);
    stub!(before_rows, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(summary, State(_s): State<AppState>, Path(_id): Path<i64>, Query(_q): Query<Value>);
    stub!(cells, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(set_cells, State(_s): State<AppState>, Path(_id): Path<i64>, _req: axum::extract::Request);
    stub!(lock_true, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(lock_false, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(duplicate, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(restore, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(hard_delete, State(_s): State<AppState>, Path(_id): Path<i64>);
    stub!(download_zgb, State(_s): State<AppState>, Path(_id): Path<i64>);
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
