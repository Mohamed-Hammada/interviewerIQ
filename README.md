# InterviewIQ — Intelligent Technical Hiring & Assessment Platform

**Hire Engineers Based on Evidence, Not Memorization.**

InterviewIQ is a **bilingual (Arabic RTL & English LTR)** technical hiring intelligence platform designed for **Software & FinTech Engineering Teams** to evaluate Java Backend Developers, Senior Engineers, Technical Leads, and Software Architects — measuring genuine causal understanding, problem-solving, and production ownership.

- **Deployment Model**: **Interviewer-Led Modular Monolith** (`Rust + axum + bundled SQLite WAL`, zero CDN dependencies) supporting both **Local-First / Offline** use and single-node **Multi-Tenant Team** workspaces with IAM, RBAC, multi-company memberships, and security audit trails. *(Note: Current persistence is SQLite WAL; horizontal multi-node PostgreSQL SaaS scaling is a future phase documented in [`ARCHITECTURE.md`](ARCHITECTURE.md).)*
- **Frontend**: Executive Dark/Light HTML5 + CSS3 Logical Properties + Vanilla ES6 SPA (instant Arabic RTL / English LTR mirroring + isolated leak-free Candidate Window).

---

## Product Editions & Architecture

| Edition | Target Audience | Core Capabilities |
|---|---|---|
| **Local / Community** | Individual Technical Interviewers | Offline SQLite studio, adaptive questioning, bilingual EN/AR bank, separate Candidate Window, PDF/MD/JSON/CSV evidence reports |
| **Team Edition (SaaS)** | Software & FinTech Engineering Teams | Multi-tenant workspaces, IAM (`Admin` / `Interviewer` / `Viewer` RBAC), JD → Interview Blueprints, Structured Evidence Engine, Interviewer Calibration, Multi-Interviewer Panels & Blind Debrief |
| **Enterprise Edition** | Multi-Org Departments & Agencies | Multi-company IAM memberships & cross-company Executive Dashboard filtering, Security Audit Logs, custom Domain Assessment Packs (Banking/Payments, Cloud, E-Commerce) |

---

## Quick Start (Windows — 3 Commands)

```powershell
cd d:\hamada\InterviewIQ-Java
cargo test
cargo run
```

Then open **`http://127.0.0.1:8080`** in your browser.

### Seeded Demo Accounts (Acme Engineering)
- **Company Admin (Multi-Company)**: `admin@acme.dev` / `Admin123!` *(access to Acme Engineering + Orbit Cloud Systems)*
- **Interviewer**: `interviewer@acme.dev` / `Interviewer123!`
- **Hiring Manager (Viewer)**: `viewer@acme.dev` / `Viewer123!`

- **SQLite Database**: `data/interview.db` (`PRAGMA foreign_keys = ON`, `WAL` mode, additive migrations `V1`–`V9` applied automatically).
- **Production / Remote Deployment Env Vars**:
  - `HOST=0.0.0.0` (defaults to `127.0.0.1`; non-loopback hosts automatically disable demo credentials unless `ALLOW_DEMO_IN_REMOTE=true`)
  - `INTERVIEWIQ_MASTER_KEY` (AES-256-GCM master key for encrypting stored AI API keys at rest)
  - `INTERVIEWIQ_CORS_ORIGINS` (comma-separated allowed origins; defaults to loopback `http://127.0.0.1:8080,http://localhost:8080`)
  - `DISABLE_DEMO_SEED=true` (disables demo account creation)
- **Backup, Restore & Data Retention**:
  - **Automatic Startup Backups**: Copies `data/interview.db` to `backups/interview-YYYYMMDD-HHMMSS.db` on startup and retains the last **7** snapshots.
  - **Restore Procedure**: Stop the `interview-iq` process, remove `data/interview.db-wal` and `data/interview.db-shm` if present, copy the desired `backups/interview-*.db` snapshot over `data/interview.db`, and restart `interview-iq`.
  - **Data Retention & Privacy**: All candidate records, interview notes, and AI configs reside locally under `DATA_DIR` (`data/` and `backups/`). Deleting a candidate (`DELETE /api/candidates/:id`) cascades across their sessions and evaluations; audit logs (`audit_log`) retain operational actor/action records for accountability. Exports use authenticated Bearer downloads (never query-string tokens in UI links) and prepend a UTF-8 BOM on CSV/Markdown so Arabic text opens cleanly in Excel and Windows editors.
