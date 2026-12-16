# Stage 0 — 02. Weaknesses, Factual Corrections & Taxonomy Gaps

## 1. Critical Factual Errors Fixed from Legacy Notes
1. **Pass-by-reference myth**: Java is strictly **pass-by-value**; object arguments pass a copy of the reference (`JAVA-OOP-L3-0007`).
2. **`LinkedList` middle insertion myth**: `LinkedList.add(index, e)` is $O(n)$ traversal + poor CPU cache locality, not $O(1)$ unless already holding a `ListIterator` (`JAVA-COL-L2-0002`).
3. **`HashMap` modulo myth**: Uses hash spreading `h ^ (h >>> 16)` and bitmask `(n - 1) & hash` on power-of-two capacity, treeifying at 8 nodes when capacity >= 64 (`JAVA-COL-L3-0005`).
4. **`PermGen` outdated**: Removed in Java 8; replaced by native-memory **Metaspace** (`JAVA-JVM-L3-0003`).
5. **Primitives always on stack myth**: Only local primitives live in stack frames; primitive fields of objects live on the heap (`JAVA-JVM-L1-0001`).
6. **JMM vs JVM memory layout confusion**: Java Memory Model defines cross-thread visibility, reordering, and `happens-before`, not GC generations (`JAVA-CONC-L3-0004`).
7. **Oracle vs MongoDB slogans**: Modern RDBMS supports clustering/sharding and MongoDB supports multi-document ACID transactions; selection depends on access patterns and consistency boundaries (`DB-SQL-L2-0002`).
8. **"How to avoid idempotency" error**: Idempotency is engineered via client idempotency keys + unique DB constraints + atomic state transitions, not avoided or solved by disabling a UI button (`MS-RES-L3-0004`).
9. **`Thread.yield()` for deadlocks**: Does nothing to break circular wait; fix via global lock ordering or `tryLock` with timeout (`JAVA-CONC-L2-0002`).
10. **Event Sourcing vs Event-Driven Messaging**: Kafka messaging != Event Sourcing (storing aggregate state as an append-only event log) (`MS-PAT-L3-0003`).
11. **Copy-pasted index types answer**: Legacy `nigeria.md` pasted the B-Tree complexity text twice instead of covering B-Tree, Hash, Composite, Covering, and Partial indexes.
12. **Dated Spring XML & `@MockBean`**: Replaced XML context trivia with Spring Boot 3 auto-configuration conditions and noted `@MockitoBean` replacing `@MockBean`.
13. **Abstraction != default interface methods**: Abstraction defines behavioral contracts hiding implementation details (`JAVA-OOP-L1-0001`).

## 2. Missing Topics Against Section 7 Taxonomy
The legacy notes had **zero coverage** of the following mandatory topics, which are newly authored in our YAML question bank:
- **Modern Java 17/21**: Virtual Threads (Project Loom, pinning hazards), Records, Sealed Classes, Pattern Matching, ZGC.
- **Messaging**: Apache Kafka (partitions, consumer groups, rebalancing, offsets, DLQ, lag, ordering) & RabbitMQ (exchanges, bindings, ack/nack, prefetch, DLX) & SQS comparison.
- **Databases (Advanced) & Caching**: Isolation levels (Read Committed vs Repeatable Read vs Serializable, phantom/skew anomalies), deadlocks, HikariCP connection pool sizing, Redis cache-aside, stampede, and invalidation.
- **Networking**: TCP vs UDP, TLS handshake/mTLS, DNS TTL pitfalls, L4 vs L7 load balancing, reverse proxy timeouts.
- **Docker & Kubernetes**: Multi-stage JVM builds, container memory limits vs JVM heap/native memory, Pods, Services, liveness vs readiness probe cascades, `CrashLoopBackOff` & `OOMKilled`.
- **AWS**: IAM roles/least privilege, VPC/Security Groups, EC2/ALB, S3, RDS failover, SQS (visibility timeout, FIFO, DLQ), SNS+SQS fan-out, CloudWatch, ECS/EKS, Secrets Manager.
- **Monitoring & Observability**: Prometheus metrics (histograms vs averages), Grafana, Loki, OpenTelemetry distributed tracing, correlation IDs/MDC, SLI/SLO/error budgets.
- **Identity & Access (IAM)**: OAuth 2.0 / OIDC flows, Keycloak realms/clients, JWT validation pitfalls, Refresh Token rotation, RBAC vs ABAC, service-to-service Client Credentials.
- **Leadership & Staged Production Incidents**: Step-by-step incident triage (`scenario_steps`), PR review, tech debt vs deadline negotiation, mentoring, architecture conflicts.
- **Business Domain**: 6-stage domain framework + Payments/FinTech double-entry ledger, reconciliation, P2P/P2M, and unknown-timeout handling.
