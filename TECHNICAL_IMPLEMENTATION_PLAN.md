# InterviewerIQ — Technical Implementation Plan
## Baseline audit, work packages, and acceptance gates

**Target branch:** `fix/implementation-audit-remediation`  
**Implementation style:** surgical changes in the existing Rust modular monolith and Vanilla JS SPA  
**Scope:** interviewer-led product for individual, team, and enterprise markets  
**Important:** This document is a plan, not evidence that tests have been executed or that listed work is complete.

---

## 1. Repository baseline reviewed

The following files were read from the target branch:
- `FEATURE_STATUS.md`, `README.md`, `PROJECT_MAP.md`, `ARCHITECTURE.md`
- `Cargo.toml`
- `src/routes.rs`, `src/blueprint.rs`, `src/scoring.rs`, `src/report.rs`, `src/models.rs`
- `static/index.html`, `static/js/app.js`

The feature-status document reports 14/14 tests passing. This review did not execute `cargo test`, inspect a successful CI run, or run the browser workflow. Treat the reported test count as a repository claim until independently reproduced on the release commit.

## 2. Existing implementation inventory

| Capability | Current implementation observed/documented | Plan classification |
|---|---|---|
| Adaptive interview | Deterministic engine, outcomes, topic progression, follow-up question relationships | Preserve; regression-test |
| AI follow-up | Provider-backed endpoint and interviewer AI assist | Preserve; harden provider failure |
| AI answer evaluation | AI evaluation draft with human review | Preserve; clarify draft/accept states |
| JD Blueprint | AI JSON interpretation exists; deterministic analysis maps bank coverage and builds the current plan | **Complete integration**; do not rebuild |
| Blueprint persistence | Current route persists deterministic competencies/plan; AI insights are returned separately | Extend persistence and provenance |
| Resume/JD | Resume text/skills, analysis endpoint, candidate UI | Preserve; test privacy and claim provenance |
| Candidate lifecycle | CRUD, history, position association, comparison | Preserve; improve version compatibility |
| Evidence scoring | Technical score, topic confidence, evidence, strengths/gaps, communication and feeling separation, role-level recommendation | Preserve; add readiness/coverage model |
| Question bank | CRUD, review, validation, immutable question versions, YAML/JSON/CSV import/export | Preserve; fix shared/global ownership rules |
| IAM/RBAC | Auth, permissions, company membership, audit endpoints | Preserve; security regression |
| Multi-tenancy | Company-scoped entities and settings | **Security blocker:** question mutation paths have inconsistent global ownership enforcement |
| Multi-interviewer | Blind panels, independent scorecards, debrief | Preserve; regression-test |
| Calibration | Interviewer calibration analytics | Preserve |
| Business/Payments | Domain assessment and Payments/FinTech extension | Preserve as domain pack |
| System design/leadership | Structured assessment rubric | Preserve |
| Bilingual reports | Arabic/English reports and authenticated blob export | Preserve; E2E test |
| AI providers | Ollama/OpenAI/Gemini configuration; AES-GCM secret storage | Preserve; secret and timeout tests |
| Session timer | Browser-side elapsed timer with pause/resume and session time budget | Extend; not a strict time-management engine |
| Readiness score | No explicit readiness field in `SessionScoreReport` was observed | New, explainable evidence-readiness metric |
| Coding assessment | Static code review/diff only; no server-side execution sandbox | Deferred Phase 2 |
| Voice | Browser dictation for interviewer notes only | Preserve; candidate voice deferred |
| PostgreSQL | Portability guide exists; runtime uses bundled SQLite/rusqlite | Not implemented as a runtime adapter |
| Scheduling | Session request model contains `scheduled_at` and `meeting_link`; complete calendar/scheduling workflow was not verified | Defer full scheduling integration |

### Important discrepancies and audit findings

#### Finding A — Global question mutation / tenant isolation (P0)
In `src/routes.rs`, `upsert_question` and `update_question` reject a question owned by another company, but their condition permits `company_id = 'global'`. This means a tenant with question-write permission can potentially modify shared global content.

The `retire_question` path uses the same global-permitted pattern. `mark_question_reviewed` updates by question ID without a visible company ownership predicate. These paths need a unified authorization policy and regression coverage.

The feature-status claim that V7 provides a complete question ownership guard conflicts with these route-level code paths. Do not mark tenant isolation complete until the actual mutation paths and tests agree.

#### Finding B — AI blueprint output is not yet the single validated plan (P0)
`analyze_jd_blueprint` calls the configured AI provider and returns `ai_insights`. However, the persisted `competencies_json` and `suggested_plan_json` are built from the deterministic `analyze_job_description` result. The AI competencies are not yet demonstrably merged into the actionable plan and validated against the question bank.

