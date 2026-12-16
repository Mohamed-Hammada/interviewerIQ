# Java Interview Assistant: Plan and Agent Prompt

*For the interviewer. Everything under THE PROMPT is written for your local coding agent; paste it as the first message.*

## How to use this document

1. Create an empty project folder, for example `E:\MyPrograms\vsCodeWorkspace\java-interview-assistant`, and open it in VS Code with your coding agent (Claude Code, Copilot agent mode, Cline, or similar). The agent needs permission to read your interviews folder and write only inside the new project folder.
2. Paste everything under **THE PROMPT** as the first message.
3. The agent stops after Stage 0 (analysis and proposal, no code). Read its six documents, reply `approved` or send corrections, and it builds phase by phase.
4. Every question the agent writes is saved as `draft`. Review them before real interviews: a wrong model answer is worse than none.

## The plan at a glance

- **Stage 0:** inspect your old questions, find weak and missing ones, propose the question format, adaptive workflow, database schema and stack. No code. You approve.
- **Phase 1:** project skeleton, SQLite and migrations, question bank loaded from files (core topics first).
- **Phase 2:** interview sessions, adaptive next-question suggestions, scoring, notes, interviewer feeling score.
- **Phase 3:** business-domain module, leadership and system-design module, reports and exports.
- **Phase 4:** responsive UI polish, Arabic RTL, question-bank management screens, tests, documentation.

---

## THE PROMPT

### 1. Role and mission

You are a senior Java full-stack engineer and technical-interview designer. Build **Java Interview Assistant**: a local-first, bilingual (Arabic RTL and English LTR), responsive web application that helps a human interviewer run structured technical interviews for Java Backend Developers, Senior Developers, Technical Leads and Software Architects.

Its central purpose is to help the interviewer tell apart a candidate who genuinely understands a concept from one who memorized definitions or rehearsed answers.

Non-goals: this is NOT an automated hiring system. It has no candidate-facing AI, no cloud service, no paid AI API and no internet dependency. The app suggests; the interviewer decides.

### 2. How you must work

- Work in stages. After Stage 0, STOP and wait for my approval. After every phase, stop with a summary and wait.
- The interviews folder is read-only: never modify, rename, move or delete anything there. Work on copies.
- Never hardcode questions in source code. Questions live in data files and the database.
- Keep it simple: no unnecessary frameworks, no microservices, no Docker for this app.
- Offline first: no CDN. Vendor all JS, CSS and fonts locally.
- Ask me only questions that block progress. Otherwise write an assumption in `DECISIONS.md` and continue.
- Keep `PROGRESS.md` (done, next, open questions) and `DECISIONS.md` (decision, alternatives, reason) up to date, and commit with git at the end of each phase.
- At the end of each phase report: what was built, how to run it, real test results (run the tests, do not guess), known limitations, and what you need from me.
- Technical accuracy matters. Mark every question and expected answer `status: draft`. If you are unsure of a fact, tag it `needs_verification` instead of guessing.

### 3. Tools and runtime (explained)

Default stack, because I am a Java developer and will maintain it myself. In Stage 0, confirm it or challenge it with reasons.

- **Java 21 LTS + Maven Wrapper:** language runtime and build. Run `java -version` and `mvnw -v` first and tell me what is installed. If something is missing, tell me how to install it; do not silently change stack.
- **Spring Boot 3.x:** web server, dependency injection, validation. Produces one runnable jar.
- **SQLite via `org.xerial:sqlite-jdbc`:** one file, `data/interview.db`, no database server. Enable `PRAGMA foreign_keys=ON` and WAL mode.
- **Flyway:** versioned SQL migrations in `src/main/resources/db/migration`, portable SQL only (see section 12).
- **Persistence:** Spring Data JPA/Hibernate with the SQLite community dialect, or Spring `JdbcClient` with repository classes. Choose one in Stage 0 and justify it by how easily we can move to PostgreSQL. SQLite does not enforce column types strictly, so validate in the application layer.
- **Thymeleaf + HTMX:** server-rendered pages with small partial updates; no Node.js toolchain needed.
- **Bootstrap 5 (has an official RTL build) + small custom CSS with logical properties:** responsive layout. Bundle a local Arabic font (Noto Naskh Arabic or Noto Sans Arabic).
- **Jackson YAML + JSON Schema validation:** read and validate the question-bank files.
- **JUnit 5, AssertJ, Spring Boot Test/MockMvc:** tests. Playwright for UI smoke tests only if it works offline.
- **Git:** version control.

