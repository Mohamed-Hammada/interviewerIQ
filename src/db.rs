use crate::error::AppResult;
use crate::models::{DomainExtensionItem, DomainStagePrompt};
use chrono::Utc;
use rusqlite::{params, Connection};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Clone)]
pub struct DbPool {
    pub conn: Arc<Mutex<Connection>>,
    pub db_path: PathBuf,
    pub backup_dir: PathBuf,
}

pub fn now_iso() -> String {
    Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

pub fn new_id() -> String {
    Uuid::new_v4().to_string()
}

impl DbPool {
    pub fn init(data_dir: &Path, backup_dir: &Path, migrations_dir: &Path) -> AppResult<Self> {
        fs::create_dir_all(data_dir)?;
        fs::create_dir_all(backup_dir)?;

        let db_path = data_dir.join("interview.db");
        if db_path.exists() {
            rotate_backups(&db_path, backup_dir, 7)?;
        }

        let conn = Connection::open(&db_path)?;
        conn.execute_batch(
            "PRAGMA foreign_keys = ON;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;
             PRAGMA busy_timeout = 5000;",
        )?;

        run_migrations(&conn, migrations_dir)?;
        seed_defaults(&conn)?;
        crate::iam::seed_default_iam(&conn)?;

        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path,
            backup_dir: backup_dir.to_path_buf(),
        })
    }

    pub fn in_memory(migrations_dir: &Path) -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        run_migrations(&conn, migrations_dir)?;
        seed_defaults(&conn)?;
        crate::iam::seed_default_iam(&conn)?;
        Ok(Self {
            conn: Arc::new(Mutex::new(conn)),
            db_path: PathBuf::from(":memory:"),
            backup_dir: PathBuf::from(":memory:"),
        })
    }
}

pub fn rotate_backups(db_path: &Path, backup_dir: &Path, keep_last: usize) -> AppResult<()> {
    let meta = fs::metadata(db_path)?;
    if meta.len() == 0 {
        return Ok(());
    }
    let stamp = Utc::now().format("%Y%m%d-%H%M%S-%3f").to_string();
    let dest = backup_dir.join(format!("interview-{stamp}.db"));
    fs::copy(db_path, &dest)?;
    tracing::info!(backup = %dest.display(), "Created startup SQLite backup");

    let mut backups: Vec<PathBuf> = fs::read_dir(backup_dir)?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|s| s.starts_with("interview-") && s.ends_with(".db"))
                .unwrap_or(false)
        })
        .collect();

    backups.sort();
    if backups.len() > keep_last {
        let to_remove = backups.len() - keep_last;
        for old in backups.into_iter().take(to_remove) {
            let _ = fs::remove_file(&old);
            tracing::info!(removed = %old.display(), "Pruned old SQLite backup");
        }
    }
    Ok(())
}

pub fn run_migrations(conn: &Connection, migrations_dir: &Path) -> AppResult<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version TEXT PRIMARY KEY,
            checksum TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    let mut files: Vec<PathBuf> = fs::read_dir(migrations_dir)?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("sql"))
        .collect();
    files.sort();

    for file in files {
        let version = file
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("unknown")
            .to_string();
        let sql = fs::read_to_string(&file)?;
        let mut hasher = Sha256::new();
        hasher.update(sql.as_bytes());
        let checksum = format!("{:x}", hasher.finalize());

        let existing: Option<String> = conn
            .query_row(
                "SELECT checksum FROM schema_migrations WHERE version = ?1",
                params![version],
                |row| row.get(0),
            )
            .ok();

        if let Some(prev_sum) = existing {
            if prev_sum != checksum {
                tracing::warn!(
                    version = %version,
                    "Migration checksum differs from applied record; skipping re-apply"
                );
            }
            continue;
        }

        conn.execute_batch(&sql)?;
        conn.execute(
            "INSERT INTO schema_migrations (version, checksum, applied_at) VALUES (?1, ?2, ?3)",
            params![version, checksum, now_iso()],
        )?;
        tracing::info!(migration = %file.display(), "Applied SQL migration");
    }
    Ok(())
}

