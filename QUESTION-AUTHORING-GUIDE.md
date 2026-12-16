# Question Authoring Guide (`QUESTION-AUTHORING-GUIDE.md`)

## 1. Golden Rules for Anti-Memorization Questions
1. **Situation First (Mandatory Level 2+)**: Start with a symptom, failing system, trade-off constraint, or code bug. `BankValidator` automatically **rejects** any Level 2+ question starting with `"What is"`, `"What are"`, `"Define"`, `"List"`, `"ما هو"`, `"ما هي"`, or `"عرف"`.
2. **Mandatory Bilingual Twist Probe (Level 2+)**: Every Level 2–5 question must include `twist_probe.en` and `twist_probe.ar` — changing one assumption so rehearsed textbook answers break.
3. **Bilingual Parity (`en` + `ar`)**: Write clear Modern Standard Arabic while keeping technical identifiers in English (`HashMap`, `Thread`, `@Transactional`, `Kafka`, `Pod`, `kubectl`) wrapped in backticks so they render cleanly LTR inside RTL paragraphs.
4. **Draft First**: Keep `status: draft` until a senior engineer verifies every technical claim in real interview dry-runs, then click **✓ Review** in the Question Bank UI.

## 2. YAML Template

```yaml
topic: java-core
questions:
  - id: JAVA-CONC-L3-99
    topic: java-core
    subtopic: concurrency
    level: 3                      # 1..5
    type: troubleshooting         # scenario | troubleshooting | code-reading | trade-off | failure-mode | teach-back | experience | staged-incident
    roles: [backend, senior, lead, architect]
    status: draft
    needs_verification: false
    ar_needs_review: false
    source: new
    en:
      scenario: "A payment worker uses Virtual Threads in Java 21."
      question: "Throughput collapses when calling a legacy JDBC/crypto library that blocks inside a `synchronized` method. Why, and how do you confirm it?"
    ar:
      scenario: "خدمة مدفوعات تستخدم Virtual Threads في Java 21."
      question: "ينهار الأداء عند استدعاء مكتبة قديمة تنفذ I/O داخل كتلة `synchronized`. لماذا يحدث ذلك وكيف تتحقق منه عملياً؟"
    knowledge_points:
      - {id: kp-pinning, text: "Carrier thread pinning when blocking inside synchronized monitor"}
      - {id: kp-verify-jfr, text: "Verify via JFR jdk.VirtualThreadPinned or -Djdk.tracePinnedThreads"}
    strong_indicators:
      - "Explains carrier thread pinning and replaces synchronized around I/O with ReentrantLock"
    weak_indicators:
      - "Claims Virtual Threads never block OS threads under any circumstance"
    misconceptions:
      - "Confuses Virtual Thread pinning with CPU-bound thread starvation"
    twist_probe:
      en: "If the `synchronized` block only increments two in-memory counters (no I/O, 20 nanoseconds), should you rewrite it to `ReentrantLock`?"
      ar: "إذا كانت كتلة `synchronized` تحدّث عدّادين في الذاكرة فقط بدون أي I/O، هل تحتاج لاستبدالها بـ `ReentrantLock`؟"
    links:
      easier: [JAVA-CONC-L2-02]
      harder: [JAVA-CONC-L4-07]
    evaluation_criteria:
      - "Distinguishes blocking I/O under monitor (pins carrier) from fast in-memory critical sections (no pinning)"
```
