# PROJECT_MAP.md — InterviewIQ (Java Technical Interview Assistant)

## [PRODUCT_VISION]
Local-first, 100% offline-capable, bilingual (Arabic RTL & English LTR), executive-grade web application built with a **Rust (`axum` + `rusqlite` bundled SQLite + standard SQL migrations + YAML/JSON/CSV engine)** backend and a **crafted bespoke HTML5 / CSS3 (logical properties, dark/light executive studio theme) / Vanilla ES6 Modular UI** frontend — zero CDN dependencies, single fast native executable, ~20 MB RAM footprint. Designed to help human technical interviewers evaluate Java Backend Developers, Senior Engineers, Tech Leads, and Software Architects by separating genuine engineering understanding from memorized definitions.

---

## [SYSTEM_FLOW]
1. **Startup & Auto-Maintenance (`src/db.rs` & `src/startup.rs`)**
   - Rotate SQLite backup (`data/interview.db` -> `backups/interview-YYYYMMDD-HHmmss.db`, keeping last 7).
   - Open SQLite with `PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL;` and run versioned standard-SQL migrations (`migrations/V1__initial_schema.sql`) tracked in `schema_migrations` (100% PostgreSQL-portable standard SQL).
   - Seed default interviewer, role templates (`backend`, `senior`, `lead`, `architect`), domain templates (`generic`, `payments`, `ecommerce`, `healthcare`, `telecom`, `logistics`), and configurable `app_setting` thresholds.
   - Validate & idempotently import `question-bank/*.yaml` via `BankValidator` (EN/AR presence, Level 2+ twist probe, no "What is/Define" in Level 2+, link resolution, cycle detection, unique IDs).
2. **Pre-Interview Setup (`Dashboard` -> `Start New Interview`)**
   - Interviewer toggles UI & question display mode (`EN` / `AR` / `BOTH`), selects Dark/Light theme, and creates/picks a Candidate (fairness-first minimal data only: name/alias, target role, notes — zero demographic bias fields; full cascade delete supported).
   - Chooses Role Profile (`backend` L2 start, `senior` L3 start, `lead`/`architect` L3 core + L4–5 system design/leadership) with customizable topic selection, weights, starting levels, time budget, and Domain Template.
   - Backend initializes `interview_session` and `session_topic` cursors.
3. **Active Interview Cockpit (`Active Interview` & `Candidate Screen-Share View`)**
   - **Header**: Live interview & question timer, candidate & target seniority badge, topic progress bar, current topic ceiling & level badge, language display toggle (`EN` | `AR` | `Split EN/AR`), and one-click **Candidate View** modal/mode (displays ONLY clean question text, scenario, and revealed incident clue — hiding all hints, indicators, and scores for screen sharing).
   - **Question Card**: Bilingual situation-based prompt & scenario, LTR code blocks, progressive **Staged Incident Runner** (`scenario_steps` clue reveal + candidate observation log for production incident simulations), **Depth-Probe Ladder** (`WHAT` -> `WHY` -> `WHAT IF / Twist Probe` -> `HOW TO VERIFY` -> `WHEN NOT TO USE`), collapsible Hints, Expected Knowledge Points, and **Memorization vs Understanding Signs** interactive checklist.
   - **Evaluation & Adaptive Next Step**:
     - Outcome buttons (`1: EXCEPTIONAL`, `2: STRONG`, `3: CORRECT`, `4: PARTIAL`, `5: MEMORIZED`, `6: INCORRECT`, `7: NO_ANSWER`) + keyboard shortcuts.
     - Score (`1 Poor`, `2 Weak (Memorized)`, `3 Basic`, `4 Good`, `5 Strong`, `6 Expert`).
     - Optional 1–6 dimension ratings (`Practical Understanding`, `Problem-Solving`, `Depth`, `Communication` — strictly isolated from technical score).
     - Memorization flag (`none`, `suspected`, `confirmed`), Knowledge-Point status toggles (`hit`, `partial`, `missed`), hints count, and debounced autosaving interviewer notes.
   - **Pure Deterministic Engine (`src/engine.rs`)**: `suggest_next(session_state, bank)` returns up to 3 ranked suggestions with human-readable reasons (e.g., *"Probes missed knowledge point: kp-visibility"*), updates topic ceiling & closure alerts, alongside quick `Easier` / `Harder` buttons, full Bank Search drawer, and `Ad-Hoc Question` capture.
4. **Specialized Assessment Modules (`Business Domain` & `System Design / Leadership`)**
   - **Business Domain**: 6 structured stages (`Context`, `Entities & Flow`, `Rules & Edge Cases`, `Failure & Consistency`, `Integrations`, `Contribution Verification`) dynamically interpolating `{project}` and `{main_entity}` + deep **Payments/FinTech Extension** (double-entry ledger, Cash-In/Out, P2P/P2M, idempotency, reconciliation, unknown timeout state machine). Produces standalone Business Understanding Score + Confidence.
   - **System Design & Leadership**: 9-dimension System Design Rubric (1–6 per criterion: requirements, estimation, high-level design, data model, scaling, failure handling, trade-offs, observability, security), Architecture trade-offs, Leadership scenarios, and Staged Incident Simulations.
