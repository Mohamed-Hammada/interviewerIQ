# InterviewIQ — Implementation Reality Audit Report

- **Repository**: `d:\hamada\InterviewIQ-Java` (`https://github.com/Mohamed-Hammada/interviewerIQ`)
- **Audit Date**: 2026-12-17
- **Audited Commit Baseline**: `6c89691` (`master`)
- **Methodology**: Direct source-code tracing (`Frontend -> API -> Business Logic -> SQLite -> Response -> Frontend`), migration verification (`V1`–`V6`), and executable test execution (`cargo test`).

---

## 1. Feature-by-Feature Reality Audit Matrix (22 Mandatory Features)

Status legend: `VERIFIED` | `PARTIALLY IMPLEMENTED` | `UI ONLY` | `API ONLY` | `NOT IMPLEMENTED` | `BROKEN` | `NOT TESTABLE`

| # | Feature | Status | Code / API / Frontend / DB Evidence | Test Case & Result |
|---|---|---|---|---|
| 1 | **Adaptive interview engine** | **VERIFIED** | `src/engine.rs::suggest_next`, `src/routes.rs::evaluate_session_question`, `static/js/app.js::submitEvaluation`, `V1` `session_topic` + `session_question` | `test_adaptive_engine_outcomes_ceiling_closure_and_no_repeats` — **PASS** |
| 2 | **Dynamic AI follow-up generation** | **VERIFIED** | `src/ai.rs::invoke_json_completion`, `POST /api/ai/followup` (`src/routes.rs:4280`), `static/js/app.js::runCockpitAiFollowup` (`openCockpitAiAssistModal`), `V6` `company_ai_config` | `test_v6_ai_provider_mock_server_positions_modes_and_compare` (local mock OpenAI HTTP server + disabled-provider 400 check) — **PASS** *(live cloud/Ollama requires user key/daemon)* |
| 3 | **AI answer evaluation** | **VERIFIED** | `POST /api/ai/evaluate-draft` (`src/routes.rs:4322`), `static/js/app.js::runCockpitAiEvalDraft` + `applyAiDraftToEvidence` (strictly Human-in-the-Loop, deterministic score unchanged) | `test_v6_ai_provider_mock_server_positions_modes_and_compare` — **PASS** |
| 4 | **JD → Interview Blueprint** | **PARTIALLY IMPLEMENTED** *(1 broken UI hook found & fixed below)* | `src/blueprint.rs::analyze_job_description` (**rule-based keyword matcher, NOT AI-powered**), `POST /api/blueprints/analyze`, `V5` `jd_blueprint`. **Defect found**: `static/js/app.js::applyLastBlueprintToInterview` queried `.st-topic-cb` & `#stBudget` instead of `.st-topic-chk` & `#budgetInput`, causing 1-click plan application to silently fail! | `test_phase1_p0_blueprint_evidence_calibration_and_blind_panel` (backend **PASS**; frontend selector bug caught in audit) |
| 5 | **Resume and JD analysis** | **API ONLY** | `POST /api/ai/analyze-resume-jd` (`src/routes.rs:4362`) + `V6` `candidate.resume_text` / `skills_json` / `position_id`. **0 references in `static/js/app.js`** — no UI form to upload/edit candidate resume or invoke Resume+JD AI analysis. | `test_v6_ai_provider_mock_server_positions_modes_and_compare` (API **PASS**; UI **MISSING**) |
| 6 | **Question bank management** | **PARTIALLY IMPLEMENTED** *(security gap found & fixed below)* | `src/importer.rs`, `src/validator.rs`, `question-bank/01`–`08.yaml`, `GET/POST/PUT/DELETE /api/questions`, `static/js/app.js::renderQuestionLibrary`. **Audit findings**: (1) `GET /api/questions`, `/api/questions/:id`, `/api/questions/export`, `/api/questions/validate` lacked `authenticate()` checks; (2) `question` mutations are global across tenants rather than isolated by `company_id`. | `test_real_yaml_question_bank_passes_strict_validator`, `test_sqlite_migrations_backup_rotation_and_csv_roundtrip`, `test_full_interview_api_flow_versioning_and_bilingual_exports` — **PASS** |
| 7 | **Candidate management and history** | **VERIFIED** *(core CRUD + history; V6 resume/skills fields are API-only)* | `GET/POST/PUT/DELETE /api/candidates`, `GET /api/candidates/:id` (`category_scores` + `scored_questions`), `GET /api/candidates/compare`, `static/js/app.js::renderCandidatesMasterDetail` + `renderCandidateComparisonWorkspace`, `V1`+`V2`+`V6` `candidate` | `test_saas_company_isolation_interviewer_attribution_and_candidate_edit`, `test_v6_ai_provider_mock_server_positions_modes_and_compare` — **PASS** |
| 8 | **Evidence-based scoring** | **VERIFIED** | `src/scoring.rs::compute_session_scores`, `V5` `answer_evaluation` (`evidence_quote`, `misconception`, `next_validation`), `answer_knowledge_point_result`, `static/js/app.js::paintFocusCockpit` + `renderReportDetailPane` | `test_scoring_isolates_communication_and_detects_feeling_divergence`, `test_phase1_p0_blueprint_evidence_calibration_and_blind_panel` — **PASS** |
| 9 | **Multi-tenant isolation** | **PARTIALLY IMPLEMENTED** | Strong token-enforced `company_id` isolation on `candidate`, `interview_session`, `jd_blueprint`, `panel_interview`, `job_position`, `company_ai_config`, `audit_log`, `interviewer`. **Gaps**: `app_setting` has NO `company_id` (global shared thresholds across companies) and `question` edits/retires are not isolated per company. | `test_saas_company_isolation_interviewer_attribution_and_candidate_edit`, `test_multi_company_dashboard_analytics_and_access_control` — **PASS** |
| 10 | **RBAC and permissions** | **VERIFIED** *(after fixing 7 unauth read routes)* | `src/iam.rs::permissions_for_role` (`admin`, `interviewer`, `viewer`), `require_permission`, UI gating via `can(perm)` in `static/js/app.js` | `test_iam_rbac_enforcement_user_lifecycle_and_audit_log` — **PASS** |
| 11 | **Multi-company memberships** | **VERIFIED** | `V4` `user_company_access`, `src/iam.rs::authenticate` (`X-Company-Id` membership validation -> `403` if unauthorized), `PUT /api/iam/users/:id/companies`, sidebar switcher `#activeCompanySelect` & Dashboard `#dashCompanyFilter` | `test_multi_company_dashboard_analytics_and_access_control` — **PASS** |
| 12 | **Blind multi-interviewer evaluation** | **VERIFIED** | `V5` `panel_interview` + `panel_assignment`, `src/routes.rs::build_panel_detail_json` (server-side masking `HIDDEN_UNTIL_YOU_SUBMIT` until panelist submits), `static/js/app.js::renderPanelsWorkspace` | `test_phase1_p0_blueprint_evidence_calibration_and_blind_panel` — **PASS** |
| 13 | **Interviewer calibration** | **VERIFIED** | `GET /api/analytics/calibration` (`src/routes.rs:3688`), `static/js/app.js::renderCalibrationView` (`Dashboard -> ⚖ Interviewer Calibration`) | `test_phase1_p0_blueprint_evidence_calibration_and_blind_panel` — **PASS** |
| 14 | **Business domain assessment** | **VERIFIED** | `GET/PUT /api/sessions/:id/business` (`src/routes.rs:2864, 2901`), `V1` `business_assessment` + `domain_template`, `static/js/app.js::openDomainAssessmentModal` (Cockpit `⋯` menu) | `test_full_interview_api_flow_versioning_and_bilingual_exports` — **PASS** |
| 15 | **Payments/FinTech assessment** | **VERIFIED** | Seeded `payments` domain extension in `src/db.rs` (`pay-ledger`, `pay-doublespend`, etc.), persisted in `business_assessment.payment_checks_json`, UI rendered inside `openDomainAssessmentModal` | `test_full_interview_api_flow_versioning_and_bilingual_exports` — **PASS** |
| 16 | **System design and leadership evaluation** | **VERIFIED** *(automated test added in audit)* | `GET/PUT /api/sessions/:id/sysdesign` (`src/routes.rs:2988, 3021`), `V1` `system_design_assessment`, `static/js/app.js::openSysDesignModal` (Cockpit `⋯` menu). *(Was untested in baseline `full_suite.rs`; test added below.)* | `test_audit_security_expiry_revocation_and_sysdesign` — **PASS** |
| 17 | **Interview reports and exports** | **VERIFIED** | `src/report.rs` (`render_markdown_report`, `render_html_report`, `render_csv_report`), `GET /api/sessions/:id/report`, `GET /api/sessions/:id/export` (HTML/MD/JSON/CSV in EN & AR), `static/js/app.js::renderReportDetailPane` | `test_full_interview_api_flow_versioning_and_bilingual_exports` — **PASS** |
| 18 | **Arabic RTL and English LTR** | **VERIFIED** | `static/js/i18n.js`, `static/css/styles.css` CSS logical properties, `static/js/app.js::applyLocaleAndTheme` (`dir="rtl"`/`"ltr"`), bilingual YAML questions, RTL Arabic HTML report | `test_full_interview_api_flow_versioning_and_bilingual_exports` (`dir="rtl"`, `lang="ar"`) + browser E2E — **PASS** |
| 19 | **AI provider configuration & Ollama integration** | **VERIFIED** *(Ollama HTTP path verified by code; OpenAI-compatible verified by live mock HTTP server; live local Ollama daemon NOT TESTABLE in CI without running Ollama)* | `src/ai.rs` (`ollama`, `openai`, `gemini`, `disabled`), AES-256-GCM key encryption at rest (`enc:v1:`), `GET/PUT /api/ai/config`, `POST /api/ai/test`, `static/js/app.js::renderAiSettingsView` | `test_ai_api_key_encrypted_at_rest_in_sqlite`, `test_v6_ai_provider_mock_server_positions_modes_and_compare` — **PASS** |
| 20 | **Coding assessment** | **PARTIALLY IMPLEMENTED** *(Static Code Review ONLY — NO code execution sandbox)* | `static/js/app.js::openCodeReviewWorkspaceModal` provides 4 static Java/SQL debugging challenges, syntax highlighting, line diff, and Evidence capture. **There is NO isolated code execution sandbox, NO test-case runner, and NO automated grading.** | Browser E2E — **PASS (static review only)** |
| 21 | **Voice capabilities** | **PARTIALLY IMPLEMENTED** *(Interviewer Note Dictation ONLY — NO candidate voice interview)* | `static/js/app.js::toggleNoteSpeechDictation` uses browser `SpeechRecognition` (`ar-EG`/`en-US`) to dictate into the interviewer Note box. **There is NO candidate voice interview, NO TTS, NO audio recording, and NO WebRTC/LiveKit pipeline.** | Browser E2E (button wired; live mic requires real audio hardware — **NOT TESTABLE** headlessly) |
| 22 | **Dashboard and analytics** | **VERIFIED** | `GET /api/dashboard/analytics?company_id=...`, `static/js/app.js::renderDashboardAnalytics` (5 KPI cards, multi-company filter, authorized companies table, category bars, decision distribution, interviewer leaderboard, recent sessions) | `test_multi_company_dashboard_analytics_and_access_control` + browser E2E — **PASS** |

