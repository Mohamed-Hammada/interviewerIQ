# Stage 0 — 04. Adaptive Interview Workflow

## 1. Adaptive Engine Flow Diagram

```mermaid
flowchart TD
    Start["Start Session (Role Profile -> Starting Level)"] --> Pick["Select Topic Cursor & Initial Question"]
    Pick --> Ask["Ask Question (EN / AR / Candidate View)"]
    Ask --> Eval["Record Outcome, Score (1-6), KPs (Hit/Partial/Missed), Memo Flag, Notes"]
    Eval --> Ceiling["Update Topic Ceiling (if Score >= 4) & Failure Streak"]
    Ceiling --> CheckClose{"2 Consecutive Failures at Level OR Passed L5 OR Timebox?"}
    CheckClose -- Yes --> SuggestClose["Recommend Closing Topic (Ceiling = Level - 1 on failures) + Offer Next Topic"]
    CheckClose -- No --> OutcomeSwitch{"Answer Outcome"}
    OutcomeSwitch -- EXCEPTIONAL --> Jump45["Suggest Jump to L4/L5 in Topic or Close Topic"]
    OutcomeSwitch -- STRONG --> Harder["Suggest Harder Link (L+1) or Followup(when=strong)"]
    OutcomeSwitch -- CORRECT --> TwistOrUp["Prompt Twist Probe or Suggest L+1 Question"]
    OutcomeSwitch -- PARTIAL --> ProbeMissed["Rank Same-Level Questions Probing Missed KPs"]
    OutcomeSwitch -- MEMORIZED --> PracticalCheck["Flag memorization_suspected + Suggest Practical/Troubleshooting at L or L-1"]
    OutcomeSwitch -- INCORRECT --> Easier["Record Knowledge Gap + Suggest Easier Link (L-1)"]
    OutcomeSwitch -- NO_ANSWER --> SkipOrNext["Record Not Demonstrated + Offer Skip or Next Topic"]
    Jump45 & Harder & TwistOrUp & ProbeMissed & PracticalCheck & Easier & SkipOrNext & SuggestClose --> Rank["Pure Deterministic Ranker (Top 3 + Reason)"]
    Rank --> Control["Interviewer Decides: Accept Suggestion | Manual Pick | Ad-Hoc Question"]
    Control --> Ask
```

## 2. Deterministic Ranking Rules (`suggest_next`)
1. **Priority 1 — Explicit Graph Links**: Match `followups` where `when == outcome`, or `harder` (for `STRONG`/`CORRECT`/`EXCEPTIONAL`), or `easier` (for `INCORRECT`/`MEMORIZED`), filtered by unasked questions.
2. **Priority 2 — Missed Knowledge-Point Probing**: Same subtopic & target level, compatible with candidate role, ranked by overlap between `missed_kps` and question `knowledge_points` / `probes`.
3. **Priority 3 — Subtopic Rotation**: If 3 consecutive questions were asked in the same subtopic (or subtopic exhausted), pivot to an unasked subtopic in the same topic at the target level, preferring unused question `type`s.
4. **Priority 4 — Next Planned Topic**: Move to the highest-weight open topic in the session plan at the role's starting level (`Backend=L2`, `Senior=L3`, `Lead/Architect=L3 core, L4-5 System Design/Leadership`).

## 3. Worked Walkthrough
- **Candidate**: Senior Java Engineer (starts at **L3** in `java-core / concurrency`).
- **Q1 (`JAVA-CONC-L3-0004`, JMM `while (!stopped)` loop)**: Candidate recites "use `volatile`" (`CORRECT`, Score 3) but misses `kp-happens-before` and fails the twist (`volatile count++`). Interviewer changes outcome to `MEMORIZED` (Score 2, `memorization_suspected`).
- **Engine Output**: Flags memorization, keeps ceiling at `0`, and suggests:
  1. `JAVA-CONC-L2-0002` (Troubleshooting A->B / B->A deadlock with `jstack`) — *"Practical troubleshooting at Level 2 after suspected memorization"*.
  2. `JAVA-CONC-L3-0005` (Trade-off comparing `ConcurrentHashMap` vs `synchronizedMap`) — *"Tests practical compound atomicity missed in twist"*.
