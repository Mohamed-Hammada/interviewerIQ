# InterviewIQ — Java Technical Interview Studio

A **100% local-first, offline-capable, bilingual (Arabic RTL & English LTR)** technical interview studio for evaluating **Java Backend Developers, Senior Engineers, Technical Leads, and Software Architects** — built to separate genuine causal understanding from memorized definitions.

- **Backend**: Rust (`axum` + bundled `rusqlite` SQLite WAL + ANSI SQL migrations + deterministic graph & scoring engine)
- **Frontend**: Executive Dark/Light HTML5 + CSS3 Logical Properties + Vanilla ES6 Modules (zero CDN dependencies, instant RTL/LTR mirroring)

---

## Quick Start on Windows (3 Commands)

```powershell
cd d:\hamada\InterviewIQ-Java
cargo test
cargo run
```

Then open **`http://127.0.0.1:8080`** in your browser.

- **SQLite Database**: `data/interview.db` (created automatically with `PRAGMA foreign_keys = ON` and `WAL` mode).
- **Startup Backups**: Automatically copies `data/interview.db` to `backups/interview-YYYYMMDD-HHMMSS.db` on startup and retains the last **7** backups.
- **Custom Port / Data Folder**:
  ```powershell
  $env:PORT="8090"; $env:DATA_DIR="D:\custom-data"; cargo run
  ```

---

## Key Capabilities

1. **Understanding vs. Memorization Design**:
   - Situation-based bilingual (`EN` + `AR`) prompts across all **14 taxonomy topics** + optional DevOps/OWASP modules.
   - Depth-Probe Ladder (`WHAT -> WHY -> WHAT IF (Twist Probe) -> HOW TO VERIFY -> WHEN NOT TO USE`).
   - Interactive Knowledge-Point tri-state checklist (`Hit` / `Partial` / `Missed`) and Memorization Red-Flag detector.
2. **Deterministic Adaptive Engine (`src/engine.rs`)**:
   - Pure function `suggest_next(session_state, bank)` with zero randomness and zero external AI calls.
   - Ranks top 3 next questions with explicit reasons across all 7 outcomes (`EXCEPTIONAL`, `STRONG`, `CORRECT`, `PARTIAL`, `MEMORIZED`, `INCORRECT`, `NO_ANSWER`), tracks topic ceilings, detects 2-failure topic closure, prevents repeats, and rotates subtopics after 3 consecutive questions.
3. **Candidate Screen-Share Mode**:
   - One-click **Candidate View** hides all interviewer hints, red flags, knowledge points, and scores so you can share your window safely.
4. **Specialized Senior/Lead/Architect Modules**:
   - **6-Stage Business Domain Assessment** with `{project}` and `{main_entity}` placeholder interpolation + **Payments/FinTech Deep Extension** (double-entry ledger, Cash-In/Out, P2P/P2M, double-spend races, unknown-timeout state machine, T+1 reconciliation).
   - **9-Criteria System Design & Technical Leadership Rubric** + **Staged Production Incident Simulations** (`scenario_steps` clue reveal).
5. **Fairness & Bias Isolation (`src/scoring.rs`)**:
   - Collects zero demographic attributes and supports one-click cascade candidate erasure.
   - **Communication (1–6)** and **Interviewer Feeling Score (1–10)** are stored separately and **never** mixed into the Technical Score; triggers a neutral *"Review the evidence"* banner when feeling and technical evidence diverge.
6. **Evidence-Linked Bilingual Reports**:
   - Exports in **English (`LTR`)** or **Arabic (`RTL`)** as **Print/PDF-ready HTML**, **Markdown**, **JSON**, and **CSV**.

---

## Documentation Index
- [`PROJECT_MAP.md`](PROJECT_MAP.md) — Live system flow & component map
- [`ARCHITECTURE.md`](ARCHITECTURE.md) — Layered design, ERD, and PostgreSQL migration guide
- [`QUESTION-AUTHORING-GUIDE.md`](QUESTION-AUTHORING-GUIDE.md) — YAML schema, validation rules, and bilingual style guide
- [`USER-GUIDE.md`](USER-GUIDE.md) — Running an end-to-end technical interview
- [`DECISIONS.md`](DECISIONS.md) & [`docs/stage0/`](docs/stage0/) — Legacy question bank audit & architectural decisions
