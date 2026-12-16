# Stage 0 — 01. Current Bank Summary

## 1. Source Files Inspected (Read-Only Copy Preserved in `docs/stage0/source-copy/`)

| File | Type | Size (Bytes) | Extracted Items | Language | Main Focus |
|---|---|---:|---:|---|---|
| `additional.md` | Markdown | 2,844 | 1 | English | `Comparator` vs `Comparable` table & code example |
| `challenges.md` | Markdown | 9,008 | 20 | English | Algorithmic/LeetCode warmups (reverse string, palindrome, prime, etc.) |
| `nigeria.md` | Markdown | 16,778 | 12 | English | Spring reflection/DI/context, thread safety, idempotency, DB indexing, ACID, notification system design |
| `workfall second interview.md` | Markdown | 16,182 | 19 | English | Run-length encoding, OOP, immutability, collections, exceptions, Java 8, Spring Boot vs Spring, contexts |
| `musula.md` | Markdown | 41,499 | 46 | English | Monolith vs microservices, design patterns, OOP, SOLID, collections, HashMap, String pool, JVM memory, Oracle vs Mongo, SQL joins, ACID, multithreading, deadlocks, HTTP/REST, Spring testing |
| **Total** | **5 files** | **86,311** | **98** | **100% EN (0% AR)** | **Java Core, Spring, basic SQL, basic REST** |

*(Plus `Question Bank v1 (Draft) Java, Spring, Databases, Microservices.md` in the workspace containing 44 bilingual draft questions across 7 sub-sections).*

## 2. Verdict Breakdown (`docs/stage0/inventory.csv`)

- **IMPROVE (52 items / 53.1%)**: Good underlying topic, but phrased as `"What is X?"` or `"Explain Y"`, or accompanied by inaccurate/outdated model notes. Converted into realistic scenario, troubleshooting, trade-off, or code-reading questions with twists.
- **MERGE (23 items / 23.5%)**: Duplicates across `musula.md`, `workfall second interview.md`, `nigeria.md`, and `additional.md` (e.g., `Comparable vs Comparator` x2, `ACID` x2, `OOP concepts` x2, `Dependency Injection` x3, `Exceptions` x2).
- **DROP (20 items / 20.4%)**: Trivial coding warmups (`reverseString`, `isPrime`, `factorial`, `containsOnlyDigits`) or outdated Spring XML context enumerations (`XmlWebApplicationContext`).
- **KEEP (3 items / 3.1%)**: Already scenario-oriented (e.g., third-party payment + guaranteed mobile notification system design; `extends A implements B` signature conflict; sliding window longest unique substring).

## 3. Quality Observations
1. **Zero Arabic Content in Legacy Notes**: All 5 original files were English-only. Every retained/improved question must carry natural Modern Standard Arabic (`ar`) alongside English (`en`), preserving English technical identifiers (`Thread`, `HashMap`, `Kafka`, `@Transactional`) inside RTL flow.
2. **Memorization Vulnerability**: Over 75% of legacy questions rewarded candidates who memorized textbook bullet lists while failing to test production debugging or trade-off reasoning.
3. **Dangerous Answer Key Errors**: 13 factual misconceptions existed in the legacy notes (e.g., claiming Java passes objects by reference, claiming `Thread.yield()` resolves deadlocks, confusing JMM with Heap/PermGen, or suggesting disabling UI buttons solves API idempotency). All 13 are explicitly corrected and turned into `misconceptions` / `weak_indicators` traps.
