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
use axum::Router;
use std::path::Path;
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

pub fn build_app(pool: DbPool, static_dir: &Path) -> Router {
    let index_file = static_dir.join("index.html");
    let serve_static = ServeDir::new(static_dir).not_found_service(ServeFile::new(index_file));

    routes::api_router(pool)
        .fallback_service(serve_static)
        .layer(CorsLayer::permissive())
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