fn seed_defaults(conn: &Connection) -> AppResult<()> {
    let now = now_iso();

    // 1. Default Interviewer
    let interviewer_count: i64 =
        conn.query_row("SELECT COUNT(*) FROM interviewer", [], |r| r.get(0))?;
    if interviewer_count == 0 {
        conn.execute(
            "INSERT INTO interviewer (id, display_name, preferred_lang, created_at) VALUES (?1, ?2, ?3, ?4)",
            params!["default-interviewer", "Lead Technical Interviewer", "both", now],
        )?;
    }

    // 2. Taxonomy Topics & Subtopics (all 14 + optional modules)
    type TopicSeed<'a> = (
        &'a str,
        &'a str,
        &'a str,
        &'a str,
        i32,
        i32,
        Vec<(&'a str, &'a str, &'a str)>,
    );
    let taxonomy: Vec<TopicSeed<'_>> = vec![
        (
            "java-core",
            "Java Core & JVM",
            "أساسيات Java و JVM والتزامن",
            "core",
            1,
            0,
            vec![
                (
                    "oop",
                    "OOP & Language Fundamentals",
                    "البرمجة الكائنية وأساسيات اللغة",
                ),
                (
                    "collections",
                    "Collections & HashMap Internals",
                    "هياكل البيانات و HashMap",
                ),
                (
                    "jvm-gc",
                    "JVM Memory & Garbage Collection",
                    "ذاكرة JVM وإدارة الذاكرة GC",
                ),
                (
                    "exceptions-modern",
                    "Exceptions, Streams & Modern Java 17/21",
                    "الاستثناءات و Java الحديثة 17/21",
                ),
                (
                    "concurrency",
                    "Multithreading, JMM & CompletableFuture",
                    "التزامن وتعدد الخيوط JMM",
                ),
            ],
        ),
        (
            "engineering-principles",
            "Engineering Principles & Clean Code",
            "مبادئ هندسة البرمجيات وجودة الكود",
            "core",
            2,
            0,
            vec![
                (
                    "solid-patterns",
                    "SOLID, DRY/KISS & Design Patterns",
                    "مبادئ SOLID وأنماط التصميم",
                ),
                (
                    "architecture-ddd",
                    "Clean Architecture, DDD & Testing",
                    "المعمارية النظيفة و DDD والاختبارات",
                ),
            ],
        ),
        (
            "spring",
            "Spring Ecosystem & Hibernate/JPA",
            "منظومة Spring و Hibernate/JPA",
            "core",
            3,
            0,
            vec![
                (
                    "ioc-boot",
                    "Spring Core, IoC, Lifecycle & Auto-Config",
                    "حاوية IoC ودورة حياة الـ Beans",
                ),
                (
                    "transactions-aop",
                    "Transactions, Proxies & AOP",
                    "المعاملات Transactions و AOP",
                ),
                (
                    "jpa-hibernate",
                    "Spring Data JPA, N+1 & Caching",
                    "Spring Data JPA ومشكلة N+1",
                ),
                (
                    "web-security-test",
                    "REST Controllers, Security & Testing",
                    "واجهات REST والأمان والاختبارات",
                ),
            ],
        ),
        (
            "microservices",
            "Microservices & Distributed Patterns",
            "الخدمات المصغرة والأنماط الموزعة",
            "core",
            4,
            0,
            vec![
                (
                    "rest-api",
                    "REST Design, Evolution & Idempotency",
                    "تصميم REST والتوافقية و Idempotency",
                ),
                (
                    "resilience-saga",
                    "Circuit Breaker, Timeouts, Saga & Outbox",
                    "المرونة و Saga و Transactional Outbox",
                ),
            ],
        ),
        (
            "messaging",
            "Messaging (Kafka & RabbitMQ)",
            "أنظمة الرسائل (Kafka و RabbitMQ)",
            "core",
            5,
            0,
            vec![
                (
                    "kafka",
                    "Apache Kafka Partitions, Offsets & Lag",
                    "أقسام Kafka والمستهلكين والتأخير",
                ),
                (
                    "rabbitmq-brokers",
                    "RabbitMQ Exchanges, Ack/DLX & Broker Choice",
                    "RabbitMQ والمقارنة بين الوسطاء",
                ),
            ],
        ),
        (
            "databases",
            "Databases, SQL & Redis Caching",
            "قواعد البيانات و SQL والتخزين المؤقت Redis",
            "core",
            6,
            0,
            vec![
                (
                    "sql-indexing",
                    "Query Optimization, Indexes & Execution Plans",
                    "تحسين الاستعلامات والفهارس",
                ),
                (
                    "transactions-locks",
                    "Isolation Levels, Locking, Deadlocks & Pooling",
                    "مستويات العزل والأقفال و Connection Pool",
                ),
                (
                    "scaling-redis",
                    "Replication, Sharding & Redis Caching Strategies",
                    "التوسع واستراتيجيات Redis",
                ),
            ],
        ),
        (
            "networking",
            "Networking & Protocols",
            "الشبكات والبروتوكولات",
            "core",
            7,
            0,
            vec![(
                "tcp-http-tls",
                "TCP/UDP, HTTP/2, DNS, TLS & Load Balancing",
                "بروتوكولات TCP/HTTP و TLS وموازنة الحمل",
            )],
        ),
        (
            "docker-kubernetes",
            "Docker & Kubernetes",
            "الحاويات Docker و Kubernetes",
            "core",
            8,
            0,
            vec![(
                "containers-k8s",
                "Container Builds, Pods, Probes & OOM/CrashLoop",
                "بناء الحاويات وفحوصات الصحة والأعطال",
            )],
        ),
        (
            "aws",
            "AWS Cloud Services",
            "خدمات AWS السحابية",
            "cloud",
            9,
            0,
            vec![
                (
                    "compute-iam-vpc",
                    "IAM, VPC, EC2, ECS/EKS & RDS/S3",
                    "الهوية والشبكات والحوسبة والتخزين",
                ),
                (
                    "sqs-sns-cloudwatch",
                    "SQS, SNS Fan-out, Secrets & CloudWatch",
                    "طوابير SQS و SNS والمراقبة",
                ),
            ],
        ),
        (
            "observability",
            "Monitoring & Observability",
            "المراقبة والرصد التشغيلي",
            "cloud",
            10,
            0,
            vec![(
                "metrics-logs-traces",
                "Prometheus, Grafana, Loki, Tracing & SLOs",
                "المقاييس والسجلات والتتبع الموزع",
            )],
        ),
        (
            "iam",
            "Identity & Access (Keycloak / OAuth2)",
            "إدارة الهوية والصلاحيات (Keycloak / OAuth2)",
            "security",
            11,
            0,
            vec![(
                "oauth-oidc-jwt",
                "OAuth 2.0, OIDC, JWT & Keycloak Flows",
                "بروتوكولات OAuth2 و JWT و Keycloak",
            )],
        ),
        (
            "system-design",
            "System Design & Architecture",
            "تصميم الأنظمة والمعمارية",
            "architecture",
            12,
            0,
            vec![(
                "scalability-payments",
                "High Availability, Scaling, Rate Limiting & Ledgers",
                "التوافرية العالية والأنظمة المالية",
            )],
        ),
        (
            "leadership",
            "Technical Leadership & Incidents",
            "القيادة التقنية وإدارة الحوادث",
            "leadership",
            13,
            0,
            vec![
                (
                    "mentoring-delivery",
                    "Code Review, Tech Debt, Mentoring & Conflict",
                    "مراجعة الكود والديون التقنية والتوجيه",
                ),
                (
                    "incident-sim",
                    "Staged Production Incident Simulations",
                    "محاكاة حوادث الإنتاج المتدرجة",
                ),
            ],
        ),
        (
            "business-domain",
            "Business Domain Understanding",
            "فهم مجال العمل (Business Domain)",
            "domain",
            14,
            0,
            vec![(
                "project-ownership",
                "End-to-End Flows, Consistency & Payments Domain",
                "تدفقات الأعمال والتكاملات والمدفوعات",
            )],
        ),
        (
            "optional-extras",
            "Git, CI/CD, Linux & OWASP API Security",
            "إضافات اختيارية: Git و Linux وأمن الواجهات",
            "optional",
            15,
            1,
            vec![(
                "devops-sec",
                "Git Workflows, Linux Diagnostics & OWASP Top 10",
                "أوامر Linux وتشخيص الأعطال وأمن API",
            )],
        ),
    ];

    for (slug, en, ar, cat, order, opt, subs) in taxonomy {
        let topic_id = format!("topic-{slug}");
        conn.execute(
            "INSERT OR IGNORE INTO topic (id, slug, name_en, name_ar, category, display_order, is_optional)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![topic_id, slug, en, ar, cat, order, opt],
        )?;
        for (idx, (sub_slug, sub_en, sub_ar)) in subs.into_iter().enumerate() {
            let sub_id = format!("sub-{slug}-{sub_slug}");
            conn.execute(
                "INSERT OR IGNORE INTO subtopic (id, topic_id, slug, name_en, name_ar, display_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![sub_id, topic_id, sub_slug, sub_en, sub_ar, (idx + 1) as i32],
            )?;
        }
    }

    // 3. Default Role Templates
    let templates = vec![
        (
            "backend-developer",
            "Java Backend Developer",
            "مطور Java Backend",
            "backend",
            60,
            serde_json::json!({
                "java-core": 2.0, "spring": 2.0, "databases": 1.5, "microservices": 1.2,
                "engineering-principles": 1.0, "messaging": 1.0, "docker-kubernetes": 0.8, "networking": 0.8
            }),
            serde_json::json!({
                "java-core": 2, "spring": 2, "databases": 2, "microservices": 2,
                "engineering-principles": 2, "messaging": 2, "docker-kubernetes": 1, "networking": 1
            }),
        ),
        (
            "senior-backend",
            "Senior Java Backend Engineer",
            "مهندس Java Backend أول (Senior)",
            "senior",
            75,
            serde_json::json!({
                "java-core": 1.8, "spring": 1.8, "databases": 1.8, "microservices": 1.6,
                "messaging": 1.4, "system-design": 1.5, "observability": 1.2, "docker-kubernetes": 1.0,
                "aws": 1.0, "iam": 1.0
            }),
            serde_json::json!({
                "java-core": 3, "spring": 3, "databases": 3, "microservices": 3,
                "messaging": 3, "system-design": 3, "observability": 3, "docker-kubernetes": 2,
                "aws": 2, "iam": 2
            }),
        ),
        (
            "tech-lead",
            "Java Technical Lead",
            "قائد تقني (Technical Lead)",
            "lead",
            90,
            serde_json::json!({
                "java-core": 1.4, "spring": 1.4, "databases": 1.6, "microservices": 1.6,
                "messaging": 1.4, "system-design": 2.0, "leadership": 2.0, "observability": 1.3,
                "iam": 1.2, "aws": 1.2
            }),
            serde_json::json!({
                "java-core": 3, "spring": 3, "databases": 3, "microservices": 3,
                "messaging": 3, "system-design": 4, "leadership": 4, "observability": 3,
                "iam": 3, "aws": 3
            }),
        ),
        (
            "software-architect",
            "Software Architect",
            "مهندس معماري للبرمجيات (Architect)",
            "architect",
            90,
            serde_json::json!({
                "system-design": 2.5, "microservices": 2.0, "databases": 1.8, "messaging": 1.8,
                "leadership": 2.0, "aws": 1.5, "iam": 1.5, "observability": 1.4, "networking": 1.3,
                "java-core": 1.2
            }),
            serde_json::json!({
                "system-design": 4, "microservices": 4, "databases": 4, "messaging": 4,
                "leadership": 4, "aws": 3, "iam": 3, "observability": 3, "networking": 3,
                "java-core": 3
            }),
        ),
    ];

    for (slug, en, ar, role, budget, weights, starts) in templates {
        conn.execute(
            "INSERT OR IGNORE INTO interview_template
             (id, slug, name_en, name_ar, target_role, default_time_budget_min, topic_weights_json, starting_levels_json, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                format!("tpl-{slug}"),
                slug,
                en,
                ar,
                role,
                budget,
                weights.to_string(),
                starts.to_string(),
                now
            ],
        )?;
    }

    // 4. Domain Templates (6 stages + Payments extension)
    seed_domain_templates(conn)?;

    // 5. Default Settings
    let mut settings = BTreeMap::new();
    settings.insert("confidence_high_min_answers", "3");
    settings.insert("confidence_high_min_levels", "2");
    settings.insert("confidence_high_max_spread", "2");
    settings.insert("confidence_low_max_answers", "1");
    settings.insert("divergence_high_feeling", "8");
    settings.insert("divergence_low_tech", "3.0");
    settings.insert("divergence_low_feeling", "4");
    settings.insert("divergence_high_tech", "4.5");
    settings.insert("role_senior_min_tech", "3.8");
    settings.insert("role_senior_min_ceiling", "4");
    settings.insert("role_lead_min_tech", "4.2");
    settings.insert("role_lead_min_leadership", "4.0");
    settings.insert("role_architect_min_sysdesign", "4.8");

    for (k, v) in settings {
        conn.execute(
            "INSERT OR IGNORE INTO app_setting (setting_key, setting_value, updated_at) VALUES (?1, ?2, ?3)",
            params![k, v, now],
        )?;
    }

    Ok(())
}

