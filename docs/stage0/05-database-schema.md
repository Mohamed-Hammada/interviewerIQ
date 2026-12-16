# Stage 0 — 05. Database Schema & PostgreSQL Portability

## 1. Portability Guarantees (SQLite Now -> PostgreSQL Ready)
- **Primary Keys**: Application-generated `TEXT` UUIDv4 (`VARCHAR(36)` / `TEXT` works identically in SQLite and PostgreSQL).
- **Timestamps**: ISO-8601 UTC strings (`YYYY-MM-DDTHH:MM:SSZ`) stored in `TEXT`.
- **Booleans**: `INTEGER NOT NULL DEFAULT 0 CHECK (col IN (0, 1))` (or cleanly mapped in repository layer).
- **Standard ANSI SQL Only**: Zero `AUTOINCREMENT`, zero `rowid`, zero SQLite `json_extract` queries. Structured lists (`question_text`, `knowledge_point`, `question_link`, `question_tag`, `answer_knowledge_point_result`) live in normalized child tables with foreign keys and explicit indexes.
- **Immutable History**: Editing a question inserts a new `question_version` row and updates `question.current_version_id`. Past `session_question` rows hold `question_version_id` + a JSON snapshot so historical interviews never mutate. Deleting a question sets `status = 'retired'`.

## 2. Entity-Relationship Diagram

```mermaid
erDiagram
    TOPIC ||--o{ SUBTOPIC : contains
    TOPIC ||--o{ QUESTION : categorizes
    SUBTOPIC ||--o{ QUESTION : narrows
    QUESTION ||--|{ QUESTION_VERSION : versions
    QUESTION_VERSION ||--|{ QUESTION_TEXT : localizes
    QUESTION_VERSION ||--o{ KNOWLEDGE_POINT : defines
    QUESTION ||--o{ QUESTION_LINK : connects
    QUESTION ||--o{ QUESTION_TAG : tags
    INTERVIEWER ||--o{ INTERVIEW_SESSION : conducts
    CANDIDATE ||--o{ INTERVIEW_SESSION : attends
    INTERVIEW_TEMPLATE ||--o{ INTERVIEW_SESSION : configures
    DOMAIN_TEMPLATE ||--o{ BUSINESS_ASSESSMENT : structures
    INTERVIEW_SESSION ||--|{ SESSION_TOPIC : tracks
    INTERVIEW_SESSION ||--o{ SESSION_QUESTION : asks
    SESSION_QUESTION ||--o| ANSWER_EVALUATION : evaluates
    ANSWER_EVALUATION ||--o{ ANSWER_KNOWLEDGE_POINT_RESULT : checks
    INTERVIEW_SESSION ||--o{ INTERVIEWER_NOTE : logs
    INTERVIEW_SESSION ||--o| BUSINESS_ASSESSMENT : assesses_domain
    INTERVIEW_SESSION ||--o{ SYSTEM_DESIGN_RUBRIC : scores_design
    INTERVIEW_SESSION ||--o{ SCORE_SNAPSHOT : snapshots
    INTERVIEW_SESSION ||--o{ REPORT_EXPORT : exports
```

## 3. Scoring & Confidence Formulas
- **Topic Score**: Plain unweighted arithmetic mean of scored answers in that topic ($\bar{s} = \frac{1}{n}\sum_{i=1}^{n} s_i$), displayed alongside **Topic Ceiling** ($\max \{ \text{level}_i \mid s_i \ge 4 \}$) and answer count $n$. Higher-level exploratory misses are not double-penalized.
- **Topic Confidence**:
  - `HIGH`: $n \ge 3$ answers across $\ge 2$ distinct levels, $0$ unresolved memorization flags (`suspected`/`confirmed`), and $\max(s) - \min(s) \le 2$.
  - `LOW`: $n < 2$ answers OR any unresolved memorization flag.
  - `MEDIUM`: All other cases.
- **Overall Technical Score**: Role-weighted mean across technical topics: $\frac{\sum w_t \cdot \bar{s}_t}{\sum w_t}$. Communication and Interviewer Feeling Score (1–10) are **never** included in this formula.