- **Custom Port / Data Folder**:
  ```powershell
  $env:PORT="8090"; $env:DATA_DIR="D:\custom-data"; cargo run
  ```

---

## Key Capabilities

1. **AI-Powered Job Description → Interview Blueprint & Deterministic Coverage Gap Detector (`src/blueprint.rs`, `src/ai.rs`)**:
   - Uses your configured AI provider (`Ollama` / `OpenAI-compatible` / `Gemini`) to interpret competencies, seniority, responsibilities, and rationale while validating every requirement deterministically against your live Question Bank.
   - Explicitly flags **Coverage Gaps** where the bank lacks questions and falls back honestly to deterministic bank validation (`ai_powered: false`) when AI is disabled or unreachable.
   - Includes **Static Code Review & Diff** (non-executing, zero untrusted server execution) and optional browser **Interviewer Voice Dictation** (`ar-EG` / `en-US`).
2. **Understanding vs. Memorization & Deterministic Adaptive Engine (`src/engine.rs`)**:
   - Situation-based bilingual (`EN` + `AR`) prompts across core Java/Spring/DB/Microservices/Messaging/System Design/Leadership topics.
   - Depth-Probe Ladder (`WHAT -> WHY -> WHAT IF (Twist Probe) -> HOW TO VERIFY -> WHEN NOT TO USE`) with interactive Knowledge-Point tracking and Memorization Red-Flag detection.
   - Pure deterministic `suggest_next(session_state, bank)` with zero randomness, plus per-category sample question selection.
3. **Structured Candidate Evidence Engine**:
   - Links every score to concrete evidence: **Candidate Quote**, **Demonstrated vs. Missed KPs**, **Misconception Observed**, **Twist Probe Result**, and **Next Validation Probe** — rendered in Evidence Reports and bilingual exports.
4. **Interviewer Calibration (`GET /api/analytics/calibration`)**:
   - Compares interviewer scoring averages, standard deviation, and **Strict / Balanced / Lenient** tendencies against the company benchmark, plus topic spread alignment alerts (coaching-first, never punitive).
5. **Multi-Interviewer Panels & Blind Hiring Debrief**:
   - Assign multiple panelists (Java Core, System Design, FinTech/Business, Leadership) to one candidate.
   - **Server-side Blindness Enforcement**: Peer scores and recommendations stay masked until each panelist submits their independent scorecard, then unlock for a structured Final Hiring Debrief.
6. **Multi-Tenant SaaS IAM, RBAC & Executive Dashboard**:
   - Salted stretched SHA-256 passwords, revocable Bearer sessions, strict token-enforced tenant isolation, 3 RBAC roles (`admin`, `interviewer`, `viewer`), Security Audit Logs, and Multi-Company Dashboard filtering.
7. **Specialized Senior/Lead/Architect & Payments/FinTech Modules**:
   - 6-Stage Business Domain Assessment + **Payments/FinTech Deep Extension** (double-entry ledger, settlement, reconciliation, double-spend races), 9-Criteria System Design & Leadership Rubric, and Staged Production Incidents.
8. **Fairness & Bias Isolation (`src/scoring.rs`)**:
   - Zero demographic attributes; **Communication (1–6)** and **Interviewer Feeling Score (1–10)** are isolated from the Technical Score with neutral divergence alerts.

---

## Documentation Index
- [`PROJECT_MAP.md`](PROJECT_MAP.md) — Live system flow & component map
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — Layered design, ERD, and PostgreSQL migration guide
- [`QUESTION-AUTHORING-GUIDE.md`](QUESTION-AUTHORING-GUIDE.md) — YAML schema, validation rules, and bilingual style guide
- [`USER-GUIDE.md`](USER-GUIDE.md) — Running an end-to-end technical interview
- [`DECISIONS.md`](DECISIONS.md) & [`docs/stage0/`](docs/stage0/) — Legacy question bank audit & architectural decisions