Runtime requirements: Windows 10/11 (Linux and macOS also fine), JDK 21, about 512 MB free RAM, any modern browser, no internet. Start with `mvnw spring-boot:run`, then open `http://localhost:8080`. The data folder is configurable, and the app copies the DB file to a `backups/` folder on startup (keep the last 7).

Fallback if Java is not acceptable: Python 3.12 + FastAPI + SQLAlchemy + Alembic + Jinja2 + HTMX with the same architecture.

### 4. Stage 0: discover and propose (NO application code yet)

Inspect `E:\MyPrograms\vsCodeWorkspace\Notes\about my job\interviews`.

1. List every file with type and size. Extract the text of each one: `.md` and `.txt` directly; `.docx`, `.xlsx` and `.pdf` with a script or library. If a file cannot be read, tell me; never skip it silently. Save extracted copies in `docs/stage0/source-copy/`.
2. Build one inventory, `docs/stage0/inventory.csv`: source file, original text, language, topic guess, question type, level guess, verdict.
3. Give every existing question a verdict: **KEEP**, **IMPROVE** (rewrite as a scenario), **MERGE** (duplicate of another) or **DROP** (outdated, trivial, ambiguous or wrong). Treat as outdated things like Java 8-only answers, `WebSecurityConfigurerAdapter`, legacy Keycloak adapters and deprecated Docker or Kubernetes usage.
4. Compare coverage with the taxonomy in section 7 and list missing topics.
5. Write these documents in `docs/stage0/`:
   - `01-current-bank-summary.md`: counts per file, topic and type; language mix; quality observations.
   - `02-weaknesses-and-gaps.md`: duplicates, outdated, purely theoretical and weak questions; missing topics.
   - `03-question-structure.md`: the final question format (section 6, with your improvements) and five fully worked examples converted from my real questions, one per level.
   - `04-adaptive-workflow.md`: the engine rules (section 8) as a Mermaid flow diagram plus a worked example.
   - `05-database-schema.md` and `schema-draft.sql`: tables, keys, a Mermaid ERD, portability notes.
   - `06-tech-stack.md`: final stack, versions, runtime requirements, Windows install steps, risks.
6. STOP. Give me a ten-line summary and wait for approval.

### 5. Question design: understanding versus memorization

This is the most important section.

- From Level 2 upward, every question starts with a realistic situation (a symptom, a constraint, a failing system or a decision), never "What is X?" or "Define X". Level 1 may be lighter but should still avoid pure definitions.
- Convert my old direct questions. Example: "Explain HashMap internals" becomes "A cache backed by a HashMap gets slower as it grows, and a thread dump shows threads busy inside `HashMap.get`. What could cause this and how would you confirm it?"
- Mix question types: **scenario**, **troubleshooting** (symptom to cause), **code-reading** (short snippet with a hidden bug), **trade-off** (choose between A, B, C under constraints), **failure-mode** (what happens when X dies), **teach-back** (explain it to a junior), **experience** (a real case from their own work).
- Every question includes a depth-probe ladder for the interviewer: WHAT, then WHY (the mechanism), then WHAT IF (a **twist**: change one constraint so the textbook answer breaks), then HOW WOULD YOU VERIFY (tool, metric, command), then WHEN WOULD YOU NOT DO THIS.
- Every question from Level 2 upward has a `twist_probe`.
- Signs of memorization (shown to the interviewer as a checklist): correct definition but fails the twist; buzzwords without mechanism; cannot say when NOT to use something; cannot describe a failure mode; the same answer whatever the context; no concrete numbers, tools or commands; no example from their own work; contradicts an earlier answer.
- Signs of understanding: explains why, not only what; names edge cases and limits; adapts when constraints change; says how they would verify (logs, `jstack`, `EXPLAIN`, metrics); gives specific past incidents with details; says "I don't know, but I would check..." honestly.
- Confidence and fluency are not competence. Communication is recorded separately and never added to the technical score.
- Arabic is clear Modern Standard Arabic. Technical terms stay in English inside Arabic text (Thread, HashMap, Kafka, Pod). EN and AR carry the same meaning, not a word-for-word translation. Code, identifiers and commands are always LTR.
- Do not ask for trivia (default values, version numbers, flag names) unless it matters in practice.
- Each question has a short expected-answer outline for the interviewer, never a script to read aloud.

