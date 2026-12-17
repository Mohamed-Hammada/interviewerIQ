# Remediation Changelog (`REMEDIATION_CHANGELOG.md`)

Branch: **`fix/implementation-audit-remediation`**

## Summary of Defects Fixed

| Original Audit Defect | Actual Fix Implemented | Files Modified | Migration | Verification Test |
|---|---|---|---|---|
| **Unauthenticated Read/Export Endpoints** (`/api/questions*`, `/api/topics`, `/api/templates`, `/api/domains`) | Added `crate::iam::authenticate()` to all 7 routes so unauthenticated callers receive `401 Unauthorized`. | `src/routes.rs` | None | `test_audit_security_expiry_revocation_and_sysdesign` (**PASS**) |
| **Permissive Wildcard CORS** (`CorsLayer::permissive()`) | Replaced with explicit origin allowlist (`INTERVIEWIQ_CORS_ORIGINS`, default loopback) and explicit methods/headers. | `src/lib.rs` | None | `cargo check` + full test suite (**PASS**) |
| **Hardcoded Loopback Bind & Auto-Seeded Demo Credentials in Remote Mode** | Made `HOST` configurable, added startup warning when `INTERVIEWIQ_MASTER_KEY` is unset on non-loopback hosts, and disabled demo account seeding automatically when `DISABLE_DEMO_SEED=true` or binding remotely without `ALLOW_DEMO_IN_REMOTE=true`. | `src/main.rs`, `src/iam.rs` | None | `cargo check` + `cargo test` (**PASS**) |
| **No Auth Rate Limiting** | Added per-email sliding-window failure tracker (max 8 failures / 5 min → `429 Too Many Requests`). | `src/error.rs`, `src/iam.rs`, `src/routes.rs` | None | `test_remediation_tenant_settings_rate_limit_and_ai_blueprint_recovery` (**PASS**) |
| **Global Shared `app_setting` & Cross-Tenant Question Mutations** | Added `V7` `company_setting` table overlaying global defaults per company; enforced `question.company_id` ownership checks (`403 Forbidden` on cross-tenant mutation). | `migrations/V7__tenant_settings_and_question_isolation.sql`, `src/routes.rs` | `V7` | `test_remediation_tenant_settings_rate_limit_and_ai_blueprint_recovery` (**PASS**) |
| **Bearer Token in Export URL Query String (`?token=...`)** | Replaced `<a href="...?token=...">` links with `downloadAuthenticatedExport()` using `fetch()` + `Authorization: Bearer` header + Blob URL. | `static/js/app.js` | None | Verified in `static/js/app.js` |
| **Broken `applyLastBlueprintToInterview()` Selectors** | Fixed `.st-topic-cb` → `.st-topic-chk` and `#stBudget` → `#budgetInput`. | `static/js/app.js` | None | Verified in `static/js/app.js` |
| **Rule-Only JD Blueprint (No Real AI Interpretation)** | Upgraded `POST /api/blueprints/analyze` to invoke the configured AI provider (`ollama` / `openai` / `gemini`) for seniority, responsibilities, competencies, and rationale while preserving deterministic Question Bank coverage validation and honest fallback (`ai_powered: false`) when disabled or unreachable. | `src/routes.rs`, `static/js/app.js` | None | `test_remediation_tenant_settings_rate_limit_and_ai_blueprint_recovery` (**PASS**) |
| **API-Only Candidate Resume/Skills & Resume+JD Analysis** | Added `Skills` and `Resume / CV Text` fields to `openCandidateEditorModal` and added **`🤖 AI Resume vs JD`** modal (`openResumeJdAiModal`) in Candidate History. | `static/js/app.js`, `static/index.html` | None | `test_v6_ai_provider_mock_server_positions_modes_and_compare` (**PASS**) |
| **Untested `sysdesign`, Session Expiry, and Logout Revocation** | Added executable integration tests covering all three. | `tests/full_suite.rs` | None | `test_audit_security_expiry_revocation_and_sysdesign` (**PASS**) |

## Test Execution Results
- Command: `cargo test`
- Result: **`14 passed; 0 failed; 0 ignored`** (`3.01s`).

## Remaining Limitations (Explicitly Documented)
1. **Coding Sandbox Execution**: Static Code Review & Diff only; executing untrusted candidate code requires an external isolated sandbox (Docker/Piston/Judge0).
2. **Candidate Voice Interviews**: Browser interviewer note dictation (`SpeechRecognition`) only; real-time candidate voice interviews require WebRTC/LiveKit + Arabic/English STT/TTS workers.
3. **Horizontal Cloud Scaling**: Single-file SQLite WAL is ideal for Local and Small/Mid Team deployments; multi-replica cloud deployments require switching the runtime connection pool to PostgreSQL (existing `V1`–`V7` migrations are standard ANSI SQL).