The target behavior is AI-assisted competency discovery followed by deterministic validation and an explicit coverage/gap result. AI must not invent question IDs or bypass bank validation.

#### Finding C — Timer is elapsed-time tracking, not time management
The SPA increments `elapsed_sec` every second and supports pause/resume. The reviewed implementation does not establish a server-authoritative deadline, per-question policy, remaining-time calculation, or auto-progression. Implement a modest interviewer-controlled time-budget feature; do not add forced auto-advance.

#### Finding D — Readiness is not the current technical score
`SessionScoreReport` already includes technical score, business/system-design/leadership dimensions, confidence, communication separation, interviewer feeling separation, and recommended role level. It does not expose a dedicated assessment-readiness field. Add an evidence-sufficiency indicator, not a second opaque candidate score.

#### Finding E — Runtime scale boundary
The project uses `rusqlite` with bundled SQLite and a shared connection lock. The architecture guide describes SQL portability, not an implemented PostgreSQL runtime. SQLite is suitable for local-first and a constrained single-instance MVP; do not advertise horizontal SaaS scaling until a production database adapter, concurrency model, and deployment tests exist.

---

## 3. Implementation principles

1. Read the current code and tests before every change; branch may move after this plan.
2. Keep changes inside the target repository and the active feature branch.
3. Prefer the smallest safe change. Do not rewrite working modules or replace the Vanilla JS SPA without evidence.
4. Preserve API compatibility unless a migration is justified and tested.
5. Show read-only SQL/select reasoning before any destructive or data-changing operation.
6. Add regression tests before declaring a security bug fixed.
7. Never execute candidate code in the API server process.
8. Never claim tests, browser checks, or CI passed unless the command/run output proves it.
9. Do not merge into `master` as part of this plan.
10. No external service, paid AI provider, or production secret is required for unit/integration tests; use deterministic fixtures and mock providers.

## 4. Work packages and execution order

### WP-00 — Establish a reproducible baseline
**Priority:** P0  
**Files:** CI configuration, `Cargo.toml`, test modules, project documentation.

Tasks:
- Inspect branch HEAD, changed files, CI workflows, and current test inventory.
- Run `cargo fmt --check`, `cargo test`, and `cargo clippy --all-targets --all-features -- -D warnings` where supported by the repository/toolchain.
- Run frontend syntax/lint checks if configured; otherwise add a lightweight repeatable syntax check without introducing a large toolchain.
- Capture exact command, commit SHA, Rust version, pass/fail count, and skipped checks.
- Reconcile `FEATURE_STATUS.md` with code and test evidence.

Acceptance:
- Results are tied to a specific commit SHA.
- Failing tests are fixed or documented with reproducible evidence.
- No status is labelled VERIFIED solely because documentation says so.

### WP-01 — Close question-bank tenant isolation
**Priority:** P0 / release blocker  
**Files:** `src/routes.rs`, question-bank persistence/import functions, relevant migration only if necessary, tests.

Policy:
- Global/shared questions are immutable to tenant users.
- A tenant may read global questions if allowed by product policy.
- To customize a global question, create a tenant-owned copy with a new tenant-scoped identity or an explicit override record. Do not update the global row.
- Tenant-owned question mutation requires exact `company_id == auth.company_id`.
- Unknown IDs must return a consistent not-found response without leaking another tenant's existence.
- Apply the same policy to create/upsert, update, retire, mark-reviewed, import, bulk import, and any alternate write path.
- Add audit events for review and import mutations, scoped to the authenticated company/user.

Required tests:
1. Company A cannot update Company B question.
2. Company A cannot retire or mark-reviewed Company B question.
3. Company A cannot update, retire, or mark-reviewed a global question.
4. Company A can create a tenant-owned copy of a global question.
5. Company A can update/review/retire its own question.
6. Import cannot overwrite global or another tenant's question by reusing its ID.
7. Read/list/export results obey the documented global-plus-own visibility policy.
8. Repeat relevant tests with different authenticated roles to verify RBAC as well as ownership.

Acceptance:
- All tests pass and directly exercise the HTTP/API path or the shared authorization helper used by those paths.
- No global row can be mutated through any tenant endpoint.
- Audit trail records permitted mutations.

### WP-02 — Integrate AI blueprint into a validated actionable plan
**Priority:** P0  
**Files:** `src/blueprint.rs`, `src/routes.rs`, AI DTO/schema definitions, frontend blueprint modal/render/apply flow, tests.

Target pipeline:
1. Parse JD and requested role.
2. Run AI extraction into a versioned, strict schema.
3. Validate field types, allowed seniority, competency names, topic slugs, level bounds (1–5), and weight bounds.
4. Normalize duplicate/overlapping competencies and weights.
5. Resolve each competency to supported topics and active question-bank entries.
6. Deterministically calculate covered/partial/gap status and matched question references.
7. Build the final interview plan from validated competencies and actual bank references.
8. Preserve uncovered requirements as explicit gaps; never fabricate questions.
9. If AI is unavailable or invalid, use deterministic fallback and label the mode clearly.
10. Persist the exact final validated blueprint plus source/provenance metadata.