### 6. Question data format

Questions live in `question-bank/<topic>.yaml` (validated by a JSON Schema) and are imported into SQLite on first run and on demand. Import is idempotent, keyed by `id`. Example:

```yaml
id: JAVA-CONC-L1-0001
topic: java-core
subtopic: concurrency
level: 1                      # 1 basic, 2 practical, 3 advanced, 4 production, 5 architecture/leadership
type: scenario                # scenario | troubleshooting | code-reading | trade-off | failure-mode | teach-back | experience
roles: [backend, senior, lead, architect]
status: draft                 # draft | reviewed | retired
source: new                   # or the original file name
en:
  question: 'You have a Java application processing multiple requests at the same time. What problems might occur when several threads access shared data?'
  scenario: 'An order service keeps a static counter of processed orders.'
ar:
  question: 'لديك تطبيق Java يعالج عدة طلبات في نفس الوقت. ما المشكلات التي قد تحدث عندما تصل عدة Threads إلى نفس البيانات المشتركة؟'
  scenario: 'خدمة الطلبات تحتفظ بعداد static لعدد الطلبات المعالجة.'
knowledge_points:
  - {id: kp-race, text: 'Race condition / lost update'}
  - {id: kp-atomic, text: 'count++ is not atomic'}
  - {id: kp-visibility, text: 'Visibility problem (no happens-before)'}
strong_indicators: ['Walks through an interleaving of two threads', 'Mentions visibility, not only races']
weak_indicators: ['Only says use synchronized everywhere', 'Cannot explain why count++ breaks']
misconceptions: ['Believes volatile makes count++ safe']
twist_probe:
  en: 'The counter is now read by a dashboard thread that never writes. Do you still need synchronization?'
  ar: 'أصبح العداد يُقرأ من Thread خاص بلوحة المراقبة ولا يكتب عليه أبدا. هل ما زلت تحتاج إلى synchronization؟'
hints:
  en: ['Ask them to trace two threads executing count++ step by step']
  ar: ['اطلب منه تتبع Threads اثنين وهما ينفذان count++ خطوة بخطوة']
links:
  followups: [{to: JAVA-CONC-L2-0001, when: strong, probes: [kp-race]}]
  easier: []
  harder: [JAVA-CONC-L2-0001]
evaluation_criteria: ['Identifies at least two distinct hazards', 'Explains the mechanism, not just names']
```

Rules: the `en` and `ar` question and scenario are both mandatory. Interviewer-only guidance (indicators, misconceptions, criteria) must exist in English; Arabic is optional in v1. IDs are stable and never reused. Editing a question creates a new version; past interviews keep the version they used.

### 7. Topic taxonomy (minimum coverage)

For each subtopic write questions across levels 1 to 5 where that makes sense, at least two per level for core topics. Quality beats quantity: aim for roughly 350 to 500 good questions by the end of Phase 4. Phase 1 must cover the core topics deeply; the others can start with levels 1 to 3.

