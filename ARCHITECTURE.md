# Architecture & PostgreSQL Portability Guide (`ARCHITECTURE.md`)

## 1. Layered Module Boundaries

The application enforces strict separation between pure domain logic, persistence, and HTTP/UI presentation:

```mermaid
flowchart LR
    UI["Offline SPA (static/index.html, styles.css, app.js)"] <--> API["Axum REST Layer (src/routes.rs)"]
    API --> Engine["Pure Adaptive Engine (src/engine.rs)"]
    API --> Scoring["Pure Scoring & Confidence Engine (src/scoring.rs)"]
    API --> Validator["Graph & Schema Validator (src/validator.rs)"]
    API --> Report["Bilingual Exporters MD/HTML/JSON/CSV (src/report.rs)"]
    API --> Importer["Idempotent Loader & Versioning (src/importer.rs)"]
    Importer & API --> DB["SQLite WAL + FK Pool & Backup Rotator (src/db.rs)"]
```

- **`src/engine.rs` & `src/scoring.rs` have ZERO database or HTTP dependencies**: Both operate strictly on plain Rust structs, making every branch deterministically unit-testable in milliseconds.
- **Immutable Question Snapshots**: Editing any question in the UI creates a new row in `question_version` (`version_num + 1`) and updates `question.current_version_id`. Every `session_question` stores both `question_version_id` and `snapshot_json`, guaranteeing past interviews never mutate when questions are updated or soft-retired.

## 2. Database Schema & PostgreSQL Migration Path

All DDL across [`migrations/V1__initial_schema.sql`](migrations/V1__initial_schema.sql) through `migrations/V9__interview_time_management.sql` adheres to portable ANSI SQL:
- Application-generated UUIDv4 `TEXT` primary keys (no SQLite `AUTOINCREMENT` or `rowid`).
- UTC ISO-8601 `TEXT` timestamps.
- Strictly additive, non-destructive migrations (`V1` core schema, `V2` multi-tenancy, `V3` IAM/RBAC/audit, `V4` multi-company memberships, `V5` blueprints/evidence/panels, `V6` encrypted AI config/positions/modes, `V7` tenant settings & question isolation, `V8` blueprint provenance & editing, `V9` persistent interview & per-question timing).
- **Current Persistence**: Single-node bundled SQLite in `WAL` mode with `PRAGMA foreign_keys = ON` and automatic 7-snapshot startup backup rotation in `backups/`.

## 3. Backup, Restore & Data Retention Operations

- **Backup**: Automatically created on every startup (`backups/interview-YYYYMMDD-HHMMSS.db`, 7-file rotation). For hot backups while running, use SQLite's online backup API or `sqlite3 data/interview.db ".backup backups/manual.db"`.
- **Restore**: Stop the server, delete stale `data/interview.db-wal` / `data/interview.db-shm` sidecar files, copy the chosen snapshot to `data/interview.db`, and start the server.
- **Data Retention**: No candidate data leaves the host unless an administrator explicitly configures a cloud AI provider (`openai` / `gemini`) in Settings → AI Provider. Candidate deletion cascades to sessions and evaluations; `audit_log` entries are retained for tenant security accountability.

### Moving to PostgreSQL Later
1. Apply `migrations/V1__initial_schema.sql` through `V9` to PostgreSQL 15+ (adapting SQLite `ALTER TABLE` syntax if consolidating into a fresh baseline).
2. Export your live question bank via `GET /api/questions/export?format=yaml` (or sync `question-bank/*.yaml`).
3. Swap the `rusqlite` connection adapter in `src/db.rs` for `sqlx::PgPool` using positional `$1` parameters.
