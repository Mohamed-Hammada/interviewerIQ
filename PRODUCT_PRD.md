# InterviewerIQ — Product Requirements Document
## Product direction and MVP scope

**Document status:** Proposed baseline for implementation planning  
**Target branch reviewed:** `fix/implementation-audit-remediation`  
**Product model:** Interviewer-led  
**Target market:** All markets (individual interviewers, software teams, banks/FinTech, recruitment agencies, and enterprise engineering organizations)

---

## 1. Product definition

InterviewerIQ is an interviewer-led, evidence-based engineering assessment platform. It helps a human interviewer prepare, conduct, evaluate, compare, and document technical interviews. The product measures demonstrated engineering capability rather than relying on memorized definitions or unstructured interviewer impressions.

**Product promise:** Every material assessment conclusion should be traceable to a question, candidate response, observed evidence, rubric, and human review.

### Product principles
1. **Human-led decisions:** AI assists preparation and analysis; it does not make autonomous hiring decisions.
2. **Evidence before score:** Scores must be supported by observable evidence and a defined rubric.
3. **Role-specific assessment:** Evaluate candidates against a versioned job profile and competency blueprint.
4. **Explainability:** Show what was demonstrated, partially demonstrated, missed, or still unverified.
5. **Fairness by design:** Keep communication and interviewer sentiment separate from technical capability; do not use protected demographic attributes for scoring.
6. **Bilingual operation:** Arabic RTL and English LTR must work throughout preparation, interview, evaluation, and reporting.
7. **Progressive complexity:** One modular product supports individual, team, and enterprise deployments without building separate products.

## 2. Users and markets

### Primary user
The interviewer is the primary operator and owns the interview workflow.

### Supporting roles
- **Workspace Admin:** manages company workspace, users, permissions, and configuration.
- **Interviewer:** prepares and conducts interviews, records evidence, and submits evaluations.
- **Hiring Manager / Viewer:** reviews reports, comparisons, and debrief outcomes without changing interviewer evidence unless explicitly permitted.
- **Panel Interviewer:** contributes an independent scorecard to a shared panel interview.

A candidate-facing read-only question display may remain available as an interview aid. A candidate self-service account, autonomous candidate interview, and candidate practice portal are not part of the MVP.

### Market segments
- Individual technical interviewers and independent recruiters.
- Software product and engineering teams.
- Banks, payment providers, and FinTech organizations.
- Recruitment agencies assessing candidates for multiple clients.
- Large enterprises with audit, identity, and governance requirements.

The MVP should serve the common interview lifecycle. Market-specific competency packs and enterprise controls are extensions, not separate product forks.

## 3. Core user journey

1. Create or select a job position and provide its job description.
2. Generate an AI-assisted interview blueprint.
3. Validate every proposed competency against the approved question bank.
4. Review coverage gaps and edit the interview plan.
5. Create or select a candidate and optionally analyze the resume against the job description.
6. Start an interview using a versioned plan, role, language, and time budget.
7. Conduct an adaptive interview; the interviewer records answers, knowledge-point evidence, notes, and follow-up outcomes.
8. Complete domain, system-design, leadership, or practical review modules when relevant.
9. Generate an evidence-linked scorecard and report.
10. Compare candidates for the same position using the same rubric and plan version.
11. Record the human hiring recommendation and its rationale.

## 4. MVP scope

The MVP is the smallest reliable product that completes the journey above. Existing functionality must be reused and hardened; it must not be rewritten merely to satisfy this document.

### P0 — Release blockers and stabilization
- Enforce tenant ownership for every question-bank write, review, import, update, and retire operation.
- Treat global/shared questions as read-only. If a company needs to customize one, create a company-owned copy or override; never mutate the shared source.
- Complete AI blueprint integration: AI-derived competencies must be normalized, validated against supported topics and the question bank, converted into an actionable plan, and persisted with provenance.
- Ensure deterministic fallback is explicit and visibly distinguished from AI-assisted output.
- Run the complete test suite and CI on the target branch; record actual results rather than copying a prior status claim.
- Verify authentication, authorization, CORS, rate limiting, export authorization, and tenant isolation through negative tests.