1. **Java Core:** OOP and the four pillars, Collections, HashMap internals, equals/hashCode, Generics, Exceptions, Streams and Lambdas, JVM memory and Garbage Collection, multithreading and concurrency, CompletableFuture, performance tuning, modern Java 17/21 features.
2. **Engineering principles:** SOLID, DRY/KISS/YAGNI, ACID, CAP, design patterns, Clean Architecture, Domain-Driven Design, Dependency Injection, code quality, unit and integration testing.
3. **Spring ecosystem:** Core/IoC, Boot (auto-configuration, actuator), Security, Data JPA and Hibernate (N+1, lazy loading, caching), Transactions (propagation, rollback rules, proxy pitfalls), AOP, configuration and profiles, bean lifecycle, DI internals, REST controllers and error handling.
4. **Microservices:** REST design, sync vs async communication, API Gateway, service discovery, circuit breaker, retry and timeout, distributed transactions, Saga, Outbox, idempotency, event-driven architecture, distributed tracing.
5. **Messaging:** Kafka (partitions, consumer groups, offsets, ordering, delivery semantics, rebalancing, retries and dead-letter topics, lag), RabbitMQ (exchanges, queues, bindings, ack/nack, dead-letter exchanges, prefetch), choosing between Kafka, RabbitMQ and SQS.
6. **Databases and caching:** SQL and query optimization, indexes, transactions and isolation levels, locking and deadlocks, normalization, replication, sharding, connection pooling, performance troubleshooting, Redis and caching strategies (cache-aside, invalidation, stampede).
7. **Networking:** TCP vs UDP, HTTP/HTTPS, DNS, TLS/SSL, load balancing, reverse proxy, timeouts, network troubleshooting.
8. **Docker and Kubernetes:** images and containers, networking, volumes, multi-stage builds, Pods, Deployments, Services, ConfigMaps and Secrets, Ingress, liveness and readiness probes, requests and limits, HPA, troubleshooting CrashLoopBackOff and OOMKilled.
9. **AWS:** EC2 (instance types, security groups, Auto Scaling, load balancers), VPC basics, IAM roles and least privilege, S3, RDS, **SQS** (standard vs FIFO, visibility timeout, DLQ), **SNS** (fan-out, SNS plus SQS), **CloudWatch** (metrics, logs, alarms), Lambda basics, ECS/EKS overview, Secrets Manager, Route 53, CloudTrail.
10. **Monitoring and observability:** Prometheus, Grafana, Loki, metrics/logs/traces, log aggregation, alerting, dashboards, correlation IDs, SLI/SLO/SLA, production incident investigation.
11. **Identity and access:** Keycloak, OAuth 2.0, OpenID Connect, JWT, authentication vs authorization, access and refresh tokens, RBAC, client credentials, token validation, identity federation.
12. **System design:** high availability, scalability, fault tolerance, distributed caching, rate limiting, message queues, consistency models, data partitioning, capacity planning, trade-offs, payment and financial systems.
13. **Business domain** (section 10) and **Leadership** (section 11).
14. **Optional extras (mark as optional modules):** Git and CI/CD, Linux troubleshooting, API security (OWASP).

### 8. Adaptive interview engine

The interview is dynamic, not a fixed list. Concepts: an **interview plan** (role, chosen topics, topic weights, time budget), a **topic cursor** (current level and ceiling), and a **question graph** (the `links` in each question).

After each answer the interviewer taps one outcome, and the engine suggests what to ask next:

- **EXCEPTIONAL:** offer to jump straight to Level 4 or 5 in this topic, or close the topic.
- **STRONG** (genuine understanding): suggest a harder related question (level + 1) using `harder`, or `followups` with `when: strong`.
- **CORRECT** (right but shallow): suggest the twist probe, or a level + 1 question.
- **PARTIAL:** suggest a follow-up at the same level that probes what was missed. The interviewer ticks each knowledge point as hit, partial or missed; the engine ranks questions whose `probes` include the missed points.
- **MEMORIZED** (definition without application): suggest a practical scenario or twist at the same or a lower level, and flag the answer `memorization_suspected`.
- **INCORRECT:** suggest an easier related question (level - 1) or one on the prerequisite concept, and record a knowledge gap.
- **NO ANSWER:** offer to skip or move to the next topic. Record "not demonstrated", which is different from "wrong".

Topic ceiling and closing:

- The **ceiling** is the highest level where the candidate gave a Good (4) or better answer.
- Two consecutive failures at the same level suggest closing the topic with ceiling = level - 1.
- A topic also closes when Level 5 is passed, the time box is reached, or the interviewer ends it.

Suggestion algorithm: a pure, deterministic function `suggestNext(sessionState, questionBank)` that returns up to three ranked suggestions, each with a one-line reason such as "Because the answer missed visibility (kp-visibility)". No I/O, no AI, no randomness (tie-breaks are seedable), fully unit-tested. Priority order:

1. Explicit links that match the outcome.
2. Same subtopic, target level, not yet asked, suitable for the role, probing missed knowledge points.
3. Another subtopic of the same topic.
4. The next topic in the plan.

Never repeat a question in a session; avoid more than three consecutive questions in one subtopic unless the interviewer chooses; prefer question types not used yet.

Starting level: Backend Developer starts at Level 2, Senior at Level 3, Lead and Architect at Level 3 for core topics and Levels 4 to 5 for system design and leadership. The interviewer can override.

Interviewer control: the app never forces progression. The interviewer can search and browse the bank, pick any question, type an ad-hoc question (logged in the session), reorder topics, skip, go back, or jump to any level. Log whether each question was suggested, manual or ad-hoc.

Graph validation at load: all links resolve, no cycles in `harder` chains, and warnings where a Level 2+ question has no easier option or a Level 1 to 4 question has no harder option in the same subtopic.

### 9. Scoring

Scale (always show these labels): 1 Poor, 2 Weak (memorized definitions, cannot apply), 3 Basic, 4 Good, 5 Strong, 6 Expert.

Per answer, the interviewer records:

- Score 1 to 6 (required) and the outcome class from section 8.
- Optional 1 to 6 ratings for **Practical understanding**, **Problem-solving**, **Depth of knowledge** and **Communication**.
- Memorization flag: none, suspected, confirmed.
- Knowledge-point checklist (hit, partial, missed), hints used, time spent, and written notes (autosave).

Aggregation (configurable in Settings, with the formulas shown on a Help page):

- **Subtopic and topic score:** start with the plain mean of answer scores, shown together with the **ceiling level** and the number of answers. Do not weight failures at higher levels more heavily. Propose and justify your formula in Stage 0.
- **Confidence of assessment** per topic (Low, Medium, High) with a visible reason. Default: High means at least 3 scored answers across at least 2 levels, no unresolved memorization flag and scores within a 2-point range; Low means fewer than 2 answers or an unresolved flag; otherwise Medium. Thresholds in Settings.
- **Section scores:** Technical overall (weighted mean of topic scores using role-profile weights), Business understanding, System design, Leadership, Problem-solving (mean of that rating across all answers). Communication is reported separately and never mixed into Technical.
- **Interviewer Feeling Score (1 to 10):** one per interview, optionally one per topic. Stored in separate fields and never used in any calculation. Reports show it next to the technical score and show a neutral "review the evidence" notice when they diverge strongly (for example feeling 8 or more with technical below 3.0, or feeling 4 or less with technical above 4.5).
- **Recommended role level:** a rule-based suggestion from thresholds in Settings (for example Senior requires core-topic ceilings of Level 4 and a system design score of 4 or more), always shown with the evidence behind it.
- **Final recommendation** (Strong Hire, Hire, Maybe / Additional Interview, No Hire) is chosen by the interviewer, with a required written rationale. The report explains how the recorded evidence relates to the choice and notes neutrally if they disagree. It never blocks the interviewer.
- **Fairness guardrails:** scoring and suggestions never use name, gender, nationality, age, photo, religion or similar attributes. Collect only what the interview needs. The interviewer can delete a candidate and all related data.

### 10. Business-domain assessment

The candidate explains a project they actually worked on. It must work for any domain. The interviewer picks a domain template (Generic, Payments/FinTech, E-commerce, Healthcare, Telecom, Logistics) or defines a custom one, and types the project name and the candidate's role. Questions are templates with placeholders such as `{project}` and `{main_entity}`.

Six stages, each with questions at several levels:

1. **Context:** what problem the project solves, who the users are, how success is measured.
2. **Entities and flow:** the main business entities; walk through the complete flow end to end (ask them to draw it).
3. **Rules and edge cases:** business rules, critical edge cases, what happens when rules conflict.
4. **Failure and consistency:** what happens when a transaction fails midway; how data consistency and business integrity are kept; how mismatches are found and fixed.
5. **Integrations:** external systems, contracts, timeouts, unknown outcomes, retries, reconciliation.
6. **Contribution verification:** what they personally built, one bug they fixed, one decision they argued for, one thing they would change. Watch "we" versus "I", and check consistency with their earlier technical answers.

