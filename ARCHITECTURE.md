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

All DDL in [`migrations/V1__initial_schema.sql`](migrations/V1__initial_schema.sql) adheres to portable ANSI SQL:
- Application-generated UUIDv4 `TEXT` primary keys (no SQLite `AUTOINCREMENT` or `rowid`).
- UTC ISO-8601 `TEXT` timestamps.
- Normalized relational tables (`topic`, `subtopic`, `question`, `question_version`, `question_text`, `knowledge_point`, `question_link`, `question_tag`, `candidate`, `interview_template`, `domain_template`, `interview_session`, `session_topic`, `session_question`, `answer_evaluation`, `answer_knowledge_point_result`, `interviewer_note`, `business_assessment`, `system_design_assessment`, `score_snapshot`, `report_export`, `app_setting`).

### Moving to PostgreSQL Later
1. Apply `migrations/V1__initial_schema.sql` directly to PostgreSQL 15+ via `psql -f migrations/V1__initial_schema.sql` or Flyway/SQLx.
2. Export your live question bank via `GET /api/questions/export?format=yaml` (or sync `question-bank/*.yaml`).
3. Swap the `rusqlite` connection adapter in `src/db.rs` for `sqlx::PgPool` using the identical SQL statements (`?1` -> `$1`).