---

## 2. Specific Mandatory Investigations

### A. AI Investigation
- **JD Analysis (`src/blueprint.rs`)**: **100% deterministic rule-based keyword matching**, NOT AI-powered. Deterministic coverage validation against the Question Bank is accurate and fast, and is cleanly separate from `src/ai.rs`.
- **Actual AI Provider Calls (`src/ai.rs`)**: Uses real `reqwest` HTTP calls (`ollama` `/api/chat`, `openai` `/v1/chat/completions`, `gemini` `:generateContent`) with configurable `timeout_sec` (5–120s), strict JSON parsing (`parse_json_from_llm_text`), recoverable error handling (`AppError::Validation`), and **AES-256-GCM encryption at rest** (`enc:v1:<12-byte-nonce-hex>:<ciphertext-hex>`) verified by `test_ai_api_key_encrypted_at_rest_in_sqlite`.

### B. Coding Investigation
- Implemented feature is **Static Code Review & Diff Annotation** (`static/js/app.js::openCodeReviewWorkspaceModal`), **NOT** an executable coding assessment. No candidate code is compiled or executed on the server (safe by design). Do not market as a coding sandbox without an external Docker/Piston/Judge0 execution environment.

### C. Voice Investigation
- Implemented feature is **Interviewer Note Dictation** via browser `SpeechRecognition` (`ar-EG` / `en-US`), **NOT** a candidate voice interview system (no STT→LLM→TTS loop, no recording/transcript storage).