Payments extension (shown when the domain is payments): Cash In and Cash Out, P2P, P2M, M2P, wallets and double-entry ledger, remittance, reconciliation, settlement, refunds and reversals, idempotency keys, double spending and race conditions, transaction state machine and lifecycle, timeouts with unknown status, payment failure handling.

The result is a separate **Business understanding score** with its own confidence level.

### 11. Leadership and system-design assessment

For Senior, Lead and Architect candidates. Use realistic scenarios, never "define leadership".

- **System design from scratch** (for example a wallet and ledger service, a payment gateway integration, a notification service, a rate limiter): scored with a rubric (1 to 6 each) covering requirements clarification, estimation, high-level design, data model, scaling, failure handling, trade-offs, observability and security.
- **Traffic growth and bottlenecks:** for example "traffic grows 10x in a quarter; where does it break first and how do you find out?"
- **Architecture choices:** monolith vs microservices, Kafka vs RabbitMQ vs SQS, sync vs async, build vs buy.
- **Leadership scenarios:** managing technical debt, reviewing a pull request (provide a snippet with real problems), mentoring a developer who repeats the same mistake, resolving a disagreement between two seniors, estimation and delivery, balancing a business deadline with quality, deciding under uncertainty.
- **Production incident simulation:** a **staged scenario** type where the interviewer reveals clues step by step (alert, dashboard, log line, thread dump) and records what the candidate asks for and concludes at each step. Support `scenario_steps` in the question format for this.

Results are the System design score and the Leadership score.

### 12. Database design and portability

Propose the final schema in Stage 0. Expected entities: topic, subtopic, question, question\_version, question\_text (per language), knowledge\_point, question\_link (type: followup, easier, harder, probe, alternative; with the `when` outcome), question\_tag, candidate, interview\_template, interview\_session, session\_topic (ceiling, status), session\_question (order, origin: suggested, manual or ad-hoc, snapshot of the question version), answer\_evaluation, answer\_knowledge\_point\_result, score\_snapshot (history), interviewer\_note, business\_assessment, domain\_template, report\_export, app\_setting. Include an `interviewer` table so multi-user support can be added later even though v1 is single-user.

Portability rules (so we can move to PostgreSQL later):

- Text UUID primary keys generated by the application; ISO-8601 UTC timestamps; booleans stored consistently.
- Standard SQL only: no SQLite-specific functions, no reliance on rowid, no JSON1 queries. Store structured lists in child tables, or in a JSON text column that only the application reads and writes.
- Every schema change is a Flyway migration; never edit an applied migration.
- Foreign keys ON, an index for every foreign key, and soft delete (`retired`) for questions used in past sessions so history never breaks.
- Add one test that runs all migrations on an empty database, and document how to run the same migrations against PostgreSQL later.

### 13. User interface

A professional, clean interviewer dashboard, responsive from phone to wide desktop (mobile-first; the main use is a laptop or tablet during the interview).

Sections: Dashboard, Question Bank, Topics and Categories, Start New Interview, Active Interview, Candidate History, Interview Reports, Settings.

**Active Interview screen:**

- Candidate and role/seniority header with a timer; progress across topics; current topic and level.
- The question in Arabic and English (side by side on wide screens, stacked on narrow ones, with a toggle for AR, EN or both), plus the scenario.
- Depth-probe ladder and the twist probe; hints and expected knowledge points (collapsible, interviewer-only); the memorization-signs checklist.
- Evaluation controls: outcome, 1 to 6 score, optional dimension ratings, knowledge-point checklist; notes box with autosave.
- Suggested next questions with reasons; easier and harder buttons; manual question picker and ad-hoc question.
- Score entry per question and per section, and the Interviewer Feeling Score.
- Keyboard shortcuts for outcome and score; large tap targets.

**Candidate view:** a toggle that shows only the question text and scenario, so the interviewer can share the screen without revealing indicators or hints.

**RTL and bilingual correctness:**