### P1 — MVP assessment quality
- Role-specific competency scorecard linked to the job blueprint.
- Evidence coverage and assessment confidence indicators.
- A clearly defined assessment-readiness indicator (see section 5); do not present it as a prediction of hiring success.
- Interview time-budget management with elapsed time, remaining budget, overruns, and interviewer-controlled pause/resume.
- Per-question timing as an optional interviewer aid; no forced automatic question advancement in the MVP.
- Explainable candidate comparison for candidates assessed against the same position/rubric version.
- Complete Arabic/English UI and exports.
- Reusable, versioned interview plans and rubric snapshots for historical reproducibility.

### Existing capabilities to preserve
The reviewed branch already contains substantial implementations for:
- Deterministic adaptive interview flow and question progression.
- AI follow-up generation and human-reviewed AI answer-evaluation drafts.
- AI JD interpretation endpoint plus deterministic question-bank coverage analysis.
- Resume/JD cross-analysis.
- Candidate records, interview history, and candidate comparison.
- Evidence-oriented scoring, knowledge-point outcomes, memorization flags, confidence, and role-level recommendation.
- Question-bank authoring, validation, versioning, and YAML/JSON/CSV import/export.
- Multi-tenant IAM, RBAC, company membership, audit records, and company AI configuration.
- Blind multi-interviewer panels, debrief, and interviewer calibration.
- Business-domain/Payments assessment and System Design/Leadership rubrics.
- Arabic/English report generation and authenticated export.
- Static code review/diff workspace and interviewer-side browser dictation.

These are existing capabilities, not new MVP epics. They still require regression, security, and end-to-end verification.

## 5. Product definitions and scoring rules

### 5.1 Assessment Readiness (not candidate suitability)
The proposed readiness indicator measures whether the interview contains enough relevant, reliable evidence to support a decision. It must not imply that a candidate is ready for the job or predict hiring success.

It should be calculated from explainable components such as:
- Required competency coverage in the blueprint.
- Competencies actually assessed.
- Evidence completeness for assessed competencies.
- Confidence level and sample sufficiency.
- Unresolved high-priority gaps.

The report must display the component breakdown and reasons. If there is insufficient evidence, show **Insufficient evidence** rather than manufacturing a numeric score. Keep this indicator separate from technical score, recommended role level, and the human hiring decision.

### 5.2 Candidate assessment
- Preserve the current technical score and topic-level scoring model.
- Keep communication and interviewer feeling separate from technical score.
- Show evidence, strengths, weaknesses, knowledge gaps, memorization indicators, and items requiring further verification.
- AI evaluation is a draft for interviewer review. The interviewer remains responsible for the final recorded assessment.
- A hiring recommendation must have a human-authored rationale.

### 5.3 Candidate comparison
Only compare candidates under the same position or explicitly compatible, versioned rubric. If blueprint/rubric versions differ, show a warning and avoid presenting the comparison as strictly equivalent.

## 6. Functional requirements and acceptance criteria

### FR-01 — Job profile and blueprint
- Input: job title, target role/seniority, raw JD, optional domain, and language preferences.
- Output: normalized competencies, required depth, weights, rationale, practical expectations, matched question references, and coverage gaps.
- Every matched question ID must exist, be active, belong to the permitted global/company scope, and satisfy the requested level/competency mapping.
- Invalid AI output must be rejected or repaired through bounded validation; it must never be trusted as executable SQL or arbitrary question IDs.
- Persist the exact validated blueprint, source JD, AI provider/model metadata, prompt/schema version, deterministic coverage results, and fallback status.

**Acceptance:** Given the same saved JD, bank snapshot, and deterministic configuration, coverage validation is reproducible. AI output cannot introduce nonexistent questions or silently replace a deterministic gap with a fabricated match.

### FR-02 — Candidate and resume analysis
- Store candidate details under the active tenant.
- Resume analysis identifies relevant claims, matched requirements, gaps, and questions to verify.
- AI-generated claims are leads for interview validation, not verified facts.

**Acceptance:** Candidate data and resume-derived content cannot be accessed across tenants; report labels distinguish resume claims from interview evidence.

### FR-03 — Interview execution
- Start from a saved/versioned interview plan.
- Preserve adaptive question selection and interviewer-controlled question selection.
- Record answer outcomes, evidence quotes, knowledge-point status, notes, follow-up, and timestamps.
- Track session elapsed time and time-budget overrun.
- Allow pause/resume; time accounting must be explicit and consistent.
- Do not auto-submit an answer or force a question transition when time expires.

