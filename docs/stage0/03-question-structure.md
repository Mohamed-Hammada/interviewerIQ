# Stage 0 — 03. Question Structure & Five Worked Examples (Levels 1–5)

## 1. Final Question YAML Schema
Every question lives in `question-bank/<topic>.yaml`, marked `status: draft` until human-reviewed, and supports bilingual `en` & `ar` prompts, depth-probe ladders, twist probes, memorization checklists, graph links, and optional `scenario_steps` for staged production incident simulations:

```yaml
id: JAVA-CONC-L1-0001
topic: java-core
subtopic: concurrency
level: 1                      # 1 Basic | 2 Practical | 3 Advanced | 4 Production | 5 Architecture/Leadership
type: scenario                # scenario | troubleshooting | code-reading | trade-off | failure-mode | teach-back | experience | staged-incident
roles: [backend, senior, lead, architect]
status: draft                 # draft | reviewed | retired
needs_verification: false
ar_needs_review: false
source: nigeria.md
en:
  question: "..."
  scenario: "..."
ar:
  question: "..."
  scenario: "..."
knowledge_points:
  - {id: kp-race, text: "Race condition / lost update on non-atomic read-modify-write"}
strong_indicators: [...]
weak_indicators: [...]
misconceptions: [...]
twist_probe:
  en: "..."
  ar: "..."
hints:
  en: [...]
  ar: [...]
scenario_steps: []            # Optional progressive clues for staged incident simulations
links:
  followups: [{to: JAVA-CONC-L2-0002, when: strong, probes: [kp-race]}]
  easier: []
  harder: [JAVA-CONC-L2-0002]
evaluation_criteria: [...]
```

## 2. Five Fully Worked Examples Across Levels 1 to 5

1. **Level 1 (`JAVA-JVM-L1-0001` — Teach-Back, from `musula.md`)**: Junior claims primitive `int count` inside an `OrderBatch` class lives on the stack because all primitives live on the stack. Tests stack frames vs heap object layout and `StackOverflowError` vs `OutOfMemoryError`.
2. **Level 2 (`JAVA-COL-L2-0002` — Trade-off, from `musula.md`)**: Teammate swaps `ArrayList` for `LinkedList` claiming middle insertion is $O(1)$, making throughput worse. Twist: holding a `ListIterator` while removing elements.
3. **Level 3 (`SPR-TX-L3-0005` — Troubleshooting, from `nigeria.md`)**: `@Transactional` method self-invokes `@Transactional(propagation = REQUIRES_NEW)` in the same `@Service` bean and throws a checked exception. Tests Spring AOP proxy self-invocation and rollback rules. Twist: keeping `@Transactional` open across a remote REST call.
4. **Level 4 (`MS-RES-L4-0004` — Production Troubleshooting, from `nigeria.md`)**: Mobile `POST /payments` times out and user retries, causing double charges across multi-instance pods. Tests client idempotency keys, unique DB constraints, atomic state transitions, and payload hash verification.
5. **Level 5 (`SD-PAY-L5-0001` — Architecture / System Design, from `nigeria.md`)**: High-throughput payment execution + guaranteed customer notification under third-party latency and push-provider instability. Tests Transactional Outbox, double-entry ledger, async workers, DLQ, and pull-reconciliation fallback when push notifications drop.