### D. Deployment Investigation
- **Baseline (`src/main.rs:35`)**: Hardcoded `let addr = format!("127.0.0.1:{port}");` — **local loopback only**. *(Fixed safely below to support configurable `HOST` env var defaulting to `127.0.0.1`.)*
- **SQLite Concurrency**: Single-file SQLite WAL behind an `Arc<Mutex<Connection>>` works well for Local/Small Team deployments, but multi-instance horizontal cloud scaling requires PostgreSQL (migrations are already ANSI SQL).

---

## 3. Security Findings Ranked by Severity

| Severity | Finding | Location | Status |
|---|---|---|---|
| **CRITICAL** | **7 Unauthenticated Read/Export Endpoints**: `GET /api/questions`, `/api/questions/:id`, `/api/questions/export`, `/api/questions/validate`, `/api/topics`, `/api/templates`, `/api/domains` had no `authenticate()` check, allowing unauthenticated users to exfiltrate the entire Question Bank + answers + hints. | `src/routes.rs:1153, 1301, 1326, 1363, 1429, 1537, 1585` | **FIXED IN THIS AUDIT** |
| **HIGH** | **Permissive Wildcard CORS (`CorsLayer::permissive()`)**: Allowed any external origin to make cross-origin API requests. | `src/lib.rs:29` | **FIXED IN THIS AUDIT** (defaults to loopback origins; configurable via `INTERVIEWIQ_CORS_ORIGINS`) |
| **HIGH** | **Shared Global `app_setting` & `question` Mutations Across Tenants**: `app_setting` lacks `company_id` (Company A's threshold edits affect Company B); `question` edits/retires are not isolated by `company_id`. | `migrations/V1__initial_schema.sql`, `src/routes.rs:1442–1536, 3494` | **DOCUMENTED FOR APPROVAL** (requires `V7` schema migration) |
| **MEDIUM** | **Bearer Token in Export URL Query String (`?token=...`)**: Export links pass the 72h Bearer token in URL query parameters, risking exposure in browser history, proxy logs, and `Referer` headers. | `static/js/app.js:2291–2298`, `src/routes.rs:3187` | **DOCUMENTED FOR APPROVAL** (replace with `fetch()` + Blob download or short-lived 60s single-use export tickets) |
| **MEDIUM** | **No Auth Rate Limiting & Auto-Seeded Default Demo Credentials**: `/api/auth/login` and `/api/auth/register` have no brute-force throttling, and `admin@acme.dev` / `Admin123!` are seeded automatically on boot without a `DISABLE_DEMO_SEED=true` production flag. | `src/iam.rs::seed_default_iam`, `src/routes.rs::auth_login` | **DOCUMENTED FOR APPROVAL** |
| **LOW** | **Local `.master.key` File Permissions**: `data/.master.key` relies on OS directory permissions unless `INTERVIEWIQ_MASTER_KEY` is provided via environment/secret manager. | `src/ai.rs::load_or_create_local_master_key` | **DOCUMENTED** (use `INTERVIEWIQ_MASTER_KEY` in production) |

---

## 4. Broken or Incomplete Workflows Identified

1. **BROKEN (Fixed Below)** — `applyLastBlueprintToInterview()` in `static/js/app.js` used `.st-topic-cb` and `#stBudget` instead of `.st-topic-chk` and `#budgetInput`, causing 1-click Blueprint application to silently do nothing despite showing a success toast.
2. **INCOMPLETE (API Only)** — `POST /api/ai/analyze-resume-jd` and candidate `resume_text`/`skills`/`position_id` are implemented & tested in the backend, but have **no frontend UI controls** in `static/js/app.js`.
3. **INCOMPLETE (Outdated Doc)** — `PROJECT_MAP.md` still describes `V1` single-user architecture and omits `V2`–`V6` (IAM, Multi-Company, Dashboard, Blueprints, Calibration, Panels, AI Provider, Positions).
4. **UNVERIFIED (Fixed Below)** — `GET/PUT /api/sessions/:id/sysdesign`, expired session token rejection (`401`), and logout token revocation (`401`) had no dedicated automated integration tests in `tests/full_suite.rs`.

---

## 5. `README.md` Claims That Must Be Corrected

1. **JD → Interview Blueprint**: Clarify explicitly that `src/blueprint.rs` is **deterministic rule-based keyword-to-competency matching**, whereas `POST /api/ai/analyze-resume-jd` uses the configurable AI provider (and is currently API-only pending UI wiring).
2. **Enterprise Multi-Tenancy**: Clarify that while candidates, sessions, panels, blueprints, positions, AI config, and audit logs are strictly tenant-isolated, **scoring thresholds (`app_setting`) and question bank mutations are currently shared** across tenants until `V7` per-tenant scoping is approved.
3. **Coding & Voice**: Ensure no wording implies an executable coding sandbox or candidate voice interview—explicitly state **Static Code Review (non-executing)** and **Interviewer Browser Dictation**.

---

## 6. Prioritized Remediation Roadmap (Pending Approval)

1. **P0 (Applied Now — Safe Critical Fixes)**:
   - Require authentication on all 7 unauthenticated read/export routes (`/api/questions*`, `/api/topics`, `/api/templates`, `/api/domains`).
   - Lock down CORS from `permissive()` to explicit origins (`INTERVIEWIQ_CORS_ORIGINS`, default loopback).
   - Fix broken `applyLastBlueprintToInterview()` DOM selectors (`.st-topic-chk`, `#budgetInput`).
   - Support configurable `HOST` env var in `src/main.rs` (default `127.0.0.1`).
   - Add audit integration tests for unauthenticated `401`, expired session `401`, logout revocation `401`, and `sysdesign` persistence.
2. **P1 (Requires Approval — Schema / UX Changes)**:
   - `V7` migration: Scope `app_setting` and custom `question` rows by `company_id` so companies cannot overwrite each other's thresholds or questions.
   - Replace `?token=` query-string downloads with authenticated `fetch()` + Blob downloads in `static/js/app.js`.
   - Wire Candidate Resume/Skills/Position inputs + `POST /api/ai/analyze-resume-jd` into the Candidate modal & history UI.
   - Add `DISABLE_DEMO_SEED=true` production guard + login rate limiter.
3. **P2 (Future Infrastructure)**:
   - PostgreSQL runtime driver option for multi-node SaaS scaling; external Docker/Piston/Judge0 coding sandbox.

---

## 7. Actual Build & Test Results

- **Baseline (`cargo test --test full_suite` before audit fixes)**: `12 passed; 0 failed` (`3.21s`).
- **Post-Fix Verification (`cargo test` after critical security & selector fixes)**: `13 passed; 0 failed; 0 ignored` (`3.78s`), including `test_audit_security_expiry_revocation_and_sysdesign` verifying `401 Unauthorized` on all 7 locked-down routes, logout token revocation (`401`), expired session token rejection (`401`), and `GET/PUT /api/sessions/:id/sysdesign` persistence.
