pub mod ai;
pub mod blueprint;
pub mod db;
pub mod engine;
pub mod error;
pub mod iam;
pub mod importer;
pub mod models;
pub mod report;
pub mod routes;
pub mod scoring;
pub mod validator;

use crate::db::DbPool;
use crate::error::AppResult;
use crate::importer::{import_questions_into_db, load_bank_dir};
use axum::http::{header, HeaderName, HeaderValue, Method};
use axum::Router;
use std::path::Path;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

pub fn build_app(pool: DbPool, static_dir: &Path) -> Router {
    let index_file = static_dir.join("index.html");
    let serve_static = ServeDir::new(static_dir).not_found_service(ServeFile::new(index_file));

    let allowed_origins: Vec<HeaderValue> = std::env::var("INTERVIEWIQ_CORS_ORIGINS")
        .unwrap_or_else(|_| "http://127.0.0.1:8080,http://localhost:8080".to_string())
        .split(',')
        .filter_map(|s| HeaderValue::from_str(s.trim()).ok())
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            HeaderName::from_static("x-company-id"),
        ]);

    routes::api_router(pool)
        .fallback_service(serve_static)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
}

pub fn bootstrap_bank(pool: &DbPool, bank_dir: &Path) -> AppResult<usize> {
    let questions = load_bank_dir(bank_dir)?;
    if questions.is_empty() {
        return Ok(0);
    }
    let mut conn = pool.conn.lock().unwrap();
    // Idempotent startup load: inserts new questions without bumping version numbers on unchanged files
    let report = import_questions_into_db(&mut conn, &questions, false)?;
    tracing::info!(
        loaded = report.question_count,
        warnings = report.warnings.len(),
        "Validated and synchronized YAML question bank"
    );
    Ok(report.question_count)
}
