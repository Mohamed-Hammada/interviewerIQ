use interview_iq::{bootstrap_bank, build_app, db::DbPool};
use std::env;
use std::path::PathBuf;
use tokio::net::TcpListener;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "interview_iq=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let data_dir = env::var("DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("data"));
    let backup_dir = env::var("BACKUP_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("backups"));
    let migrations_dir = PathBuf::from("migrations");
    let bank_dir = PathBuf::from("question-bank");
    let static_dir = PathBuf::from("static");

    let pool = DbPool::init(&data_dir, &backup_dir, &migrations_dir)?;
    let count = bootstrap_bank(&pool, &bank_dir)?;
    tracing::info!(questions = count, db = %pool.db_path.display(), "Database & Question Bank ready");

    let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let is_remote = host != "127.0.0.1" && host != "localhost" && host != "::1";
    if is_remote
        && env::var("INTERVIEWIQ_MASTER_KEY")
            .unwrap_or_default()
            .trim()
            .is_empty()
    {
        tracing::warn!("Running on non-loopback HOST without INTERVIEWIQ_MASTER_KEY set! Set INTERVIEWIQ_MASTER_KEY and INTERVIEWIQ_CORS_ORIGINS for production deployments.");
    }
    let port: u16 = env::var("PORT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);
    let addr = format!("{host}:{port}");
    let app = build_app(pool, &static_dir);

    tracing::info!("InterviewIQ listening on http://{addr}");
    let listener = TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