5. **Wrap-Up, Scoring & Evidence-Linked Reports (`Interview Reports`)**
   - Interviewer records **Interviewer Feeling Score (1–10)** (stored separately, never mixed into math; triggers neutral *"Review the evidence"* divergence banner when feeling >= 8 & tech < 3.0, or feeling <= 4 & tech > 4.5) and **Final Recommendation** (`Strong Hire`, `Hire`, `Maybe / Additional Interview`, `No Hire`) with mandatory written rationale.
   - `src/scoring.rs` computes topic scores, ceilings, confidence (`High`, `Medium`, `Low` with explicit reason), weighted technical score, separate communication score, business/system-design/leadership/problem-solving scores, and rule-based **Recommended Role Level** with evidence trace.
   - Generates bilingual (`EN` or `AR`) evidence-linked reports and exports as **Markdown (`.md`)**, **Print-friendly HTML (`.html` / Save as PDF)**, **JSON (`.json`)**, and **CSV (`.csv`)**.
6. **Question Bank & Topic Management (`Question Bank`, `Topics`, `Settings`)**
   - Side-by-side EN/AR question editor with immutable versioning (`question_version` snapshots preserve historical interviews), link relationship editor (`followup`, `easier`, `harder`, `probe`, `alternative`), custom topic/subtopic creation, duplicate detector, `draft` / `needs_verification` / `ar_needs_review` filters, one-click `Mark Reviewed`, YAML/JSON/CSV import & export with validation feedback, and Settings + Formula Help screen.

---

## [COMPLETED_COMPONENTS]
- Workspace & external read-only interview notes audit (`additional.md`, `challenges.md`, `musula.md`, `nigeria.md`, `workfall second interview.md`, and `Question Bank v1 (Draft)`).
- Source files preserved in `docs/stage0/source-copy/` and full 98-item audit table generated in `docs/stage0/inventory.csv`.
- `STAGE0_DOCS`: Completed `docs/stage0/01`..`06`, `schema-draft.sql`, `DECISIONS.md`, and `PROGRESS.md`.
- `RUST_BACKEND_DB`: `Cargo.toml`, `src/db.rs` (SQLite bundled, WAL + `foreign_keys=ON`, 7-backup rotation, standard ANSI SQL `migrations/V1__initial_schema.sql`, role/domain/settings seeders).
- `ADAPTIVE_ENGINE_AND_SCORING`: Pure deterministic `src/engine.rs` (`suggest_next`, 7 outcomes, ceiling & closure logic, missed KP probing, subtopic rotation) and `src/scoring.rs` (topic/section scores, confidence rules, feeling divergence detector, recommended role level).
- `REST_API_AND_REPORTS`: Complete Axum API (`src/routes.rs`, `src/report.rs`) including Question Bank CRUD/versioning/review/import/export, Candidate history & cascade delete, Active Session & Staged Incident APIs, 6-stage Business Domain + Payments API, System Design & Leadership Rubric API, and bilingual MD/HTML/JSON/CSV report exporters.
- `BANK_VALIDATOR_AND_YAML`: Authored 8 bilingual YAML question-bank files (`question-bank/01`..`08`) covering all 14 taxonomy topics + optional extras + staged incident simulations.
- `BILINGUAL_FRONTEND_UI` & `BANK_MANAGEMENT_SETTINGS_UI`: Completed 100% offline local HTML5/CSS3/ES6 Executive Cockpit (`static/index.html`, `static/css/styles.css`, `static/js/i18n.js`, `static/js/app.js`) with RTL/LTR mirroring, Candidate Screen-Share View, Staged Incident Runner, 6-stage Business Domain + Payments UI, 9-criteria System Design & Leadership Rubric, side-by-side EN/AR Question Editor with immutable versioning, YAML/JSON/CSV import/export, and bilingual Reports.
- `E2E_VERIFICATION_AND_DOCS`: Passed full automated Rust test suite (`tests/full_suite.rs` — 6/6 integration & unit suites passing), verified live E2E workflow in internal browser across EN (`LTR`) and AR (`RTL`) with 0 console/page errors, and authored [`README.md`](README.md), [`ARCHITECTURE.md`](ARCHITECTURE.md), [`QUESTION-AUTHORING-GUIDE.md`](QUESTION-AUTHORING-GUIDE.md), and [`USER-GUIDE.md`](USER-GUIDE.md).

---

## [ORPHANS & PENDING]
*(Empty — all planned features, integrations, tests, and documentation are complete and verified.)*
