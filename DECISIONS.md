# Architectural Decisions Log (`DECISIONS.md`)

1. **Backend Language & Runtime — Rust (`axum` + `rusqlite` bundled) over Spring Boot**:
   - *Context*: User explicitly granted full Tech Lead autonomy and recommended Rust backend + beautiful HTML/CSS UI/UX. `rustc 1.97.1` and `cargo` are installed natively on the machine, whereas system `PATH` pointed to Java 8 by default.
   - *Decision*: Build the backend in Rust with `axum` and `rusqlite` (`bundled` feature) and a crafted offline HTML5/CSS3/ES6 frontend.
   - *Reason*: Compiles into a single fast executable with embedded SQLite, zero JVM/PATH version friction, ultra-fast deterministic graph/adaptive tests, and rich modern UI/UX without a brittle Node bundler.
2. **Database Portability — ANSI SQL + Application UUIDs**:
   - *Decision*: Use `TEXT` UUIDv4 primary keys, ISO-8601 UTC timestamps, normalized child tables (`question_version`, `question_text`, `knowledge_point`, `question_link`), `PRAGMA foreign_keys=ON`, and `WAL` mode.
   - *Reason*: Preserves 1:1 compatibility with PostgreSQL while keeping v1 zero-setup on a single `data/interview.db` file.
3. **Immutable Question Versioning**:
   - *Decision*: Editing a question creates a new `question_version` record and updates `question.current_version_id`; every `session_question` stores both `question_version_id` and `snapshot_json`.
   - *Reason*: Guarantees historical interview reports never change or break when questions are edited or retired.
4. **Strict Separation of Technical Competence, Communication, and Interviewer Feeling**:
   - *Decision*: `communication_rating` (1–6) and `feeling_score` (1–10) are stored in separate columns and excluded from `technical_score` math. A neutral divergence notice triggers whenever `feeling >= 8 && technical < 3.0` or `feeling <= 4 && technical > 4.5`.
   - *Reason*: Prevents charisma bias from inflating technical scores while still giving the human interviewer full decision authority.
