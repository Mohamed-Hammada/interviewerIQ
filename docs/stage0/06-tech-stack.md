# Stage 0 — 06. Final Tech Stack & Architecture

## 1. Selected Stack (Approved User Flexibility: Rust Backend + Bespoke Modern HTML/CSS/JS UI)

| Layer | Technology | Version | Reason |
|---|---|---|---|
| **Backend Runtime** | **Rust** (`rustc` / `cargo`) | 1.97.1 | Installed locally; zero GC pauses, single self-contained native binary, strict compile-time safety for the adaptive engine & scoring logic |
| **Web Framework** | **Axum + Tower-HTTP** | 0.7 / 0.5 | Ergonomic typed REST handlers, static asset serving, zero boilerplate |
| **Database** | **SQLite (`rusqlite` bundled)** | 0.32 (SQLite 3.46+) | Single file `data/interview.db`, zero external DB server, `PRAGMA foreign_keys = ON`, `WAL` mode, automatic 7-file backup rotation in `backups/` |
| **Migrations** | **Versioned SQL Runner (`migrations/V1__initial_schema.sql`)** | Standard ANSI SQL | Tracks checksums & applied timestamps in `schema_migrations`; 100% portable to PostgreSQL |
| **Serialization & Bank Files** | `serde`, `serde_yaml`, `serde_json`, `csv` | Latest stable | Fast YAML/JSON/CSV question-bank validation, idempotent import, and report export |
| **Frontend UI/UX** | **Bespoke HTML5 + Modern CSS3 Logical Properties + Vanilla ES6 Modules** | Offline Local | Executive dark/light "Studio Cockpit" aesthetic, native RTL/LTR mirroring (`dir="rtl"` / `dir="ltr"`), zero CDN dependencies, zero Node build fragility, instant sub-10ms screen transitions |

## 2. Offline & Portability Guarantees
- **100% Offline**: No CDN links, no Google Fonts network requests, no external AI APIs. All stylesheets, SVG icons, and scripts live inside `static/`.
- **Single-Command Start**: `cargo run` starts the server on `http://127.0.0.1:8080` (configurable via `PORT` and `DATA_DIR`), runs backups, applies migrations, validates and imports `question-bank/*.yaml`.
- **PostgreSQL Migration Path**: Replace `rusqlite` connection pool with `sqlx::PgPool` and run the exact same `migrations/V1__initial_schema.sql` against PostgreSQL.