Suggested persisted metadata:
- `analysis_mode`: AI + deterministic validation / deterministic fallback.
- `ai_provider`, `ai_model`, prompt/schema version.
- Source JD hash or immutable JD snapshot.
- Validated competency JSON and final plan JSON.
- Question-bank snapshot/version reference where feasible.
- Coverage score and explicit gap list.
- Created-by and timestamp.

Required tests:
- Valid AI output adds a competency that maps to a real topic and valid questions.
- Unknown topic slug becomes a gap or validation error, never a valid question match.
- AI-invented question ID is rejected.
- Out-of-range levels/weights and malformed JSON are handled safely.
- Duplicate competencies are normalized.
- Provider timeout/error/disabled configuration returns deterministic fallback.
- Saved and reloaded blueprint is identical to the validated output.
- UI apply action uses the returned validated plan, not a separately reconstructed plan.

Acceptance:
- AI-derived competencies influence the final saved plan only after deterministic validation.
- The final plan is usable to start an interview.
- Fallback is explicit and test-covered.

### WP-03 — Add assessment readiness and competency coverage
**Priority:** P1  
**Files:** `src/scoring.rs`, models/DTOs, report generation, API response, SPA report view, tests.

Definition:
- Readiness measures sufficiency of assessment evidence against required job competencies.
- It does not predict candidate performance, hiring success, or job suitability.
- It is distinct from `technical_overall`, `recommended_role_level`, and the human hiring recommendation.

Proposed output:
- `assessment_readiness_status`: insufficient / partial / sufficient.
- Optional `assessment_readiness_pct` only when enough data exists.
- Required competency count, assessed count, evidence-complete count, unresolved critical gaps.
- Confidence distribution and reasons.
- Missing or weak evidence list with suggested follow-up probes.

Rules:
- Weight by the versioned job blueprint, not arbitrary hard-coded topic names.
- Missing evidence must be reported as missing, not converted to a low candidate score.
- Do not produce a numeric percentage if the blueprint has no usable competencies or the minimum evidence threshold is not met.
- Keep human override/review explicit and auditable; never overwrite technical scoring.

Tests:
- No blueprint / no answers => insufficient evidence.
- Partial coverage => partial status with explicit missing competencies.
- Full coverage but low-confidence evidence => not sufficient without explanation.
- Sufficient coverage and confidence => sufficient status.
- Changing rubric version does not mutate historical reports.

Acceptance:
- Readiness status and reasons are visible in API and bilingual report.
- Existing technical score calculations remain unchanged unless separately justified.

### WP-04 — Complete interviewer time-budget management
**Priority:** P1  
**Files:** session model/DTOs, `src/routes.rs`, SPA cockpit, tests.

Current behavior:
- Client-side elapsed timer and pause/resume exist.

Add:
- Show elapsed time, configured budget, remaining time, and overrun.
- Persist start/pause/resume/finish timing events or a consistent accumulated duration.
- Make server persistence authoritative when a session is saved/reloaded; do not rely solely on a browser interval.
- Optional per-question elapsed duration and interviewer-configured soft warning threshold.
- Clear visual warning at budget thresholds.
- Allow interviewer to continue, skip, or finish; never force automatic progression or auto-submit.
- Define how paused time is treated and test it.

Tests:
- Start, pause, resume, refresh, and complete preserve consistent timing.
- Multiple tabs do not double-count elapsed time.
- Budget overrun is visible but does not block interview completion.
- Per-question timing is optional and does not break older sessions.

Acceptance:
- Timer remains correct across refresh/reopen and is not solely a client-side display counter.

### WP-05 — Candidate comparison and report integrity
**Priority:** P1  
**Files:** comparison route, scoring/report modules, SPA comparison view, tests.

Tasks:
- Include position ID and blueprint/rubric version in comparison context.
- Warn or block strict comparison when candidates used incompatible rubrics.
- Display topic/competency evidence and confidence alongside scores.
- Preserve the human recommendation as a separate decision field.
- Distinguish resume claims, AI suggestions, and interview-demonstrated evidence.

Acceptance:
- Comparisons cannot silently compare incompatible assessment plans.
- No opaque aggregate ranking is introduced.

### WP-06 — Release hardening and product documentation
**Priority:** P1  
**Files:** `README.md`, `FEATURE_STATUS.md`, `ARCHITECTURE.md`, deployment docs, tests/CI.