- The whole UI can switch between Arabic and English using message bundles.
- Set `lang` and `dir` on each text block according to its language. Use `dir="auto"` or `<bdi>` for mixed text, and keep code, commands and identifiers LTR.
- Use CSS logical properties (`margin-inline-start`, `padding-inline-end`) so layouts mirror correctly, and check how Arabic punctuation renders.
- Accessible: sufficient contrast, labels, keyboard navigation.

### 14. Question and bank management

- Add, edit and delete (retire) questions. Edit the Arabic and English versions side by side. Define level, type, knowledge points, indicators, misconceptions, twist probe, hints and evaluation criteria.
- Relationship editor for followup, easier, harder, probe and alternative links.
- Add custom topics and subtopics.
- Import and export question banks as YAML, JSON and CSV, with clear validation errors. Detect likely duplicates.
- Review workflow: filters for `draft`, `needs_verification` and "Arabic needs review", and a one-click "mark as reviewed".

### 15. Reports and exports

At the end of an interview generate a structured report: overall technical score; topic scores with ceiling and confidence; business, system design, leadership and problem-solving scores; communication (separate); Interviewer Feeling Score; strong areas; weak areas; knowledge gaps; possible memorized answers (with the question, the answer notes and the failed twist); areas requiring further verification; recommended role level; the interviewer's final recommendation with rationale. Every statement links back to its evidence (question ID, score, note).

Export as Markdown, print-friendly HTML (use the browser's Save as PDF), JSON and CSV. The report language is selectable (AR or EN). Support multiple candidates and several sessions per candidate, with the history of questions, answers, scores and notes.

### 16. Phases and acceptance criteria

- **Stage 0:** the six documents above. Done when I approve them.
- **Phase 1:** project skeleton, Flyway migrations, SQLite, question-bank loader and validator, read-only Question Bank and Topics screens, and question bank v1 for the core topics (topics 1 to 8 in section 7) built from my old questions plus new ones. Done when the app starts with one command, the bank loads, and the validation tests pass.
- **Phase 2:** candidates, interview templates, sessions, the Active Interview screen, adaptive suggestions, scoring, notes and the feeling score. Done when a full mock interview can be run and resumed after a restart.
- **Phase 3:** business-domain module, leadership and system-design module (including staged scenarios), report generation and exports. Done when a finished interview produces a complete report in AR and EN.
- **Phase 4:** responsive and RTL polish, bank management screens, remaining topics, tests, documentation. Done when the checklist in section 17 passes.

Write the question bank topic by topic in this order, committing after each: Java Core and concurrency, Spring, microservices, databases, messaging, AWS, Docker and Kubernetes, observability, IAM, networking, engineering principles, system design, leadership, business domain. For each batch: generate, run the bank validator, fix, commit.

### 17. Quality, tests and documentation

- Clean, modular, layered code: UI (controllers and templates), business logic (engine, scoring, reporting), persistence (repositories). The adaptive engine and scoring have no dependency on web or database classes.
- Validation on every input, reliable persistence, no unnecessary complexity.
- **Unit tests:** adaptive engine (every outcome, ceiling logic, no repeats, role starting level), scoring and aggregation, confidence rules, divergence notice, import validator.
- **Integration tests:** migrations on an empty SQLite file, repositories, import/export round trip, report generation.
- **Web tests:** MockMvc for the main screens; check `dir="rtl"` and `lang="ar"` on Arabic content.
- **Bank validator** (runs at import and in tests): every question has EN and AR text, a level, knowledge points, and strong and weak indicators; Level 2+ has a `twist_probe`; all links resolve; no cycles; Level 2+ questions do not start with "What is" or "Define"; IDs are unique.
- **Documentation:** `README.md` (run on Windows in three commands), `ARCHITECTURE.md`, `QUESTION-AUTHORING-GUIDE.md`, `USER-GUIDE.md`, schema ERD.
- Everything works with no internet connection and no paid service.

### 18. Start now

Begin with Stage 0. Do not write application code yet. First report which tools you found (`java`, `mvn`, `git`, `python`), then inspect the interviews folder as described in section 4, and stop after the ten-line summary to wait for my approval.
