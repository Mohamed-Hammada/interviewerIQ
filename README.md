# InterviewIQ — Intelligent Technical Hiring & Assessment Platform

**Hire Engineers Based on Evidence, Not Memorization.**

InterviewIQ is a **bilingual (Arabic RTL & English LTR)** technical hiring intelligence platform designed for **Software & FinTech Engineering Teams** to evaluate Java Backend Developers, Senior Engineers, Technical Leads, and Software Architects — measuring genuine causal understanding, problem-solving, and production ownership.

- **Deployment Model**: **Hybrid** — runs 100% **Local-First / Offline** (`Rust + axum + bundled SQLite WAL`, zero CDN dependencies) and scales into a **Multi-Tenant SaaS Team & Enterprise Platform** with IAM, RBAC, multi-company workspaces, and security audit trails.
- **Frontend**: Executive Dark/Light HTML5 + CSS3 Logical Properties + Vanilla ES6 SPA (instant RTL/LTR mirroring + isolated leak-free Candidate Window).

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

- **SQLite Database**: `data/interview.db` (`PRAGMA foreign_keys = ON`, `WAL` mode, migrations `V1`–`V6` applied automatically).
- **Startup Backups**: Automatically copies `data/interview.db` to `backups/interview-YYYYMMDD-HHMMSS.db` on startup and retains the last **7** backups.
- **Custom Port / Data Folder**:
  ```powershell
  $env:PORT="8090"; $env:DATA_DIR="D:\custom-data"; cargo run
  ```

---

## Key Capabilities

1. **Job Description → Interview Blueprint & Coverage Gap Detector (`src/blueprint.rs`)**:
   - Paste a JD or upload `.txt`/`.md` to extract required competencies, target seniority, and matched Question Bank items.
   - Explicitly flags **Coverage Gaps** where the bank lacks questions (never pretends to cover what it doesn't) and applies the blueprint to a new interview plan in 1 click.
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