Tasks:
- Update docs only after code and tests establish the actual state.
- Document supported local deployment versus constrained single-instance remote deployment.
- Document secrets, CORS, backups, restore, logging, and data retention.
- Add a clean demo dataset and documented demo flow; ensure demo credentials are disabled in remote deployments by default.
- Add bilingual end-to-end smoke tests for the core journey.
- Record unresolved limitations explicitly.

Acceptance:
- A new operator can deploy and run the demo without undocumented steps.
- The release checklist is tied to a commit and actual CI output.

---

## 5. Architecture decisions

### 5.1 Keep the modular monolith
Continue with Rust + Axum and the existing Vanilla JS SPA. Keep domain logic (adaptive engine, blueprint validation, scoring) separate from HTTP handlers and persistence. Do not split into microservices for the MVP.

### 5.2 Persistence
- Keep SQLite for local-first/offline use and constrained single-instance MVP deployment.
- Do not claim horizontal multi-instance SaaS support with the current shared rusqlite connection lock.
- Before multi-instance production, implement and test a PostgreSQL adapter (or another supported server database), connection pooling, transaction semantics, migration strategy, and concurrent integration tests.
- Keep schema migrations versioned. Avoid a database migration solely to rename fields or add speculative abstractions.

### 5.3 Tenant boundary
- Derive tenant identity from authenticated server-side context, not a trusted client-supplied company header alone.
- Centralize resource ownership checks or repository methods to reduce inconsistent route-level guards.
- Use tenant-scoped queries for read, write, import, export, delete, and background tasks.
- Shared/global records must be immutable to tenant principals.
- Add cross-tenant negative tests for every resource family.

### 5.4 AI boundary
- Keep provider abstraction and encrypted per-company credentials.
- Validate structured model output against a strict schema before domain use.
- Add request timeouts, bounded retries, output size limits, and provider error classification.
- Persist model/provider/prompt/schema provenance with AI-assisted artifacts.
- Treat AI output as untrusted content; never execute it or use it as SQL.
- Keep deterministic validation/scoring as the source of truth for question-bank coverage and score computation.

### 5.5 Background work
No general job framework is required for MVP if AI requests remain bounded and synchronous. Introduce a persistent background worker only when long-running imports, notifications, report generation, or voice/coding workflows justify it. Jobs must be tenant-scoped, idempotent, observable, and retry-safe.

### 5.6 Coding sandbox boundary (Phase 2)
When coding execution is introduced, use a separate isolated service/container boundary with strict CPU, memory, wall-clock, filesystem, network, and process limits. Do not run candidate code inside the API process or on the host with ambient credentials.

### 5.7 Observability and operations
- Structured logs with request/correlation IDs and tenant context that does not expose secrets or candidate-sensitive content unnecessarily.
- Metrics for API latency, AI provider latency/errors, interview completion, and failed authorization.
- Health/readiness endpoints and backup/restore drills.
- Redact API keys, bearer tokens, resume contents, and candidate answers from logs by default.

---

## 6. Suggested delivery sequence

| Order | Work package | Priority | Depends on |
|---|---|---|---|
| 1 | WP-00 Baseline and reproducible test run | P0 | None |
| 2 | WP-01 Question-bank tenant isolation | P0 | WP-00 |
| 3 | WP-02 AI blueprint integration | P0 | WP-00 |
| 4 | WP-03 Assessment readiness | P1 | WP-02 |
| 5 | WP-04 Time-budget management | P1 | WP-00 |
| 6 | WP-05 Candidate comparison integrity | P1 | WP-02, WP-03 |
| 7 | WP-06 Release hardening/docs | P1 | WP-01 through WP-05 |

Do not begin coding sandbox, candidate voice, SSO, SCIM, calendar integrations, full ATS, or PostgreSQL adapter as part of these MVP work packages.

## 7. Definition of Done

A work package is done only when:
- The change is minimal and follows existing project conventions.
- Relevant unit, API/integration, and regression tests are added.
- Tenant isolation and RBAC tests cover negative cases where applicable.
- `cargo fmt --check`, `cargo test`, and configured CI checks pass on the exact commit.
- Frontend changes are checked in both English and Arabic RTL.
- API behavior and migration impact are documented.
- No unrelated files or external workspace paths are modified.
- The implementation report states exact commit SHA, files changed, tests actually run, and any limitations.

## 8. Coding-agent execution brief

Implement the work packages in the order above, beginning with WP-00. Before editing, inspect the current branch HEAD and re-read all affected code/tests because the branch may have changed since this plan was written. Do not implement all packages in one large patch. Complete one package, run its tests, report evidence, then continue.

For WP-01 and WP-02, treat security and correctness as release blockers. Do not merge to `master`, do not create external services, and do not add candidate self-service, voice interviewing, a coding execution sandbox, or full ATS functionality. Preserve the existing interviewer-led workflow and working features.