**Acceptance:** Refreshing/reopening a session does not lose persisted interview data. Timer behavior is deterministic and documented. The interviewer can continue after an overrun.

### FR-04 — Evaluation and report
- Generate topic and competency scorecards.
- Show score, evidence, confidence, coverage, gaps, and reason for recommendation.
- Keep interviewer feeling and communication separate from technical score.
- Keep AI-generated assessment drafts visibly marked as drafts until accepted/edited by the interviewer.

**Acceptance:** Every displayed score can be traced to its rubric and source evidence; missing evidence is not treated as a zero-quality candidate without explanation.

### FR-05 — Candidate comparison
- Compare candidates for one position and compatible blueprint/rubric versions.
- Show side-by-side competency scores, evidence coverage, confidence, strengths, gaps, and unresolved questions.
- Do not create a single opaque winner score.

**Acceptance:** Mismatched rubric versions are disclosed and comparisons are either normalized through an explicit versioned mapping or marked non-equivalent.

### FR-06 — Tenant, identity, and audit
- Enforce tenant ownership in server-side data access and mutation paths.
- Enforce role permissions independently of frontend visibility.
- Treat global content as immutable to tenant users.
- Record security-relevant mutations and human decision changes in audit history.

**Acceptance:** Negative tests prove that Tenant A cannot read, modify, review, retire, import over, or export Tenant B data, and cannot mutate global content.

### FR-07 — Bilingual experience
- Support Arabic RTL and English LTR for the full core workflow and exported reports.
- Preserve code blocks, identifiers, and technical tokens in LTR where appropriate.

**Acceptance:** Critical workflows and report snapshots pass both language modes.

## 7. Explicitly deferred

### Phase 2 — Practical engineering
- Isolated coding execution sandbox.
- Public and hidden test cases, automated grading, attempt history.
- Language runtimes beginning with Java, then Python/JavaScript.
- Practical system-design workspace/diagram submission.

The existing static code-review/diff tool remains non-executing. Never execute candidate code in the main Rust API process.

### Phase 3 — Voice and learning
- Candidate voice interview, WebRTC, TTS, and candidate speech pipeline.
- Interview replay and audio/video recording.
- Autonomous AI interviewer.
- Candidate self-practice and personalized study coach.

Existing interviewer-side dictation may be retained as a convenience feature.

### Phase 4 — Enterprise extensions
- SAML/OIDC SSO and SCIM.
- Calendar scheduling and notifications.
- Advanced retention, legal hold, export/delete workflows, and regional data policies.
- Advanced custom branding and enterprise integrations.
- ATS integrations; do not build a full ATS or offer-management system.

## 8. Non-functional requirements

- **Security:** deny-by-default authorization, tenant-scoped persistence, secure secret handling, TLS in remote deployments, bounded uploads, safe exports, and no secrets in URLs/logs.
- **Reliability:** explicit AI timeouts, bounded retries, deterministic fallback, graceful provider failure, and no duplicate interview submissions.
- **Auditability:** versioned job blueprint, question snapshots, scoring rubric, AI provider/model/prompt metadata, and decision history.
- **Performance:** keep the local-first experience responsive; establish measurable API/UI targets before public launch.
- **Accessibility:** keyboard-operable interview flow, visible focus, semantic controls, and readable contrast.
- **Portability:** preserve SQL portability where practical, but do not claim PostgreSQL runtime support until an actual adapter and integration tests exist.
- **Privacy:** collect only necessary candidate data; define retention and deletion behavior before accepting production customer data.

## 9. MVP release gates

The MVP is not release-ready until:
1. Global question-bank mutation and tenant-isolation findings are fixed and covered by regression tests.
2. AI blueprint output is fully integrated, validated, persisted, and reproducible.
3. Full Rust tests and frontend checks pass in CI on the release commit.
4. Core end-to-end journey passes for both Arabic and English.
5. Security negative tests cover all tenant-sensitive resources and exports.
6. Reports clearly distinguish evidence, AI suggestions, confidence, and human decisions.
7. Deployment, backup/restore, secret configuration, and data-retention procedures are documented.