fn seed_domain_templates(conn: &Connection) -> AppResult<()> {
    let base_stages = vec![
        DomainStagePrompt {
            stage_num: 1,
            slug: "context".into(),
            title_en: "1. Business Context & Success Metrics".into(),
            title_ar: "1. سياق العمل ومقاييس النجاح".into(),
            prompts_en: vec![
                "What real business problem does {project} solve, who are the actors, and what metric proves it is working?".into(),
                "What happens to the business if {project} goes down for 30 minutes at peak hour?".into(),
            ],
            prompts_ar: vec![
                "ما المشكلة الفعلية التي يحلها مشروع {project}، ومن هم المستخدمون، وما المقياس الذي يثبت نجاحه؟".into(),
                "ما الأثر التجاري والمالي إذا توقف {project} لمدة 30 دقيقة في وقت الذروة؟".into(),
            ],
        },
        DomainStagePrompt {
            stage_num: 2,
            slug: "entities-flow".into(),
            title_en: "2. Core Entities & End-to-End Flow".into(),
            title_ar: "2. الكيانات الأساسية والتدفق الكامل".into(),
            prompts_en: vec![
                "Walk through the complete lifecycle of a {main_entity} in {project} from creation to terminal state.".into(),
                "Which state transitions on {main_entity} are legal, and how does the code/DB prevent illegal jumps?".into(),
            ],
            prompts_ar: vec![
                "اشرح دورة حياة {main_entity} كاملة داخل {project} منذ لحظة الإنشاء حتى الحالة النهائية.".into(),
                "ما انتقالات الحالة المسموحة على {main_entity}، وكيف يمنع الكود وقاعدة البيانات الانتقالات غير القانونية؟".into(),
            ],
        },
        DomainStagePrompt {
            stage_num: 3,
            slug: "rules-edges".into(),
            title_en: "3. Business Rules & Conflict Edge Cases".into(),
            title_ar: "3. قواعد العمل والحالات الحدية المتعارضة".into(),
            prompts_en: vec![
                "Give two non-obvious business rules around {main_entity} and an edge case where two rules collide.".into(),
                "What happens when two concurrent requests modify the same {main_entity} at the same millisecond?".into(),
            ],
            prompts_ar: vec![
                "اذكر قاعدتي عمل غير بديهيتين حول {main_entity} وحالة حدية تتعارض فيها قاعدتان.".into(),
                "ماذا يحدث عندما يعدّل طلبان متزامنان نفس {main_entity} في نفس الميلي ثانية؟".into(),
            ],
        },
        DomainStagePrompt {
            stage_num: 4,
            slug: "failure-consistency".into(),
            title_en: "4. Mid-Flight Failure & Data Consistency".into(),
            title_ar: "4. الفشل الجزئي واتساق البيانات".into(),
            prompts_en: vec![
                "A {main_entity} operation fails halfway after updating one store/service. How is consistency preserved or recovered?".into(),
                "How do you detect and fix data drift or mismatches on {main_entity} in production?".into(),
            ],
            prompts_ar: vec![
                "فشلت عملية على {main_entity} في المنتصف بعد تحديث خدمة أو جدول. كيف تحافظ على اتساق البيانات أو تستعيده؟".into(),
                "كيف تكتشف وتصلح أي عدم تطابق (Mismatch) في سجلات {main_entity} في الإنتاج؟".into(),
            ],
        },
        DomainStagePrompt {
            stage_num: 5,
            slug: "integrations".into(),
            title_en: "5. External Integrations, Timeouts & Reconciliation".into(),
            title_ar: "5. التكاملات الخارجية والمهل الزمنية والمطابقة".into(),
            prompts_en: vec![
                "When {project} calls an external partner for {main_entity} and gets a socket timeout (unknown outcome), what happens next?".into(),
                "How do contracts, retries, idempotency, and daily reconciliation work with that partner?".into(),
            ],
            prompts_ar: vec![
                "عندما يستدعي {project} طرفا خارجيا بخصوص {main_entity} وتنتهي المهلة (Timeout بنتيجة مجهولة)، ماذا يفعل النظام؟".into(),
                "كيف تُدار العقود وإعادة المحاولة و Idempotency والمطابقة اليومية مع هذا الشريك؟".into(),
            ],
        },
        DomainStagePrompt {
            stage_num: 6,
            slug: "contribution".into(),
            title_en: "6. Personal Contribution Verification ('I' vs 'We')".into(),
            title_ar: "6. التحقق من المساهمة الشخصية ('أنا' مقابل 'نحن')".into(),
            prompts_en: vec![
                "Which exact module of {project} did YOU write personally? Describe one nasty production bug you diagnosed and fixed.".into(),
                "Name one technical trade-off you argued for in {project}, and one design choice you would change today.".into(),
            ],
            prompts_ar: vec![
                "ما الجزء الذي كتبته أنت شخصيا في {project}؟ صف خطأ إنتاج معقدا قمت بتشخيصه وإصلاحه بنفسك.".into(),
                "اذكر قرارا تقنيا دافعت عنه في {project}، وشيئا واحدا في التصميم ستغيره لو أعدت بناءه اليوم.".into(),
            ],
        },
    ];

    let payment_extensions = vec![
        DomainExtensionItem {
            code: "pay-ledger".into(),
            title_en: "Wallets & Double-Entry Ledger".into(),
            title_ar: "المحافظ ودفتر الأستاذ مزدوج القيد (Double-Entry Ledger)".into(),
            probe_en: "Do you store wallet balance as a single mutable column or derive/verify it against immutable debit/credit ledger entries?".into(),
            probe_ar: "هل تخزن رصيد المحفظة كعمود واحد قابل للتعديل أم تربطه بقيود محاسبية مزدوجة غير قابلة للتعديل (Debit/Credit)؟".into(),
        },
        DomainExtensionItem {
            code: "pay-flows".into(),
            title_en: "Cash-In / Cash-Out / P2P / P2M / Remittance".into(),
            title_ar: "عمليات الإيداع والسحب و P2P و P2M والتحويلات".into(),
            probe_en: "Compare the settlement & risk lifecycle between internal P2P wallet transfers and external Cash-Out / bank remittance.".into(),
            probe_ar: "قارن بين دورة التسوية والمخاطر في تحويل P2P داخلي مقابل سحب نقدي Cash-Out أو تحويل بنكي خارجي.".into(),
        },
        DomainExtensionItem {
            code: "pay-doublespend".into(),
            title_en: "Double Spending, Race Conditions & Idempotency".into(),
            title_ar: "منع الصرف المزدوج والتزاحم ومفاتيح Idempotency".into(),
            probe_en: "Two P2P requests for 100 EGP hit two pods simultaneously when the wallet has 120 EGP. Exact SQL/locking mechanism that stops overdraft?".into(),
            probe_ar: "طلبان بقيمة 100 يصلان في نفس اللحظة لنسختين والرصيد 120 فقط. ما الآلية الدقيقة في SQL/الأقفال التي تمنع السحب على المكشوف؟".into(),
        },
        DomainExtensionItem {
            code: "pay-unknown-timeout".into(),
            title_en: "Unknown Timeout State Machine & Reversals/Refunds".into(),
            title_ar: "آلة الحالة عند Timeout المجهول والعكس والاسترداد".into(),
            probe_en: "External switch times out after debiting customer funds. Do you auto-refund immediately? Why is premature reversal dangerous?".into(),
            probe_ar: "انتهت مهلة محول الدفع الخارجي بعد خصم الرصيد. هل تعيد المبلغ فورا؟ ولماذا يُعد العكس الفوري خطرا ماليا؟".into(),
        },
        DomainExtensionItem {
            code: "pay-recon-settlement".into(),
            title_en: "Reconciliation (T+0 / T+1) & Settlement".into(),
            title_ar: "المطابقة المالية (Reconciliation) والتسوية".into(),
            probe_en: "How does your T+1 reconciliation job classify matched, missing-in-switch, missing-in-ledger, and amount-mismatch records?".into(),
            probe_ar: "كيف تصنف مهمة المطابقة اليومية السجلات المتطابقة والمفقودة لدى المحول أو الدفتر وفروقات المبالغ؟".into(),
        },
    ];

    let stages_json = serde_json::to_string(&base_stages)?;
    let pay_ext_json = serde_json::to_string(&payment_extensions)?;

    let domains = vec![
        (
            "payments",
            "Payments & FinTech",
            "المدفوعات والتقنية المالية (FinTech)",
            "Payment Transaction",
            &pay_ext_json[..],
        ),
        (
            "generic",
            "Generic Software Project",
            "مشروع برمجي عام",
            "Core Record",
            "[]",
        ),
        (
            "ecommerce",
            "E-Commerce & Order Fulfillment",
            "التجارة الإلكترونية وإدارة الطلبات",
            "Customer Order",
            "[]",
        ),
        (
            "healthcare",
            "Healthcare & Clinical Systems",
            "الأنظمة الصحية والطبية",
            "Patient Appointment / Claim",
            "[]",
        ),
        (
            "telecom",
            "Telecom & Provisioning",
            "الاتصالات وتفعيل الخدمات",
            "Subscriber Provisioning Order",
            "[]",
        ),
        (
            "logistics",
            "Logistics & Supply Chain",
            "اللوجستيات وسلاسل الإمداد",
            "Shipment",
            "[]",
        ),
    ];

    for (slug, en, ar, entity, ext) in domains {
        conn.execute(
            "INSERT OR IGNORE INTO domain_template
             (id, slug, name_en, name_ar, default_main_entity, stages_json, extension_json)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                format!("dom-{slug}"),
                slug,
                en,
                ar,
                entity,
                stages_json,
                ext
            ],
        )?;
    }

    Ok(())
}
