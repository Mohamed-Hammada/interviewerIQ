use crate::models::QuestionSpec;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedQuestionRef {
    pub id: String,
    pub level: i32,
    pub topic: String,
    pub question_en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompetencyMatch {
    pub requirement: String,
    pub assessment_focus: String,
    pub topic_slug: Option<String>,
    pub required_level: i32,
    pub coverage_status: String, // covered | partial | gap
    pub matched_questions: Vec<MatchedQuestionRef>,
    pub gap_note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedTopicPlan {
    pub topic_slug: String,
    pub weight: f64,
    pub start_level: i32,
    pub sample_question_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedInterviewPlan {
    pub target_role: String,
    #[serde(default = "default_time_budget_min")]
    pub time_budget_min: i32,
    pub topics: Vec<SuggestedTopicPlan>,
    #[serde(default)]
    pub sample_question_ids: Vec<String>,
}

fn default_time_budget_min() -> i32 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlueprintAnalysis {
    pub detected_role: String,
    pub coverage_score_pct: i32,
    pub competencies: Vec<CompetencyMatch>,
    pub gaps: Vec<String>,
    pub suggested_plan: SuggestedInterviewPlan,
}

struct Rule {
    requirement: &'static str,
    assessment_focus: &'static str,
    topic_slug: Option<&'static str>,
    keywords: &'static [&'static str],
    base_level: i32,
    weight: f64,
}

const RULES: &[Rule] = &[
    Rule {
        requirement: "Java Core & Concurrency (JVM / Java 17-21)",
        assessment_focus: "JVM Memory Model, GC tuning, Concurrency, Virtual Threads, Locks",
        topic_slug: Some("java-core"),
        keywords: &[
            "java",
            "jvm",
            "concurrency",
            "multithread",
            "thread",
            "gc",
            "garbage collection",
            "jmm",
            "virtual thread",
            "java 17",
            "java 21",
            "java 11",
        ],
        base_level: 3,
        weight: 2.0,
    },
    Rule {
        requirement: "Spring Boot & Enterprise Transactions",
        assessment_focus: "IoC/AOP proxies, @Transactional propagation, Spring Security, REST APIs",
        topic_slug: Some("spring"),
        keywords: &[
            "spring",
            "spring boot",
            "spring cloud",
            "hibernate",
            "jpa",
            "transactional",
            "ioc",
            "aop",
            "bean",
        ],
        base_level: 3,
        weight: 2.0,
    },
    Rule {
        requirement: "Databases, SQL & Caching",
        assessment_focus: "Isolation levels, Locking, Indexing, Query plans, Redis caching",
        topic_slug: Some("databases"),
        keywords: &[
            "sql",
            "postgres",
            "postgresql",
            "mysql",
            "oracle",
            "database",
            "redis",
            "cache",
            "caching",
            "index",
            "acid",
            "isolation",
            "deadlock",
        ],
        base_level: 3,
        weight: 1.8,
    },
    Rule {
        requirement: "Microservices & Distributed Resilience",
        assessment_focus:
            "Idempotency, Outbox pattern, Sagas, Circuit Breakers, Distributed failures",
        topic_slug: Some("microservices"),
        keywords: &[
            "microservice",
            "distributed",
            "saga",
            "outbox",
            "idempoten",
            "resilience",
            "circuit breaker",
            "eventual consistency",
            "api gateway",
        ],
        base_level: 3,
        weight: 1.8,
    },
    Rule {
        requirement: "Event-Driven Messaging (Kafka / RabbitMQ)",
        assessment_focus: "Delivery semantics, Partition ordering, Consumer groups, DLQ & replay",
        topic_slug: Some("messaging"),
        keywords: &[
            "kafka",
            "rabbitmq",
            "messaging",
            "event-driven",
            "event driven",
            "broker",
            "pub/sub",
            "queue",
            "dlq",
            "stream",
        ],
        base_level: 3,
        weight: 1.6,
    },
    Rule {
        requirement: "Banking, Payments & FinTech Domain",
        assessment_focus:
            "Double-entry ledger, Settlement, Reconciliation, Double-spend prevention",
        topic_slug: Some("business-domain"),
        keywords: &[
            "payment",
            "fintech",
            "banking",
            "ledger",
            "wallet",
            "settlement",
            "reconciliation",
            "aml",
            "kyc",
            "pci",
            "checkout",
            "billing",
        ],
        base_level: 3,
        weight: 1.7,
    },
    Rule {
        requirement: "System Design & Production Architecture",
        assessment_focus:
            "Capacity estimation, High availability, Bottlenecks, Production incidents",
        topic_slug: Some("system-design"),
        keywords: &[
            "system design",
            "architect",
            "scalab",
            "high availability",
            "ha ",
            "latency",
            "throughput",
            "incident",
            "sre",
            "observability",
        ],
        base_level: 4,
        weight: 1.8,
    },
    Rule {
        requirement: "Security & Authentication (OAuth2 / OIDC / JWT)",
        assessment_focus: "AuthN/AuthZ, Token security, OWASP, Encryption, Multi-tenant isolation",
        topic_slug: Some("security"),
        keywords: &[
            "security",
            "oauth",
            "oidc",
            "jwt",
            "saml",
            "rbac",
            "iam",
            "encryption",
            "owasp",
            "zero trust",
        ],
        base_level: 3,
        weight: 1.5,
    },
    Rule {
        requirement: "Testing & Engineering Quality",
        assessment_focus:
            "Integration tests, Testcontainers, Contract testing, Flaky test prevention",
        topic_slug: Some("testing"),
        keywords: &[
            "junit",
            "testing",
            "testcontainers",
            "tdd",
            "integration test",
            "contract test",
            "mockito",
            "qa",
        ],
        base_level: 2,
        weight: 1.2,
    },
    Rule {
        requirement: "Technical Leadership & Ownership",
        assessment_focus:
            "Production ownership, Mentoring, Trade-off communication, Conflict resolution",
        topic_slug: Some("leadership"),
        keywords: &[
            "leadership",
            "mentor",
            "tech lead",
            "staff",
            "principal",
            "ownership",
            "stakeholder",
            "cross-functional",
            "team lead",
        ],
        base_level: 4,
        weight: 1.5,
    },
    // External / Gap-detector skills (often requested in JDs, flagged honestly if not in bank)
    Rule {
        requirement: "Kubernetes, Docker & Cloud Infrastructure",
        assessment_focus:
            "Container orchestration, Helm, Autoscaling, AWS/GCP/Azure IAM & networking",
        topic_slug: Some("cloud-devops"),
        keywords: &[
            "kubernetes",
            "k8s",
            "docker",
            "terraform",
            "aws",
            "gcp",
            "azure",
            "ci/cd",
            "helm",
            "devops",
        ],
        base_level: 3,
        weight: 1.3,
    },
    Rule {
        requirement: "Frontend Web (React / TypeScript / Angular)",
        assessment_focus: "SPA state management, TypeScript architecture, Browser performance",
        topic_slug: None,
        keywords: &[
            "react",
            "angular",
            "vue",
            "typescript",
            "frontend",
            "next.js",
            "css",
        ],
        base_level: 3,
        weight: 1.0,
    },
    Rule {
        requirement: "GraphQL / gRPC API Contracts",
        assessment_focus: "Schema evolution, N+1 dataloaders, Protobuf compatibility",
        topic_slug: None,
        keywords: &["graphql", "grpc", "protobuf"],
        base_level: 3,
        weight: 1.0,
    },
];

pub fn detect_role_from_jd(jd_lower: &str, requested_role: Option<&str>) -> String {
    if let Some(r) = requested_role {
        let trimmed = r.trim().to_lowercase();
        if !trimmed.is_empty() && trimmed != "auto" {
            return trimmed;
        }
    }
    if jd_lower.contains("principal") || jd_lower.contains("architect") {
        "architect".into()
    } else if jd_lower.contains("tech lead")
        || jd_lower.contains("team lead")
        || jd_lower.contains("staff")
    {
        "lead".into()
    } else if jd_lower.contains("senior")
        || jd_lower.contains("5+ years")
        || jd_lower.contains("6+ years")
        || jd_lower.contains("7+ years")
    {
        "senior".into()
    } else if jd_lower.contains("junior")
        || jd_lower.contains("entry")
        || jd_lower.contains("graduate")
    {
        "junior".into()
    } else {
        "backend".into()
    }
}

pub fn analyze_job_description(
    raw_jd: &str,
    requested_role: Option<&str>,
    bank: &[QuestionSpec],
) -> BlueprintAnalysis {
    let jd_lower = raw_jd.to_lowercase();
    let detected_role = detect_role_from_jd(&jd_lower, requested_role);
    let level_offset: i32 = match detected_role.as_str() {
        "junior" => -1,
        "lead" | "architect" => 1,
        _ => 0,
    };

    let mut competencies = Vec::new();
    let mut gaps = Vec::new();
    let mut plan_topics = Vec::new();
    let mut sample_question_ids = Vec::new();
    let mut seen_topics: BTreeSet<String> = BTreeSet::new();

    for rule in RULES {
        let matched = rule.keywords.iter().any(|kw| jd_lower.contains(kw));
        if !matched {
            continue;
        }

        let req_level = (rule.base_level + level_offset).clamp(1, 5);
        let mut qs: Vec<&QuestionSpec> = if let Some(slug) = rule.topic_slug {
            bank.iter()
                .filter(|q| q.status != "retired" && q.topic == slug)
                .collect()
        } else {
            Vec::new()
        };

        // Rank questions closest to required_level first, preferring reviewed questions
        qs.sort_by_key(|q| {
            let dist = (q.level - req_level).abs();
            let rev_penalty = if q.status == "reviewed" { 0 } else { 1 };
            (dist, rev_penalty, q.id.clone())
        });

        let matched_refs: Vec<MatchedQuestionRef> = qs
            .iter()
            .take(3)
            .map(|q| MatchedQuestionRef {
                id: q.id.clone(),
                level: q.level,
                topic: q.topic.clone(),
                question_en: q.en.question.clone(),
            })
            .collect();

        let (coverage_status, gap_note) = if matched_refs.len() >= 2 {
            ("covered".to_string(), String::new())
        } else if matched_refs.len() == 1 {
            let note = format!(
                "Only 1 question available for '{}' at/near L{} — add 1-2 backup questions for adaptive branching.",
                rule.requirement, req_level
            );
            gaps.push(note.clone());
            ("partial".to_string(), note)
        } else {
            let note = format!(
                "No questions in Question Bank for '{}' — conduct manual probe or author custom questions before interviewing.",
                rule.requirement
            );
            gaps.push(note.clone());
            ("gap".to_string(), note)
        };

        if let Some(slug) = rule.topic_slug {
            if !matched_refs.is_empty() && seen_topics.insert(slug.to_string()) {
                let top_q = matched_refs.first().map(|m| m.id.clone());
                if let Some(ref qid) = top_q {
                    sample_question_ids.push(qid.clone());
                }
                plan_topics.push(SuggestedTopicPlan {
                    topic_slug: slug.to_string(),
                    weight: rule.weight,
                    start_level: req_level,
                    sample_question_id: top_q,
                });
            }
        }

        competencies.push(CompetencyMatch {
            requirement: rule.requirement.to_string(),
            assessment_focus: rule.assessment_focus.to_string(),
            topic_slug: rule.topic_slug.map(|s| s.to_string()),
            required_level: req_level,
            coverage_status,
            matched_questions: matched_refs,
            gap_note,
        });
    }

    // Fallback if JD was very short or generic
    if competencies.is_empty() {
        for slug in ["java-core", "spring", "databases"] {
            let qs: Vec<MatchedQuestionRef> = bank
                .iter()
                .filter(|q| q.status != "retired" && q.topic == slug)
                .take(2)
                .map(|q| MatchedQuestionRef {
                    id: q.id.clone(),
                    level: q.level,
                    topic: q.topic.clone(),
                    question_en: q.en.question.clone(),
                })
                .collect();
            let top_q = qs.first().map(|m| m.id.clone());
            if let Some(ref qid) = top_q {
                sample_question_ids.push(qid.clone());
            }
            plan_topics.push(SuggestedTopicPlan {
                topic_slug: slug.to_string(),
                weight: 1.5,
                start_level: 3,
                sample_question_id: top_q,
            });
            competencies.push(CompetencyMatch {
                requirement: format!("Core Backend Competency ({slug})"),
                assessment_focus: "Baseline engineering evaluation".into(),
                topic_slug: Some(slug.to_string()),
                required_level: 3,
                coverage_status: if qs.len() >= 2 { "covered" } else { "partial" }.into(),
                matched_questions: qs,
                gap_note: String::new(),
            });
        }
    }

    let covered_points: f64 = competencies
        .iter()
        .map(|c| match c.coverage_status.as_str() {
            "covered" => 1.0,
            "partial" => 0.5,
            _ => 0.0,
        })
        .sum();
    let coverage_score_pct = ((covered_points / competencies.len() as f64) * 100.0).round() as i32;
    let time_budget_min = match detected_role.as_str() {
        "lead" | "architect" => 90,
        "senior" => 75,
        _ => 60,
    };

    BlueprintAnalysis {
        detected_role: detected_role.clone(),
        coverage_score_pct,
        competencies,
        gaps,
        suggested_plan: SuggestedInterviewPlan {
            target_role: detected_role,
            time_budget_min,
            topics: plan_topics,
            sample_question_ids,
        },
    }
}

pub const JD_BLUEPRINT_PROMPT_VERSION: &str = "jd-blueprint-v2";

/// Strictly normalizes & validates AI-extracted JD competencies against the active Question Bank.
/// - Deduplicates competencies by normalized name
/// - Clamps proficiency levels (1..=5) and weights (0.2..=5.0)
/// - Never trusts or uses AI-invented question IDs; matches ONLY active bank questions
/// - Preserves unsupported requirements as explicit coverage gaps
pub fn normalize_and_merge_ai_blueprint(
    ai_json: &serde_json::Value,
    requested_role: Option<&str>,
    bank: &[QuestionSpec],
) -> Result<BlueprintAnalysis, String> {
    let req_arr = ai_json
        .get("required_competencies")
        .and_then(|v| v.as_array())
        .filter(|a| !a.is_empty())
        .ok_or_else(|| "AI response missing non-empty 'required_competencies' array".to_string())?;

    let valid_topics: BTreeSet<String> = bank
        .iter()
        .filter(|q| q.status != "retired")
        .map(|q| q.topic.clone())
        .collect();

    let ai_role = ai_json
        .get("estimated_seniority")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_lowercase())
        .filter(|s| {
            matches!(
                s.as_str(),
                "junior" | "backend" | "senior" | "lead" | "architect"
            )
        });

    let detected_role = match requested_role.map(|s| s.trim().to_lowercase()) {
        Some(r) if !r.is_empty() && r != "auto" => r,
        _ => ai_role.unwrap_or_else(|| "senior".to_string()),
    };

    let mut seen_names: BTreeSet<String> = BTreeSet::new();
    let mut seen_plan_topics: BTreeSet<String> = BTreeSet::new();
    let mut competencies = Vec::new();
    let mut gaps = Vec::new();
    let mut plan_topics = Vec::new();
    let mut sample_question_ids = Vec::new();

    for item in req_arr {
        let name = item
            .get("name")
            .and_then(|v| v.as_str())
            .map(|s| s.trim())
            .unwrap_or("");
        if name.is_empty() {
            continue;
        }
        let norm_name = name.to_lowercase();
        if !seen_names.insert(norm_name) {
            // Deduplicate repeated competencies returned by LLM
            continue;
        }

        let req_level = item
            .get("depth_level_1_to_5")
            .and_then(|v| v.as_i64())
            .unwrap_or(3)
            .clamp(1, 5) as i32;
        let weight = item
            .get("weight")
            .and_then(|v| v.as_f64())
            .unwrap_or(1.5)
            .clamp(0.2, 5.0);

        let raw_slug = item
            .get("topic_slug")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_lowercase())
            .unwrap_or_default();
        let mapped_slug = if valid_topics.contains(&raw_slug) {
            Some(raw_slug)
        } else {
            // Fallback: try matching against known rule keywords for this competency name
            let low = name.to_lowercase();
            RULES
                .iter()
                .find(|r| r.keywords.iter().any(|kw| low.contains(kw)))
                .and_then(|r| r.topic_slug)
                .filter(|s| valid_topics.contains(*s))
                .map(|s| s.to_string())
        };

        let why = item
            .get("why_included")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let practical = item
            .get("practical_expectation")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim();
        let assessment_focus = match (why.is_empty(), practical.is_empty()) {
            (false, false) => format!("{practical} — Why: {why}"),
            (false, true) => why.to_string(),
            (true, false) => practical.to_string(),
            (true, true) => "AI-identified competency".to_string(),
        };

        // Match ONLY real, active questions in the bank (AI can NEVER invent question IDs)
        let mut qs: Vec<&QuestionSpec> = if let Some(ref slug) = mapped_slug {
            bank.iter()
                .filter(|q| q.status != "retired" && &q.topic == slug)
                .collect()
        } else {
            Vec::new()
        };
        qs.sort_by_key(|q| {
            let dist = (q.level - req_level).abs();
            let rev_penalty = if q.status == "reviewed" { 0 } else { 1 };
            (dist, rev_penalty, q.id.clone())
        });

        let matched_refs: Vec<MatchedQuestionRef> = qs
            .iter()
            .take(3)
            .map(|q| MatchedQuestionRef {
                id: q.id.clone(),
                level: q.level,
                topic: q.topic.clone(),
                question_en: q.en.question.clone(),
            })
            .collect();

        let (coverage_status, gap_note) = if matched_refs.len() >= 2 {
            ("covered".to_string(), String::new())
        } else if matched_refs.len() == 1 {
            let note = format!(
                "Only 1 active question available for '{}' at/near L{} — add backup questions for adaptive branching.",
                name, req_level
            );
            gaps.push(note.clone());
            ("partial".to_string(), note)
        } else {
            let note = format!(
                "No active Question Bank coverage for '{}' — conduct manual probe or author company questions.",
                name
            );
            gaps.push(note.clone());
            ("gap".to_string(), note)
        };

        if let Some(ref slug) = mapped_slug {
            if !matched_refs.is_empty() && seen_plan_topics.insert(slug.clone()) {
                let top_q = matched_refs.first().map(|m| m.id.clone());
                if let Some(ref qid) = top_q {
                    sample_question_ids.push(qid.clone());
                }
                plan_topics.push(SuggestedTopicPlan {
                    topic_slug: slug.clone(),
                    weight,
                    start_level: req_level,
                    sample_question_id: top_q,
                });
            }
        }

        competencies.push(CompetencyMatch {
            requirement: name.to_string(),
            assessment_focus,
            topic_slug: mapped_slug,
            required_level: req_level,
            coverage_status,
            matched_questions: matched_refs,
            gap_note,
        });
    }

    if competencies.is_empty() {
        return Err("AI response contained no valid competencies after normalization".into());
    }

    let covered_points: f64 = competencies
        .iter()
        .map(|c| match c.coverage_status.as_str() {
            "covered" => 1.0,
            "partial" => 0.5,
            _ => 0.0,
        })
        .sum();
    let coverage_score_pct = ((covered_points / competencies.len() as f64) * 100.0).round() as i32;
    let time_budget_min = match detected_role.as_str() {
        "lead" | "architect" => 90,
        "senior" => 75,
        _ => 60,
    };

    Ok(BlueprintAnalysis {
        detected_role: detected_role.clone(),
        coverage_score_pct,
        competencies,
        gaps,
        suggested_plan: SuggestedInterviewPlan {
            target_role: detected_role,
            time_budget_min,
            topics: plan_topics,
            sample_question_ids,
        },
    })
}
