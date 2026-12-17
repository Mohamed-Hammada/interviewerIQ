use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use interview_iq::{
    bootstrap_bank, build_app,
    db::DbPool,
    engine::{
        default_starting_level, suggest_next, AdaptiveSessionState, AskedAnswerRecord,
        TopicCursorState,
    },
    importer::{export_questions_csv, load_bank_dir, parse_questions_csv},
    models::{KnowledgePointSpec, LocalizedPrompt, LocalizedText, QuestionLinksSpec, QuestionSpec},
    scoring::{compute_session_scores, ScoredAnswerInput, ScoringThresholds},
    validator::validate_bank,
};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::Path;
use tempfile::TempDir;
use tower::ServiceExt;

#[test]
fn test_real_yaml_question_bank_passes_strict_validator() {
    let bank_dir = Path::new("question-bank");
    let questions = load_bank_dir(bank_dir).expect("YAML bank must parse cleanly");
    assert!(
        questions.len() >= 45,
        "Expected comprehensive question bank across all 14 topics, got {}",
        questions.len()
    );

    let report = validate_bank(&questions, None);
    assert!(
        report.valid,
        "Question bank validation failed with errors: {:?}",
        report.errors
    );
    for q in &questions {
        assert!(
            !q.hints.en.is_empty() && !q.hints.ar.is_empty(),
            "Question {} is missing bilingual interviewer hints",
            q.id
        );
        assert!(
            !q.evaluation_criteria.is_empty(),
            "Question {} is missing evaluation_criteria / twist answer key",
            q.id
        );
    }
}

#[test]
fn test_validator_rejects_definitions_missing_twists_and_cycles() {
    let bad_q1 = QuestionSpec {
        id: "BAD-L2-01".into(),
        topic: "java-core".into(),
        subtopic: "oop".into(),
        level: 2,
        question_type: "scenario".into(),
        roles: vec!["backend".into()],
        status: "draft".into(),
        needs_verification: false,
        ar_needs_review: false,
        source: "test".into(),
        en: LocalizedPrompt {
            question: "What is Polymorphism in Java?".into(), // Forbidden L2 prefix
            scenario: "".into(),
        },
        ar: LocalizedPrompt {
            question: "ما هو تعدد الأشكال؟".into(),
            scenario: "".into(),
        },
        knowledge_points: vec![KnowledgePointSpec {
            id: "kp-1".into(),
            text: "dispatch".into(),
            text_ar: "".into(),
        }],
        strong_indicators: vec!["explains vtable".into()],
        weak_indicators: vec!["memorized".into()],
        misconceptions: vec![],
        twist_probe: LocalizedText::default(), // Missing twist on L2!
        hints: Default::default(),
        scenario_steps: vec![],
        links: QuestionLinksSpec {
            followups: vec![],
            easier: vec![],
            harder: vec!["BAD-L3-02".into()],
            alternative: vec![],
        },
        evaluation_criteria: vec![],
        tags: vec![],
        version_num: None,
        company_id: "global".into(),
    };

    let mut bad_q2 = bad_q1.clone();
    bad_q2.id = "BAD-L3-02".into();
    bad_q2.level = 3;
    bad_q2.en.question = "A service crashes under load.".into();
    bad_q2.ar.question = "خدمة تنهار تحت الضغط.".into();
    bad_q2.twist_probe = LocalizedText {
        en: "Twist".into(),
        ar: "التفاف".into(),
    };
    // Introduce cycle: BAD-L2-01 -> BAD-L3-02 -> BAD-L2-01
    bad_q2.links.harder = vec!["BAD-L2-01".into()];

    let rep = validate_bank(&[bad_q1, bad_q2], None);
    assert!(!rep.valid);
    assert!(rep.errors.iter().any(|e| e.contains("twist_probe")));
    assert!(rep.errors.iter().any(|e| e.contains("definition prefix")));
    assert!(rep.errors.iter().any(|e| e.contains("Cycle detected")));
}

#[test]
fn test_adaptive_engine_outcomes_ceiling_closure_and_no_repeats() {
    let bank = load_bank_dir(Path::new("question-bank")).unwrap();

    // Role starting levels
    assert_eq!(default_starting_level("backend", "java-core"), 2);
    assert_eq!(default_starting_level("senior", "java-core"), 3);
    assert_eq!(default_starting_level("architect", "system-design"), 4);

    // 1. STRONG outcome at L2 -> moves up to L3 and updates ceiling to 2
    let state_strong = AdaptiveSessionState {
        target_role: "backend".into(),
        current_topic_slug: "java-core".into(),
        topics: vec![TopicCursorState {
            topic_slug: "java-core".into(),
            weight: 2.0,
            start_level: 2,
            current_level: 2,
            ceiling_level: 0,
            consecutive_failures: 0,
            status: "open".into(),
            display_order: 1,
        }],
        history: vec![AskedAnswerRecord {
            question_id: "JAVA-CONC-L2-02".into(),
            topic_slug: "java-core".into(),
            subtopic_slug: "concurrency".into(),
            level: 2,
            question_type: "troubleshooting".into(),
            outcome: "STRONG".into(),
            score: 5,
            missed_kps: vec![],
            memorization_flag: "none".into(),
        }],
    };
    let rec = suggest_next(&state_strong, &bank);
    assert_eq!(rec.updated_ceiling, 2);
    assert_eq!(rec.updated_current_level, 3);
    assert!(!rec.should_close_topic);
    assert!(!rec.suggestions.is_empty());
    assert!(rec
        .suggestions
        .iter()
        .all(|s| s.question_id != "JAVA-CONC-L2-02"));
    assert_eq!(rec.suggestions[0].question_id, "JAVA-CONC-L3-04");

    // 2. MEMORIZED outcome -> flags suspected memorization & steps down
    let mut state_memo = state_strong.clone();
    state_memo.history[0].outcome = "MEMORIZED".into();
    state_memo.history[0].score = 2;
    let rec_memo = suggest_next(&state_memo, &bank);
    assert_eq!(
        rec_memo.auto_memorization_flag.as_deref(),
        Some("suspected")
    );
    assert_eq!(rec_memo.updated_current_level, 1);

    // 3. Two consecutive failures -> recommends closing topic
    let mut state_fail = state_strong.clone();
    state_fail.topics[0].consecutive_failures = 1;
    state_fail.history[0].outcome = "INCORRECT".into();
    state_fail.history[0].score = 1;
    let rec_fail = suggest_next(&state_fail, &bank);
    assert!(rec_fail.should_close_topic);
    assert_eq!(rec_fail.updated_consecutive_failures, 2);
}

#[test]
fn test_scoring_isolates_communication_and_detects_feeling_divergence() {
    let mut weights = BTreeMap::new();
    weights.insert(
        "java-core".to_string(),
        ("Java Core".into(), "أساسيات Java".into(), 2.0),
    );

    let answers = vec![
        ScoredAnswerInput {
            question_id: "JAVA-CONC-L2-02".into(),
            question_en: "Deadlock scenario".into(),
            question_ar: "سيناريو Deadlock".into(),
            topic_slug: "java-core".into(),
            topic_name_en: "Java Core".into(),
            topic_name_ar: "أساسيات Java".into(),
            subtopic_slug: "concurrency".into(),
            level: 2,
            outcome: "MEMORIZED".into(),
            score: 2,
            practical_rating: Some(2),
            problem_solving_rating: Some(2),
            depth_rating: Some(2),
            communication_rating: Some(6), // Extremely fluent speaker!
            memorization_flag: "confirmed".into(),
            twist_asked: true,
            twist_passed: Some(false),
            hit_kps: vec![],
            missed_kps: vec!["kp-lock-ordering".into()],
            notes: "Confident delivery but suggested Thread.yield()".into(),
            evidence_quote: String::new(),
            misconception: String::new(),
            next_validation: String::new(),
        },
        ScoredAnswerInput {
            question_id: "JAVA-CONC-L1-01".into(),
            question_en: "Shared counter".into(),
            question_ar: "عداد مشترك".into(),
            topic_slug: "java-core".into(),
            topic_name_en: "Java Core".into(),
            topic_name_ar: "أساسيات Java".into(),
            subtopic_slug: "concurrency".into(),
            level: 1,
            outcome: "PARTIAL".into(),
            score: 3,
            practical_rating: Some(3),
            problem_solving_rating: Some(3),
            depth_rating: Some(2),
            communication_rating: Some(6),
            memorization_flag: "none".into(),
            twist_asked: false,
            twist_passed: None,
            hit_kps: vec![],
            missed_kps: vec!["kp-visibility".into()],
            notes: "".into(),
            evidence_quote: String::new(),
            misconception: String::new(),
            next_validation: String::new(),
        },
    ];

    let rep = compute_session_scores(
        &answers,
        &weights,
        Some((4.5, "high".into())),
        None,
        None,
        Some(9), // High feeling score (9/10) despite 2.50 technical score!
        "HIRE",
        &ScoringThresholds::default(),
    );

    // Technical score MUST be (2 + 3)/2 = 2.50, completely unaffected by Communication=6.0 or Feeling=9!
    assert_eq!(rep.technical_overall, Some(2.5));
    assert_eq!(rep.communication_separate, Some(6.0));
    assert!(rep.feeling_divergence_notice_en.is_some());
    assert!(rep.recommendation_alignment_notice_en.is_some());
    assert_eq!(rep.topic_summaries[0].confidence, "low"); // Low due to unresolved memorization flag
    assert_eq!(rep.memorized_suspects.len(), 1);
}

#[test]
fn test_sqlite_migrations_backup_rotation_and_csv_roundtrip() {
    let tmp = TempDir::new().unwrap();
    let data_dir = tmp.path().join("data");
    let backup_dir = tmp.path().join("backups");
    let migrations_dir = Path::new("migrations");

    // First init creates DB
    let pool1 = DbPool::init(&data_dir, &backup_dir, migrations_dir).unwrap();
    let loaded = bootstrap_bank(&pool1, Path::new("question-bank")).unwrap();
    assert!(loaded >= 45);
    drop(pool1);

    // Run 9 more startups to verify backup rotation caps at 7 files
    for _ in 0..9 {
        std::thread::sleep(std::time::Duration::from_millis(5));
        let p = DbPool::init(&data_dir, &backup_dir, migrations_dir).unwrap();
        drop(p);
    }

    let backups: Vec<_> = std::fs::read_dir(&backup_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(
        backups.len(),
        7,
        "Backup rotation must retain exactly the latest 7 backups"
    );

    // CSV export -> parse roundtrip
    let bank = load_bank_dir(Path::new("question-bank")).unwrap();
    let csv_str = export_questions_csv(&bank[..5]).unwrap();
    let parsed_back = parse_questions_csv(&csv_str).unwrap();
    assert_eq!(parsed_back.len(), 5);
    assert_eq!(parsed_back[0].id, bank[0].id);
}

async fn login_token(app: &axum::Router, email: &str, password: &str) -> String {
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"email": email, "password": password}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let body: Value =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    body["token"].as_str().unwrap().to_string()
}

#[tokio::test]
async fn test_full_interview_api_flow_versioning_and_bilingual_exports() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));
    let bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    // 1. Create candidate
    let req = Request::builder()
        .method("POST")
        .uri("/api/candidates")
        .header("content-type", "application/json")
        .header("authorization", &bearer)
        .body(Body::from(
            json!({
                "display_name": "Nadia K.",
                "target_role": "senior",
                "years_experience": 7,
                "reference_code": "JAVA-SR-01"
            })
            .to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let cand: Value =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap().to_string();

    // 2. Start interview session
    let req = Request::builder()
        .method("POST")
        .uri("/api/sessions")
        .header("content-type", "application/json")
        .header("authorization", &bearer)
        .body(Body::from(
            json!({
                "candidate_id": cand_id,
                "target_role": "senior",
                "template_slug": "senior-backend",
                "time_budget_min": 75
            })
            .to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let sess: Value =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let session_id = sess["session"]["id"].as_str().unwrap().to_string();

    // 3. Ask question JAVA-CONC-L3-04
    let req = Request::builder()
        .method("POST")
        .uri(format!("/api/sessions/{session_id}/ask"))
        .header("content-type", "application/json")
        .header("authorization", &bearer)
        .body(Body::from(
            json!({"question_id": "JAVA-CONC-L3-04", "origin": "suggested"}).to_string(),
        ))
        .unwrap();
    let resp = app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let asked: Value =
        serde_json::from_slice(&resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let sq_id = asked["questions"][0]["session_question_id"]
        .as_str()
        .unwrap()
        .to_string();

    // 4. Customize global JAVA-CONC-L3-04 into a company-owned copy and edit -> creates v2 while global stays immutable!
    let cust_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions/JAVA-CONC-L3-04/customize")
                .header("authorization", &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cust_resp.status(), StatusCode::OK);
    let mut q_obj: Value =
        serde_json::from_slice(&cust_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let custom_qid = q_obj["id"].as_str().unwrap().to_string();
    q_obj["en"]["scenario"] = json!("Updated v2 scenario text");
    let put_q = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/questions/{custom_qid}"))
                .header("content-type", "application/json")
                .header("authorization", &bearer)
                .body(Body::from(q_obj.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_q.status(), StatusCode::OK);

    let check_q = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/questions/{custom_qid}"))
                .header("authorization", &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let q_v2: Value =
        serde_json::from_slice(&check_q.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(q_v2["version_num"], 2);

    // 5. Evaluate answer
    let eval_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/sessions/{session_id}/questions/{sq_id}/evaluate"
                ))
                .header("content-type", "application/json")
                .header("authorization", &bearer)
                .body(Body::from(
                    json!({
                        "outcome": "STRONG",
                        "score": 5,
                        "practical_rating": 5,
                        "problem_solving_rating": 5,
                        "communication_rating": 4,
                        "memorization_flag": "none",
                        "twist_asked": true,
                        "twist_passed": true,
                        "notes": "Explained C2 JIT hoisting AND BlockingQueue interrupt cleanly"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(eval_resp.status(), StatusCode::OK);

    // 6. Save Business Domain + Wrap-Up + Export Arabic HTML Report
    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/sessions/{session_id}/business"))
                .header("content-type", "application/json")
                .header("authorization", &bearer)
                .body(Body::from(
                    json!({
                        "domain_slug": "payments",
                        "project_name": "InstantPay Ledger",
                        "main_entity": "TransferOrder",
                        "candidate_role": "Senior Engineer",
                        "stage_scores": {"context": 5, "entities-flow": 5, "failure-consistency": 5},
                        "payment_checks": {"pay-ledger": 5, "pay-doublespend": 5},
                        "notes": "Authored double-entry settlement module personally"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let wrap = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/sessions/{session_id}/wrapup"))
                .header("content-type", "application/json")
                .header("authorization", &bearer)
                .body(Body::from(
                    json!({
                        "feeling_score": 8,
                        "final_recommendation": "HIRE",
                        "final_rationale": "Strong JMM causal depth and real payments ledger ownership."
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(wrap.status(), StatusCode::OK);

    let ar_html_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!(
                    "/api/sessions/{session_id}/export?format=html&lang=ar"
                ))
                .header("authorization", &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ar_html_resp.status(), StatusCode::OK);
    let html_str = String::from_utf8(
        ar_html_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(html_str.contains("dir=\"rtl\""));
    assert!(html_str.contains("lang=\"ar\""));
    assert!(html_str.contains("تقرير المقابلة التقنية"));

    // 7. Delete candidate cascade
    let del_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/candidates/{cand_id}"))
                .header("authorization", &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn test_saas_company_isolation_interviewer_attribution_and_candidate_edit() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    // 1. Self-register a second SaaS company ("Nova FinTech") with its Admin user
    let reg_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "company_name": "Nova FinTech",
                        "plan": "enterprise",
                        "admin_name": "Hossam El-Sayed",
                        "email": "hossam@nova.io",
                        "password": "Password123!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_resp.status(), StatusCode::OK);
    let reg_body: Value =
        serde_json::from_slice(&reg_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let nova_bearer = format!("Bearer {}", reg_body["token"].as_str().unwrap());

    // 2. Create & edit candidate under Nova FinTech
    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &nova_bearer)
                .body(Body::from(json!({"display_name": "Youssef T.", "target_role": "backend", "years_experience": 4}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c_resp.status(), StatusCode::OK);
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap().to_string();

    let edit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/candidates/{cand_id}"))
                .header("content-type", "application/json")
                .header("authorization", &nova_bearer)
                .body(Body::from(json!({"display_name": "Youssef Tarek", "target_role": "senior", "years_experience": 6}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(edit_resp.status(), StatusCode::OK);

    // 3. Verify strict SaaS isolation: Acme Engineering Admin MUST NOT see Nova FinTech's candidate!
    let acme_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );
    let def_list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candidates")
                .header("authorization", &acme_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let def_list: Value = serde_json::from_slice(
        &def_list_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
    )
    .unwrap();
    assert_eq!(def_list.as_array().unwrap().len(), 0);

    // 4. Start session with interviewer attribution + sample questions per category
    let sess_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("authorization", &nova_bearer)
                .body(Body::from(
                    json!({
                        "candidate_id": cand_id,
                        "target_role": "senior",
                        "topics": [{"topic_slug": "java-core", "weight": 2.0, "start_level": 3}, {"topic_slug": "databases", "weight": 1.5, "start_level": 3}],
                        "sample_question_ids": ["JAVA-CONC-L3-04", "DB-TX-L3-03"]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess_resp.status(), StatusCode::OK);
    let sess: Value =
        serde_json::from_slice(&sess_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(sess["session"]["interviewer_name"], "Hossam El-Sayed");
    assert_eq!(sess["session"]["company_name"], "Nova FinTech");
    assert_eq!(sess["questions"].as_array().unwrap().len(), 2);

    // 5. Cross-tenant session access by Acme Admin must return 404
    let sess_id = sess["session"]["id"].as_str().unwrap();
    let cross_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sess_id}"))
                .header("authorization", &acme_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_iam_rbac_enforcement_user_lifecycle_and_audit_log() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    // 1. Unauthenticated request -> 401
    let unauth = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candidates")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

    let admin_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );
    let iv_bearer = format!(
        "Bearer {}",
        login_token(&app, "interviewer@acme.dev", "Interviewer123!").await
    );
    let viewer_bearer = format!(
        "Bearer {}",
        login_token(&app, "viewer@acme.dev", "Viewer123!").await
    );

    // 2. Viewer is blocked from creating candidates (403)
    let viewer_create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &viewer_bearer)
                .body(Body::from(
                    json!({"display_name": "Blocked Cand", "target_role": "senior"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(viewer_create.status(), StatusCode::FORBIDDEN);

    // 3. Interviewer CAN create candidate, CANNOT delete candidate (403), CANNOT access IAM users (403)
    let iv_create = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &iv_bearer)
                .body(Body::from(
                    json!({"display_name": "Allowed Cand", "target_role": "backend"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(iv_create.status(), StatusCode::OK);
    let cand: Value =
        serde_json::from_slice(&iv_create.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap();

    let iv_del = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/candidates/{cand_id}"))
                .header("authorization", &iv_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(iv_del.status(), StatusCode::FORBIDDEN);

    let iv_iam = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/iam/users")
                .header("authorization", &iv_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(iv_iam.status(), StatusCode::FORBIDDEN);

    // 4. Admin creates new IAM user, signs them in, then disables them -> existing token revoked!
    let new_u_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/iam/users")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({
                        "name": "Temp Reviewer",
                        "email": "temp@acme.dev",
                        "password": "TempPassword1!",
                        "role": "viewer"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(new_u_resp.status(), StatusCode::OK);
    let new_u: Value =
        serde_json::from_slice(&new_u_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    let new_u_id = new_u["id"].as_str().unwrap();

    let temp_bearer = format!(
        "Bearer {}",
        login_token(&app, "temp@acme.dev", "TempPassword1!").await
    );

    let disable_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/iam/users/{new_u_id}"))
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(json!({"is_active": false}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(disable_resp.status(), StatusCode::OK);

    let revoked_call = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/me")
                .header("authorization", &temp_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(revoked_call.status(), StatusCode::UNAUTHORIZED);

    // 5. Audit log contains LOGIN, USER_CREATED, USER_UPDATED
    let audit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/iam/audit")
                .header("authorization", &admin_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(audit_resp.status(), StatusCode::OK);
    let audits: Value =
        serde_json::from_slice(&audit_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    let actions: Vec<&str> = audits
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|x| x["action"].as_str())
        .collect();
    assert!(actions.contains(&"LOGIN"));
    assert!(actions.contains(&"USER_CREATED"));
    assert!(actions.contains(&"USER_UPDATED"));
}

#[tokio::test]
async fn test_multi_company_dashboard_analytics_and_access_control() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    let admin_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );
    let viewer_bearer = format!(
        "Bearer {}",
        login_token(&app, "viewer@acme.dev", "Viewer123!").await
    );

    // 1. Admin creates 1 candidate in default-company and 1 candidate in orbit-cloud
    let c1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .header("x-company-id", "default-company")
                .body(Body::from(
                    json!({"display_name": "Acme Cand", "target_role": "senior"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c1.status(), StatusCode::OK);

    let c2 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .header("x-company-id", "orbit-cloud")
                .body(Body::from(
                    json!({"display_name": "Orbit Cand", "target_role": "lead"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c2.status(), StatusCode::OK);

    // 2. Admin queries analytics with company_id=all -> sees 2 candidates across 2 companies
    let all_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/dashboard/analytics?company_id=all")
                .header("authorization", &admin_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(all_resp.status(), StatusCode::OK);
    let all_json: Value =
        serde_json::from_slice(&all_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(all_json["multi_company_enabled"], true);
    assert_eq!(all_json["kpis"]["total_candidates"], 2);

    // 3. Admin filters analytics to orbit-cloud -> sees 1 candidate
    let orbit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/dashboard/analytics?company_id=orbit-cloud")
                .header("authorization", &admin_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(orbit_resp.status(), StatusCode::OK);
    let orbit_json: Value =
        serde_json::from_slice(&orbit_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(orbit_json["kpis"]["total_candidates"], 1);

    // 4. Single-company Viewer is BLOCKED (403) from filtering orbit-cloud
    let v_blocked = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/dashboard/analytics?company_id=orbit-cloud")
                .header("authorization", &viewer_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(v_blocked.status(), StatusCode::FORBIDDEN);

    // 5. Admin grants Viewer multi-company access -> Viewer can now filter orbit-cloud (200 OK)!
    let grant_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/iam/users/acme-viewer/companies")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({"company_ids": ["default-company", "orbit-cloud"], "role": "viewer"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(grant_resp.status(), StatusCode::OK);

    let v_allowed = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/dashboard/analytics?company_id=orbit-cloud")
                .header("authorization", &viewer_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(v_allowed.status(), StatusCode::OK);
    let v_json: Value =
        serde_json::from_slice(&v_allowed.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(v_json["multi_company_enabled"], true);
    assert_eq!(v_json["kpis"]["total_candidates"], 1);
}

#[tokio::test]
async fn test_phase1_p0_blueprint_evidence_calibration_and_blind_panel() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    let admin_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );
    let iv_bearer = format!(
        "Bearer {}",
        login_token(&app, "interviewer@acme.dev", "Interviewer123!").await
    );

    // 1. P0-A: JD -> Interview Blueprint + Coverage Gap Detection
    let bp_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/blueprints/analyze")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({
                        "title": "Senior Java Payments & React",
                        "target_role": "auto",
                        "raw_jd_text": "Senior Java 21 Spring Boot PostgreSQL Kafka Payments Ledger + React Frontend + Kubernetes",
                        "save": true
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bp_resp.status(), StatusCode::OK);
    let bp: Value =
        serde_json::from_slice(&bp_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(bp["detected_role"], "senior");
    assert!(
        !bp["gaps"].as_array().unwrap().is_empty(),
        "React/K8s should be flagged as explicit coverage gaps"
    );
    assert!(!bp["suggested_plan"]["sample_question_ids"]
        .as_array()
        .unwrap()
        .is_empty());

    // 2. P0-B & P0-C: Create candidate, run 2 sessions (Admin=5, Interviewer=2) with structured Evidence
    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({"display_name": "Tariq M.", "target_role": "senior"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap().to_string();

    for (bearer, score) in [(&admin_bearer, 5), (&iv_bearer, 2)] {
        let s_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sessions")
                    .header("content-type", "application/json")
                    .header("authorization", bearer)
                    .body(Body::from(
                        json!({
                            "candidate_id": cand_id,
                            "target_role": "senior",
                            "sample_question_ids": ["JAVA-CONC-L3-04"]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let sess: Value =
            serde_json::from_slice(&s_resp.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        let sid = sess["session"]["id"].as_str().unwrap();
        let sq_id = sess["questions"][0]["session_question_id"]
            .as_str()
            .unwrap();

        let ev_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/sessions/{sid}/questions/{sq_id}/evaluate"))
                    .header("content-type", "application/json")
                    .header("authorization", bearer)
                    .body(Body::from(
                        json!({
                            "outcome": if score >= 4 { "STRONG" } else { "MEMORIZED" },
                            "score": score,
                            "evidence_quote": "Explained Outbox pattern clearly",
                            "misconception": "Missed partial-failure recovery",
                            "next_validation": "Probe consumer idempotency"
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(ev_resp.status(), StatusCode::OK);

        // Verify structured Evidence appears in Evidence Report
        let rep_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/sessions/{sid}/report"))
                    .header("authorization", bearer)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let rep: Value =
            serde_json::from_slice(&rep_resp.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        assert_eq!(
            rep["answers"][0]["evidence_quote"],
            "Explained Outbox pattern clearly"
        );
        assert_eq!(
            rep["answers"][0]["misconception"],
            "Missed partial-failure recovery"
        );
        assert_eq!(
            rep["answers"][0]["next_validation"],
            "Probe consumer idempotency"
        );
    }

    // Verify P0-C Calibration detects the 3.0-point spread across interviewers on java-core
    let cal_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/analytics/calibration?company_id=default-company")
                .header("authorization", &admin_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cal_resp.status(), StatusCode::OK);
    let cal: Value =
        serde_json::from_slice(&cal_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(cal["interviewers"].as_array().unwrap().len(), 2);
    assert_eq!(cal["topic_consistency"][0]["needs_calibration"], true);

    // 3. P0-D: Multi-Interviewer Panel with server-side Blind Evaluation & Debrief
    let p_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/panels")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({
                        "candidate_id": cand_id,
                        "title": "Senior Java Panel",
                        "target_role": "senior",
                        "assignments": [
                            {"interviewer_id": "default-interviewer", "focus_area": "Java Core"},
                            {"interviewer_id": "acme-interviewer", "focus_area": "System Design"}
                        ]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(p_resp.status(), StatusCode::OK);
    let panel: Value =
        serde_json::from_slice(&p_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let panel_id = panel["panel"]["id"].as_str().unwrap();

    // Admin submits first
    let sub1 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/panels/{panel_id}/submit"))
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({"score_summary": 5.2, "recommendation": "STRONG_HIRE", "rationale": "Deep JMM ownership"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sub1.status(), StatusCode::OK);

    // Interviewer views panel BEFORE submitting -> Admin's scorecard MUST be blind/masked!
    let blind_view = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/panels/{panel_id}"))
                .header("authorization", &iv_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let bv: Value =
        serde_json::from_slice(&blind_view.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(bv["blind_active"], true);
    let admin_card = bv["assignments"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| a["interviewer_id"] == "default-interviewer")
        .unwrap();
    assert_eq!(admin_card["masked"], true);
    assert_eq!(admin_card["recommendation"], "HIDDEN_UNTIL_YOU_SUBMIT");

    // Interviewer submits -> unlocks debrief & consensus average (5.2 + 4.4) / 2 = 4.8
    let sub2 = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/panels/{panel_id}/submit"))
                .header("content-type", "application/json")
                .header("authorization", &iv_bearer)
                .body(Body::from(
                    json!({"score_summary": 4.4, "recommendation": "HIRE", "rationale": "Solid distributed architecture"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sub2.status(), StatusCode::OK);
    let unlocked: Value =
        serde_json::from_slice(&sub2.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(unlocked["blind_active"], false);
    assert_eq!(unlocked["panel"]["status"], "debrief");
    assert_eq!(unlocked["consensus_avg_score"], 4.8);

    // Close panel with Final Hiring Debrief
    let close_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/panels/{panel_id}/close"))
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({"final_decision": "HIRE", "final_summary": "Unanimous Senior Hire consensus."}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(close_resp.status(), StatusCode::OK);
    let closed: Value =
        serde_json::from_slice(&close_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(closed["panel"]["status"], "closed");
    assert_eq!(closed["panel"]["final_decision"], "HIRE");
}

#[tokio::test]
async fn test_v6_ai_provider_mock_server_positions_modes_and_compare() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));
    let admin_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    // 1. When AI is disabled, /api/ai/followup MUST return 400 (never fake AI!)
    let disabled_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ai/followup")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({"question_en": "Explain Outbox pattern"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(disabled_resp.status(), StatusCode::BAD_REQUEST);

    // 2. Spin up a real local mock OpenAI-compatible HTTP server on 127.0.0.1:0
    let mock_router = axum::Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(|axum::Json(body): axum::Json<Value>| async move {
            let sys = body["messages"][0]["content"].as_str().unwrap_or("");
            let content = if sys.contains("followup_en") {
                json!({
                    "followup_en": "What happens if the DB commits but Kafka publish fails?",
                    "followup_ar": "ماذا يحدث لو تم الحفظ في قاعدة البيانات وفشل النشر في Kafka؟",
                    "what_to_listen_for": ["Transactional Outbox", "Idempotent consumer"],
                    "memorization_signal": "Candidate only mentions @Transactional without broker failure."
                })
                .to_string()
            } else if sys.contains("suggested_score_1_to_6") {
                json!({
                    "suggested_score_1_to_6": 5,
                    "dimensions": {"accuracy": 5, "depth": 5, "clarity": 4, "completeness": 5},
                    "memorization_risk": "low",
                    "evidence_summary": "Clearly explained transactional outbox with CDC relay.",
                    "misconception": "",
                    "next_validation_probe": "Ask about consumer deduplication table.",
                    "study_recommendations": ["Debezium Outbox Event Router"]
                })
                .to_string()
            } else if sys.contains("claims_to_verify") {
                json!({
                    "fit_summary": "Strong Java FinTech match.",
                    "claims_to_verify": ["Verify 10k TPS Kafka ledger throughput claim"],
                    "skill_gaps": ["Kubernetes"],
                    "tailored_questions": [{"topic": "messaging", "question_en": "How did you handle duplicate settlement events?", "question_ar": "كيف عالجت أحداث التسوية المكررة؟", "why_ask": "Validate production ownership"}]
                })
                .to_string()
            } else {
                json!({"ok": true, "status": "connected"}).to_string()
            };
            axum::Json(json!({
                "choices": [{ "message": { "content": content } }]
            }))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, mock_router).await;
    });

    // 3. Save AI provider pointing to mock OpenAI-compatible server
    let save_ai = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/ai/config")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({
                        "provider": "openai",
                        "base_url": format!("http://{}", addr),
                        "model": "mock-gpt-4o",
                        "api_key": "sk-test-12345678",
                        "temperature": 0.2,
                        "timeout_sec": 10
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(save_ai.status(), StatusCode::OK);

    // 4. Test /api/ai/test, /api/ai/followup, /api/ai/evaluate-draft, /api/ai/analyze-resume-jd
    let test_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ai/test")
                .header("authorization", &admin_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(test_resp.status(), StatusCode::OK);

    let fu_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ai/followup")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(json!({"question_en": "Outbox pattern", "candidate_answer": "We save to DB then send to Kafka"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(fu_resp.status(), StatusCode::OK);
    let fu: Value =
        serde_json::from_slice(&fu_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(fu["ai_powered"], true);
    assert_eq!(fu["human_review_required"], true);
    assert!(fu["result"]["followup_ar"]
        .as_str()
        .unwrap()
        .contains("Kafka"));

    let draft_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ai/evaluate-draft")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(
                    json!({"question_en": "Outbox", "candidate_answer": "Used Debezium CDC relay"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(draft_resp.status(), StatusCode::OK);
    let draft: Value =
        serde_json::from_slice(&draft_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(draft["deterministic_score_unchanged"], true);
    assert_eq!(draft["draft"]["suggested_score_1_to_6"], 5);

    let rj_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ai/analyze-resume-jd")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(json!({"resume_text": "Built 10k TPS Java Kafka ledger", "jd_text": "Senior Java Payments Engineer"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(rj_resp.status(), StatusCode::OK);

    // 5. Positions, Candidate Resume + Skills, Interview Mode + Scheduling, and Candidate Comparison
    let pos_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/positions")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(json!({"title": "Staff Java Engineer", "department": "Payments", "target_role": "lead", "jd_text": "Java 21 Kafka"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(pos_resp.status(), StatusCode::OK);
    let pos: Value =
        serde_json::from_slice(&pos_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let pos_id = pos["id"].as_str().unwrap().to_string();

    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(json!({"display_name": "Omar R.", "target_role": "lead", "resume_text": "8y Java", "skills": ["Java 21", "Kafka"], "position_id": pos_id}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(c_resp.status(), StatusCode::OK);
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap();

    let s_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("authorization", &admin_bearer)
                .body(Body::from(json!({"candidate_id": cand_id, "target_role": "lead", "interview_mode": "coding", "meeting_link": "https://meet.example/123"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(s_resp.status(), StatusCode::OK);
    let sess: Value =
        serde_json::from_slice(&s_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(sess["session"]["interview_mode"], "coding");
    assert_eq!(sess["session"]["meeting_link"], "https://meet.example/123");

    let cmp_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candidates/compare")
                .header("authorization", &admin_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cmp_resp.status(), StatusCode::OK);
    let cmp: Value =
        serde_json::from_slice(&cmp_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(cmp["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(cmp["candidates"][0]["has_resume"], true);
}

#[test]
fn test_ai_api_key_encrypted_at_rest_in_sqlite() {
    let secret = "sk-live-super-secret-key-987654";
    let c1 = interview_iq::ai::encrypt_secret(secret).unwrap();
    let c2 = interview_iq::ai::encrypt_secret(secret).unwrap();
    assert!(c1.starts_with("enc:v1:"));
    assert!(
        !c1.contains(secret),
        "Plaintext secret must never appear in ciphertext"
    );
    assert_ne!(
        c1, c2,
        "Fresh random 96-bit nonce must produce distinct ciphertexts"
    );
    assert_eq!(interview_iq::ai::decrypt_secret(&c1).unwrap(), secret);
    assert_eq!(interview_iq::ai::decrypt_secret(&c2).unwrap(), secret);

    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    let conn = pool.conn.lock().unwrap();
    let cfg = interview_iq::ai::AiProviderConfig {
        provider: "openai".into(),
        base_url: "https://api.openai.com/v1".into(),
        model: "gpt-4o-mini".into(),
        api_key: secret.into(),
        temperature: 0.2,
        timeout_sec: 20,
    };
    interview_iq::ai::save_company_ai_config(
        &conn,
        "default-company",
        &cfg,
        "2026-12-17T00:00:00Z",
    )
    .unwrap();

    // Verify raw DB column is encrypted at rest
    let raw_col: String = conn
        .query_row(
            "SELECT api_key FROM company_ai_config WHERE company_id = 'default-company'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert!(raw_col.starts_with("enc:v1:"));
    assert!(!raw_col.contains(secret));

    // Verify loader transparently decrypts
    let loaded = interview_iq::ai::load_company_ai_config(&conn, "default-company").unwrap();
    assert_eq!(loaded.api_key, secret);
}

#[tokio::test]
async fn test_audit_security_expiry_revocation_and_sysdesign() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool.clone(), Path::new("static"));

    // 1. All 7 previously unauthenticated endpoints MUST now return 401 Unauthorized
    for uri in [
        "/api/questions",
        "/api/questions/JAVA-CONC-L3-04",
        "/api/questions/export?format=yaml",
        "/api/questions/validate",
        "/api/topics",
        "/api/templates",
        "/api/domains",
    ] {
        let resp = app
            .clone()
            .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(
            resp.status(),
            StatusCode::UNAUTHORIZED,
            "Endpoint {uri} must require authentication"
        );
    }

    // 2. Logout revokes Bearer token immediately
    let raw_tok = login_token(&app, "admin@acme.dev", "Admin123!").await;
    let bearer = format!("Bearer {raw_tok}");
    let logout_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/logout")
                .header("authorization", &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(logout_resp.status(), StatusCode::OK);

    let after_logout = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/me")
                .header("authorization", &bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(after_logout.status(), StatusCode::UNAUTHORIZED);

    // 3. Expired session token is rejected with 401
    let exp_tok = login_token(&app, "admin@acme.dev", "Admin123!").await;
    let exp_hash = interview_iq::iam::sha256_hex(&exp_tok);
    {
        let conn = pool.conn.lock().unwrap();
        conn.execute(
            "UPDATE auth_session SET expires_at = '2020-01-01T00:00:00Z' WHERE token_hash = ?1",
            rusqlite::params![exp_hash],
        )
        .unwrap();
    }
    let expired_call = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/auth/me")
                .header("authorization", format!("Bearer {exp_tok}"))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(expired_call.status(), StatusCode::UNAUTHORIZED);

    // 4. System Design & Leadership persistence roundtrip (PUT + GET /api/sessions/:id/sysdesign)
    let fresh_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );
    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &fresh_bearer)
                .body(Body::from(
                    json!({"display_name": "SysDesign Cand", "target_role": "architect"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap();

    let s_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("authorization", &fresh_bearer)
                .body(Body::from(
                    json!({"candidate_id": cand_id, "target_role": "architect"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let sess: Value =
        serde_json::from_slice(&s_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let sid = sess["session"]["id"].as_str().unwrap();

    let put_sd = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/sessions/{sid}/sysdesign"))
                .header("content-type", "application/json")
                .header("authorization", &fresh_bearer)
                .body(Body::from(
                    json!({
                        "scenario_title": "Multi-Region Payments Ledger",
                        "rubric_scores": {"requirements": 5, "data_model": 5, "scaling": 5, "failure_handling": 4},
                        "leadership_scores": {"ownership": 5, "mentoring": 5},
                        "notes": "Strong multi-region active-active ledger trade-offs."
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_sd.status(), StatusCode::OK);

    let get_sd = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sid}/sysdesign"))
                .header("authorization", &fresh_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_sd.status(), StatusCode::OK);
    let sd: Value =
        serde_json::from_slice(&get_sd.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(sd["scenario_title"], "Multi-Region Payments Ledger");
    assert_eq!(sd["leadership_score"], 5.0);
}

#[tokio::test]
async fn test_remediation_tenant_settings_rate_limit_and_ai_blueprint_recovery() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    // 1. Login rate limiter -> 429 after 8 failed attempts
    for _ in 0..8 {
        let r = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth/login")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({"email": "ratelimit-test@acme.dev", "password": "wrong"})
                            .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(r.status(), StatusCode::UNAUTHORIZED);
    }
    let blocked = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({"email": "ratelimit-test@acme.dev", "password": "wrong"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(blocked.status(), StatusCode::TOO_MANY_REQUESTS);

    // 2. V7 Per-Tenant Settings Isolation
    let acme_bearer = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );
    let reg = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "company_name": "Zenith Bank",
                        "plan": "enterprise",
                        "admin_name": "Admin Zenith",
                        "email": "admin@zenithbank.io",
                        "password": "Password123!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let reg_body: Value =
        serde_json::from_slice(&reg.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let zenith_bearer = format!("Bearer {}", reg_body["token"].as_str().unwrap());

    let put_acme = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/settings")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(
                    json!({"role_senior_min_tech": "4.9"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_acme.status(), StatusCode::OK);

    let get_zenith = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/settings")
                .header("authorization", &zenith_bearer)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let z_set: Value =
        serde_json::from_slice(&get_zenith.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(z_set["settings"]["role_senior_min_tech"], "3.8");

    // 3. Real AI-Powered JD Blueprint (disabled -> live mock AI -> 500 failure fallback)
    let bp_disabled = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/blueprints/analyze")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(json!({"title": "Disabled Test", "raw_jd_text": "Senior Java 21 Kafka", "save": false}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let bp_d: Value =
        serde_json::from_slice(&bp_disabled.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(bp_d["ai_powered"], false);
    assert_eq!(bp_d["analysis_mode"], "deterministic_fallback");

    // Spin up mock AI server returning structured JD blueprint JSON
    let mock_ok = axum::Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(|| async {
            let content = json!({
                "estimated_seniority": "senior",
                "technologies": ["Java 21", "Kafka", "PostgreSQL"],
                "domain_requirements": ["Payments Ledger"],
                "key_responsibilities": ["Own settlement pipeline", "Prevent double-spend"],
                "preferred_competencies": ["Kubernetes"],
                "required_competencies": [
                    {"name": "Java Concurrency", "topic_slug": "java-core", "depth_level_1_to_5": 4, "weight": 2.0, "why_included": "Core settlement engine concurrency", "practical_expectation": "Diagnose lock contention"}
                ]
            })
            .to_string();
            axum::Json(json!({"choices": [{"message": {"content": content}}]}))
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(listener, mock_ok).await;
    });

    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/ai/config")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(
                    json!({"provider": "openai", "base_url": format!("http://{addr}"), "model": "mock-jd", "api_key": "sk-key-1234", "timeout_sec": 10}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let bp_ai_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/blueprints/analyze")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(json!({"title": "AI FinTech JD", "raw_jd_text": "Senior Java 21 Kafka Payments Ledger Kubernetes", "save": true}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bp_ai_resp.status(), StatusCode::OK);
    let bp_ai: Value =
        serde_json::from_slice(&bp_ai_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(bp_ai["ai_powered"], true);
    assert_eq!(bp_ai["analysis_mode"], "ai_plus_deterministic_validation");
    assert_eq!(
        bp_ai["ai_insights"]["required_competencies"][0]["why_included"],
        "Core settlement engine concurrency"
    );

    // 4. Failing AI provider (HTTP 500) -> Blueprint falls back honestly AND /api/ai/evaluate-draft returns 400 (never fabricates score)
    let mock_fail = axum::Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(|| async { (StatusCode::INTERNAL_SERVER_ERROR, "upstream error") }),
    );
    let fail_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let fail_addr = fail_listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(fail_listener, mock_fail).await;
    });
    let _ = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/ai/config")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(
                    json!({"provider": "openai", "base_url": format!("http://{fail_addr}"), "model": "broken", "api_key": "sk-key-1234", "timeout_sec": 5}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();

    let bp_fb_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/blueprints/analyze")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(json!({"title": "Fallback Test", "raw_jd_text": "Senior Java Spring Boot", "save": false}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bp_fb_resp.status(), StatusCode::OK);
    let bp_fb: Value =
        serde_json::from_slice(&bp_fb_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(bp_fb["ai_powered"], false);
    assert_eq!(bp_fb["analysis_mode"], "deterministic_fallback");
    assert!(bp_fb["ai_notice"].as_str().unwrap().contains("unavailable"));

    let eval_fail = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/ai/evaluate-draft")
                .header("content-type", "application/json")
                .header("authorization", &acme_bearer)
                .body(Body::from(
                    json!({"question_en": "Outbox", "candidate_answer": "Used outbox"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(eval_fail.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn test_wp01_question_bank_tenant_isolation_and_global_immutability() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    let tenant_a = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    // Register Tenant B ("Beta Corp")
    let reg_b = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "company_name": "Beta Corp",
                        "plan": "pro",
                        "admin_name": "Beta Admin",
                        "email": "admin@betacorp.io",
                        "password": "Password123!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reg_b.status(), StatusCode::OK);
    let reg_b_json: Value =
        serde_json::from_slice(&reg_b.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let tenant_b = format!("Bearer {}", reg_b_json["token"].as_str().unwrap());

    // Fetch global question JAVA-CONC-L3-04
    let get_g = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/questions/JAVA-CONC-L3-04")
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(get_g.status(), StatusCode::OK);
    let global_q: Value =
        serde_json::from_slice(&get_g.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(global_q["company_id"], "global");

    // 1. Global question MUST be immutable to tenants on ALL mutation endpoints (403 Forbidden)
    let put_global = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/questions/JAVA-CONC-L3-04")
                .header("content-type", "application/json")
                .header("authorization", &tenant_a)
                .body(Body::from(global_q.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(put_global.status(), StatusCode::FORBIDDEN);

    let post_global = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions")
                .header("content-type", "application/json")
                .header("authorization", &tenant_a)
                .body(Body::from(global_q.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(post_global.status(), StatusCode::FORBIDDEN);

    let rev_global = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions/JAVA-CONC-L3-04/review")
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(rev_global.status(), StatusCode::FORBIDDEN);

    let del_global = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri("/api/questions/JAVA-CONC-L3-04")
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(del_global.status(), StatusCode::FORBIDDEN);

    let imp_global = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions/import")
                .header("content-type", "application/json")
                .header("authorization", &tenant_a)
                .body(Body::from(
                    json!({
                        "format": "json",
                        "content": json!({"questions": [global_q]}).to_string()
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(imp_global.status(), StatusCode::FORBIDDEN);

    // 2. Tenant A customizes global question -> creates tenant-owned copy
    let cust_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions/JAVA-CONC-L3-04/customize")
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cust_a.status(), StatusCode::OK);
    let mut a_copy: Value =
        serde_json::from_slice(&cust_a.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let a_copy_id = a_copy["id"].as_str().unwrap().to_string();
    assert_eq!(a_copy["company_id"], "default-company");
    assert_ne!(a_copy_id, "JAVA-CONC-L3-04");

    // Tenant A CAN update and review its own copy
    a_copy["en"]["scenario"] = json!("Acme custom production scenario");
    let upd_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/questions/{a_copy_id}"))
                .header("content-type", "application/json")
                .header("authorization", &tenant_a)
                .body(Body::from(a_copy.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(upd_a.status(), StatusCode::OK);

    let rev_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/questions/{a_copy_id}/review"))
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(rev_a.status(), StatusCode::OK);

    // 3. Tenant B MUST NOT see, export, update, upsert, review, import-overwrite, or retire Tenant A's copy!
    let b_get = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/questions/{a_copy_id}"))
                .header("authorization", &tenant_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_get.status(), StatusCode::NOT_FOUND);

    let b_list = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/questions")
                .header("authorization", &tenant_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let b_list_json: Value =
        serde_json::from_slice(&b_list.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(
        !b_list_json
            .as_array()
            .unwrap()
            .iter()
            .any(|q| q["id"] == a_copy_id),
        "Tenant B must never list Tenant A's private question"
    );

    let b_export = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/questions/export?format=json")
                .header("authorization", &tenant_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let b_exp_str = String::from_utf8(
        b_export
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(
        !b_exp_str.contains(&a_copy_id),
        "Tenant B export must never contain Tenant A's private question"
    );

    let b_put = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/questions/{a_copy_id}"))
                .header("content-type", "application/json")
                .header("authorization", &tenant_b)
                .body(Body::from(a_copy.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_put.status(), StatusCode::FORBIDDEN);

    let b_post = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions")
                .header("content-type", "application/json")
                .header("authorization", &tenant_b)
                .body(Body::from(a_copy.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_post.status(), StatusCode::FORBIDDEN);

    let b_rev = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/questions/{a_copy_id}/review"))
                .header("authorization", &tenant_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_rev.status(), StatusCode::FORBIDDEN);

    let b_del = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/questions/{a_copy_id}"))
                .header("authorization", &tenant_b)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_del.status(), StatusCode::FORBIDDEN);

    let b_imp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/questions/import")
                .header("content-type", "application/json")
                .header("authorization", &tenant_b)
                .body(Body::from(
                    json!({
                        "format": "json",
                        "content": json!({"questions": [a_copy]}).to_string()
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(b_imp.status(), StatusCode::FORBIDDEN);

    // 4. Tenant A CAN retire its own copy and audit log records all mutations
    let a_del = app
        .clone()
        .oneshot(
            Request::builder()
                .method("DELETE")
                .uri(format!("/api/questions/{a_copy_id}"))
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(a_del.status(), StatusCode::OK);

    let audits_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/iam/audit")
                .header("authorization", &tenant_a)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let audits: Value =
        serde_json::from_slice(&audits_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    let actions: Vec<&str> = audits
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|x| x["action"].as_str())
        .collect();
    assert!(actions.contains(&"QUESTION_CUSTOMIZED"));
    assert!(actions.contains(&"QUESTION_UPDATED"));
    assert!(actions.contains(&"QUESTION_REVIEWED"));
    assert!(actions.contains(&"QUESTION_RETIRED"));
}

#[tokio::test]
async fn test_wp02_ai_jd_blueprint_validation_dedup_provenance_and_edit() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    let admin = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    // 1. Invalid AI response (missing required_competencies) -> graceful deterministic fallback
    let mock_invalid = axum::Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(|| async {
            axum::Json(json!({
                "choices": [{
                    "message": {
                        "content": json!({"unexpected_key": "not a blueprint"}).to_string()
                    }
                }]
            }))
        }),
    );
    let inv_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let inv_addr = inv_listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(inv_listener, mock_invalid).await;
    });

    let cfg_inv = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/ai/config")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "provider": "openai",
                        "base_url": format!("http://{inv_addr}"),
                        "model": "bad-schema-model",
                        "api_key": "sk-test-wp02",
                        "timeout_sec": 5
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cfg_inv.status(), StatusCode::OK);

    let bp_invalid_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/blueprints/analyze")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "title": "Invalid AI Schema Test",
                        "target_role": "auto",
                        "raw_jd_text": "Senior Java 21 Spring Boot PostgreSQL",
                        "save": false
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bp_invalid_resp.status(), StatusCode::OK);
    let bp_invalid: Value = serde_json::from_slice(
        &bp_invalid_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
    )
    .unwrap();
    assert_eq!(bp_invalid["ai_powered"], false);
    assert_eq!(bp_invalid["analysis_mode"], "deterministic_fallback");
    assert!(bp_invalid["ai_notice"]
        .as_str()
        .unwrap_or("")
        .contains("schema validation"));

    // 2. Valid AI response with duplicate competencies, out-of-range level/weight, invented question IDs, and unsupported skill
    let mock_valid = axum::Router::new().route(
        "/v1/chat/completions",
        axum::routing::post(|| async {
            let ai_payload = json!({
                "estimated_seniority": "senior",
                "summary": "Senior Java FinTech backend role",
                "required_competencies": [
                    {
                        "name": "Java Concurrency",
                        "topic_slug": "java-core",
                        "depth_level_1_to_5": 99,
                        "weight": 50.0,
                        "why_included": "High-throughput payment worker threads",
                        "question_ids": ["HALLUCINATED-Q-999"]
                    },
                    {
                        "name": "java concurrency",
                        "topic_slug": "java-core",
                        "depth_level_1_to_5": 3,
                        "weight": 1.0,
                        "why_included": "Duplicate entry that must be removed"
                    },
                    {
                        "name": "Spring Transactions",
                        "topic_slug": "spring",
                        "depth_level_1_to_5": 4,
                        "weight": 2.0,
                        "why_included": "ACID boundaries in ledger services"
                    },
                    {
                        "name": "Rust eBPF Kernel Tracing",
                        "topic_slug": "nonexistent-ebpf-topic",
                        "depth_level_1_to_5": 4,
                        "weight": 1.5,
                        "why_included": "Low-level packet observability"
                    }
                ],
                "preferred_competencies": ["Kafka"],
                "practical_expectations": ["Own production incidents"],
                "missing_bank_gaps": []
            });
            axum::Json(json!({
                "choices": [{
                    "message": {
                        "content": ai_payload.to_string()
                    }
                }]
            }))
        }),
    );
    let val_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let val_addr = val_listener.local_addr().unwrap();
    tokio::spawn(async move {
        let _ = axum::serve(val_listener, mock_valid).await;
    });

    let cfg_val = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/ai/config")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "provider": "openai",
                        "base_url": format!("http://{val_addr}"),
                        "model": "gpt-4o-mini",
                        "api_key": "sk-test-wp02",
                        "timeout_sec": 5
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cfg_val.status(), StatusCode::OK);

    let bp_ok_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/blueprints/analyze")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "title": "Senior Payments Backend",
                        "target_role": "auto",
                        "raw_jd_text": "Senior Java 21 Spring Boot PostgreSQL Payments Ledger + Rust eBPF",
                        "save": true
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(bp_ok_resp.status(), StatusCode::OK);
    let bp_ok: Value =
        serde_json::from_slice(&bp_ok_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    let bp_id = bp_ok["id"].as_str().unwrap().to_string();

    assert_eq!(bp_ok["ai_powered"], true);
    assert_eq!(bp_ok["analysis_mode"], "ai_plus_deterministic_validation");
    assert_eq!(bp_ok["ai_provider"], "openai");
    assert_eq!(bp_ok["ai_model"], "gpt-4o-mini");
    assert_eq!(bp_ok["prompt_version"], "jd-blueprint-v2");

    // Verify deduplication, clamping, no hallucinated IDs, and explicit gap preservation
    let comps = bp_ok["competencies"].as_array().unwrap();
    let conc_matches: Vec<&Value> = comps
        .iter()
        .filter(|c| {
            c["requirement"]
                .as_str()
                .unwrap_or("")
                .eq_ignore_ascii_case("Java Concurrency")
        })
        .collect();
    assert_eq!(
        conc_matches.len(),
        1,
        "Duplicate competencies must be deduplicated"
    );
    assert_eq!(
        conc_matches[0]["required_level"], 5,
        "Level 99 must be clamped to 5"
    );

    let plan_topics = bp_ok["suggested_plan"]["topics"].as_array().unwrap();
    let conc_topic = plan_topics
        .iter()
        .find(|t| t["topic_slug"] == "java-core")
        .unwrap();
    assert_eq!(
        conc_topic["weight"], 5.0,
        "Weight 50.0 must be clamped to 5.0"
    );

    let bp_str = bp_ok.to_string();
    assert!(
        !bp_str.contains("HALLUCINATED-Q-999"),
        "AI-invented question IDs must never be trusted"
    );

    let ebpf_comp = comps
        .iter()
        .find(|c| c["requirement"] == "Rust eBPF Kernel Tracing")
        .unwrap();
    assert_eq!(
        ebpf_comp["coverage_status"], "gap",
        "Unsupported topic must be preserved as explicit gap"
    );
    assert!(
        bp_ok["gaps"]
            .as_array()
            .unwrap()
            .iter()
            .any(|g| g.as_str().unwrap_or("").contains("Rust eBPF")),
        "Unsupported requirement must appear in blueprint gaps"
    );

    // 3. Provenance persisted in SQLite and returned by GET /api/blueprints
    let list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/blueprints")
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(list_resp.status(), StatusCode::OK);
    let list_json: Value =
        serde_json::from_slice(&list_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let saved = list_json
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["id"] == bp_id)
        .unwrap();
    assert_eq!(saved["analysis_mode"], "ai_plus_deterministic_validation");
    assert_eq!(saved["ai_powered"], true);
    assert_eq!(saved["ai_provider"], "openai");
    assert_eq!(saved["ai_model"], "gpt-4o-mini");
    assert_eq!(saved["prompt_version"], "jd-blueprint-v2");

    // 4. PUT /api/blueprints/:id rejects hallucinated sample_question_id (400 Bad Request)
    let bad_edit = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/blueprints/{bp_id}"))
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "title": "Edited Blueprint",
                        "target_role": "lead",
                        "suggested_plan": {
                            "target_role": "lead",
                            "time_budget_min": 75,
                            "topics": [{
                                "topic_slug": "java-core",
                                "weight": 2.0,
                                "start_level": 4,
                                "sample_question_id": "DOES-NOT-EXIST-999"
                            }],
                            "sample_question_ids": ["DOES-NOT-EXIST-999"]
                        },
                        "gaps": ["Rust eBPF manual probe"]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(
        bad_edit.status(),
        StatusCode::BAD_REQUEST,
        "Hallucinated question ID must be rejected on blueprint edit"
    );

    // 5. PUT /api/blueprints/:id accepts valid interviewer edit and persists + audits
    let valid_q = bp_ok["suggested_plan"]["sample_question_ids"][0]
        .as_str()
        .unwrap()
        .to_string();
    let ok_edit = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/blueprints/{bp_id}"))
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "title": "Reviewed Senior Payments Blueprint",
                        "target_role": "lead",
                        "suggested_plan": {
                            "target_role": "lead",
                            "time_budget_min": 75,
                            "topics": [
                                {"topic_slug": "java-core", "weight": 2.5, "start_level": 4, "sample_question_id": valid_q},
                                {"topic_slug": "spring", "weight": 2.0, "start_level": 4, "sample_question_id": null}
                            ],
                            "sample_question_ids": [valid_q]
                        },
                        "gaps": ["Manual probe: Rust eBPF Kernel Tracing"]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(ok_edit.status(), StatusCode::OK);
    let edited: Value =
        serde_json::from_slice(&ok_edit.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(edited["title"], "Reviewed Senior Payments Blueprint");
    assert_eq!(edited["target_role"], "lead");

    // 6. Start an actual interview session from the edited blueprint
    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({"display_name": "Blueprint Candidate", "target_role": "lead"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap();

    let topic_slugs: Vec<String> = edited["suggested_plan"]["topics"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["topic_slug"].as_str().map(|s| s.to_string()))
        .collect();
    let sample_ids: Vec<String> = edited["suggested_plan"]["sample_question_ids"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|x| x.as_str().map(|s| s.to_string()))
        .collect();

    let sess_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "candidate_id": cand_id,
                        "target_role": edited["target_role"],
                        "topic_slugs": topic_slugs,
                        "sample_question_ids": sample_ids
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(sess_resp.status(), StatusCode::OK);
    let sess: Value =
        serde_json::from_slice(&sess_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert!(
        !sess["questions"].as_array().unwrap().is_empty(),
        "Edited blueprint must launch an actual interview with questions"
    );

    // Audit trail must include BLUEPRINT_UPDATED
    let audit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/iam/audit")
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let audits: Value =
        serde_json::from_slice(&audit_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert!(
        audits
            .as_array()
            .unwrap()
            .iter()
            .any(|a| a["action"] == "BLUEPRINT_UPDATED"),
        "Blueprint edit must be audited"
    );
}

#[tokio::test]
async fn test_wp03_assessment_readiness_and_evidence_quality() {
    use interview_iq::scoring::{compute_session_scores, ScoredAnswerInput, ScoringThresholds};
    use std::collections::BTreeMap;

    let mut weights = BTreeMap::new();
    weights.insert("java-core".into(), ("Java Core".into(), "جافا".into(), 2.0));
    weights.insert(
        "spring".into(),
        ("Spring Boot".into(), "سبرينج".into(), 2.0),
    );
    let th = ScoringThresholds::default();

    let mk_ans = |id: &str, topic: &str, level: i32, score: i32, notes: &str, memo: &str| {
        ScoredAnswerInput {
            question_id: id.into(),
            question_en: format!("Q {id}"),
            question_ar: format!("س {id}"),
            topic_slug: topic.into(),
            topic_name_en: topic.into(),
            topic_name_ar: topic.into(),
            subtopic_slug: "general".into(),
            level,
            outcome: "GOOD".into(),
            score,
            practical_rating: Some(score),
            problem_solving_rating: Some(score),
            depth_rating: Some(score),
            communication_rating: Some(5),
            memorization_flag: memo.into(),
            twist_asked: false,
            twist_passed: None,
            hit_kps: if notes.is_empty() {
                vec![]
            } else {
                vec!["kp1".into()]
            },
            missed_kps: vec![],
            notes: notes.into(),
            evidence_quote: String::new(),
            misconception: String::new(),
            next_validation: String::new(),
        }
    };

    // 1. 0 answers -> Insufficient Evidence, NO manufactured percentage
    let r0 = compute_session_scores(&[], &weights, None, None, None, None, "", &th);
    assert_eq!(r0.assessment_readiness.status, "Insufficient Evidence");
    assert_eq!(r0.assessment_readiness.coverage_pct, None);
    assert_eq!(r0.assessment_readiness.evidence_completeness_pct, None);
    assert!(!r0.assessment_readiness.reasons_en.is_empty());
    assert!(!r0.assessment_readiness.reasons_ar.is_empty());

    // 2. 1 answer -> still Insufficient Evidence, technical_overall preserved, coverage_pct withheld
    let a1 = vec![mk_ans(
        "Q1",
        "java-core",
        3,
        5,
        "Explained JMM happens-before clearly",
        "none",
    )];
    let r1 = compute_session_scores(&a1, &weights, None, None, None, None, "", &th);
    assert_eq!(r1.technical_overall, Some(5.0));
    assert_eq!(r1.assessment_readiness.status, "Insufficient Evidence");
    assert_eq!(r1.assessment_readiness.coverage_pct, None);

    // 3. 2 answers on 1 of 2 topics -> Partially Assessed (50% coverage, unassessed topic in critical gaps)
    let a2 = vec![
        mk_ans(
            "Q1",
            "java-core",
            3,
            5,
            "Explained JMM happens-before",
            "none",
        ),
        mk_ans(
            "Q2",
            "java-core",
            4,
            4,
            "Handled ForkJoinPool deadlock",
            "none",
        ),
    ];
    let r2 = compute_session_scores(&a2, &weights, None, None, None, None, "", &th);
    assert_eq!(r2.assessment_readiness.status, "Partially Assessed");
    assert_eq!(r2.assessment_readiness.coverage_pct, Some(50));
    assert!(r2
        .assessment_readiness
        .unresolved_critical_gaps
        .iter()
        .any(|g| g.contains("Spring Boot")));

    // 4. All topics assessed with >=2 answers each, documented evidence, zero memorization flags -> Sufficient Evidence
    let a4 = vec![
        mk_ans(
            "Q1",
            "java-core",
            3,
            5,
            "Explained JMM happens-before",
            "none",
        ),
        mk_ans(
            "Q2",
            "java-core",
            4,
            4,
            "Diagnosed virtual thread pinning",
            "none",
        ),
        mk_ans(
            "Q3",
            "spring",
            3,
            4,
            "Explained @Transactional self-invocation proxy",
            "none",
        ),
        mk_ans(
            "Q4",
            "spring",
            4,
            5,
            "Separated REQUIRES_NEW audit ledger transaction",
            "none",
        ),
    ];
    let r4 = compute_session_scores(&a4, &weights, None, None, None, None, "HIRE", &th);
    assert_eq!(r4.technical_overall, Some(4.5));
    assert_eq!(r4.assessment_readiness.status, "Sufficient Evidence");
    assert_eq!(r4.assessment_readiness.coverage_pct, Some(100));
    assert_eq!(r4.assessment_readiness.evidence_completeness_pct, Some(100));
    assert!(r4.assessment_readiness.unresolved_critical_gaps.is_empty());

    // 5. Same 4 answers but with an unresolved memorization flag -> drops from Sufficient to Partially Assessed
    let a4_memo = vec![
        mk_ans(
            "Q1",
            "java-core",
            3,
            5,
            "Explained JMM happens-before",
            "suspected",
        ),
        mk_ans(
            "Q2",
            "java-core",
            4,
            4,
            "Diagnosed virtual thread pinning",
            "none",
        ),
        mk_ans(
            "Q3",
            "spring",
            3,
            4,
            "Explained @Transactional proxy",
            "none",
        ),
        mk_ans("Q4", "spring", 4, 5, "Separated REQUIRES_NEW", "none"),
    ];
    let r4_memo = compute_session_scores(&a4_memo, &weights, None, None, None, None, "", &th);
    assert_eq!(r4_memo.assessment_readiness.status, "Partially Assessed");
    assert!(r4_memo
        .assessment_readiness
        .unresolved_critical_gaps
        .iter()
        .any(|g| g.contains("memorization")));

    // 6. End-to-end API & Markdown/HTML export verification
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));
    let admin = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({"display_name": "Readiness Candidate", "target_role": "senior"})
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap();

    let s_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "candidate_id": cand_id,
                        "target_role": "senior",
                        "topic_slugs": ["java-core", "spring"]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let sess: Value =
        serde_json::from_slice(&s_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let sid = sess["session"]["id"].as_str().unwrap();

    let rep_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sid}/report"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(rep_resp.status(), StatusCode::OK);
    let rep: Value =
        serde_json::from_slice(&rep_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(
        rep["scores"]["assessment_readiness"]["status"],
        "Insufficient Evidence"
    );
    assert!(rep["scores"]["assessment_readiness"]["coverage_pct"].is_null());

    let md_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sid}/export?format=md&lang=en"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let md_text = String::from_utf8(
        md_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(
        md_text.starts_with('\u{FEFF}'),
        "Markdown export must start with UTF-8 BOM for Arabic/Windows compatibility"
    );
    assert!(md_text.contains("Assessment Readiness"));
    assert!(md_text.contains("Not reported (Insufficient Evidence)"));

    let csv_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/questions/export?format=csv")
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let csv_text = String::from_utf8(
        csv_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(
        csv_text.starts_with('\u{FEFF}'),
        "Question bank CSV export must start with UTF-8 BOM for Excel Arabic support"
    );
    assert!(
        csv_text.contains("تصمم")
            || csv_text
                .chars()
                .any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)),
        "CSV export must preserve intact Arabic UTF-8 characters"
    );

    let html_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sid}/export?format=html&lang=ar"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let html_text = String::from_utf8(
        html_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes()
            .to_vec(),
    )
    .unwrap();
    assert!(html_text.contains("جاهزية التقييم"));
}

#[tokio::test]
async fn test_wp04_interview_time_management_persistence_overrun_and_per_question() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    let admin = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    // Register a second tenant to verify cross-tenant timer isolation
    let reg_b = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/auth/register")
                .header("content-type", "application/json")
                .body(Body::from(
                    json!({
                        "company_name": "TimerCorp",
                        "plan": "pro",
                        "admin_name": "Timer Admin",
                        "email": "admin@timercorp.io",
                        "password": "Password123!"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let reg_b_json: Value =
        serde_json::from_slice(&reg_b.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let tenant_b = format!("Bearer {}", reg_b_json["token"].as_str().unwrap());

    // 1. Create candidate and start a 30-minute (1800s) session
    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({"display_name": "Timer Candidate", "target_role": "senior"}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let cand: Value =
        serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap();

    let s_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "candidate_id": cand_id,
                        "target_role": "senior",
                        "time_budget_min": 30,
                        "topic_slugs": ["java-core", "spring"],
                        "sample_question_ids": ["JAVA-CONC-L3-04"]
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(s_resp.status(), StatusCode::OK);
    let sess: Value =
        serde_json::from_slice(&s_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let sid = sess["session"]["id"].as_str().unwrap();
    let sq_id = sess["questions"][0]["session_question_id"]
        .as_str()
        .unwrap();

    // 2. Persist approaching-budget + paused state + per-question time (1560s elapsed = 240s remaining)
    let t1_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/sessions/{sid}/timer"))
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "elapsed_sec": 1560,
                        "timer_paused": true,
                        "active_sq_id": sq_id,
                        "active_sq_time_spent_sec": 240
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(t1_resp.status(), StatusCode::OK);
    let t1: Value =
        serde_json::from_slice(&t1_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(t1["budget_sec"], 1800);
    assert_eq!(t1["remaining_sec"], 240);
    assert_eq!(t1["overrun_sec"], 0);
    assert_eq!(t1["warning_level"], "approaching");
    assert_eq!(t1["timer_paused"], true);
    assert_eq!(t1["active_sq_time_spent_sec"], 240);

    // 3. Simulate browser refresh / reopening session via GET /api/sessions/:id -> exact timing restored
    let reload_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sid}"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(reload_resp.status(), StatusCode::OK);
    let reloaded: Value =
        serde_json::from_slice(&reload_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(reloaded["session"]["elapsed_sec"], 1560);
    assert_eq!(reloaded["session"]["timer_paused"], true);
    assert_eq!(reloaded["session"]["remaining_sec"], 240);
    assert_eq!(reloaded["session"]["overrun_sec"], 0);
    assert_eq!(reloaded["session"]["warning_level"], "approaching");
    assert_eq!(reloaded["questions"][0]["time_spent_sec"], 240);

    // 4. Advance into overrun (1950s = +150s over budget) -> warning_level="overrun", NEVER auto-submits or completes!
    let t2_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/sessions/{sid}/timer"))
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "elapsed_sec": 1950,
                        "timer_paused": false,
                        "active_sq_id": sq_id,
                        "active_sq_time_spent_sec": 420
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(t2_resp.status(), StatusCode::OK);
    let t2: Value =
        serde_json::from_slice(&t2_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(t2["remaining_sec"], 0);
    assert_eq!(t2["overrun_sec"], 150);
    assert_eq!(t2["warning_level"], "overrun");
    assert_eq!(
        t2["status"], "active",
        "Timer expiration must NEVER auto-complete the interview"
    );

    let after_overrun = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/sessions/{sid}"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let ao: Value = serde_json::from_slice(
        &after_overrun
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
    )
    .unwrap();
    assert_eq!(ao["session"]["status"], "active");
    assert!(
        ao["questions"][0]["evaluation"].is_null(),
        "Timer expiration must NEVER auto-submit an answer"
    );
    assert_eq!(ao["questions"][0]["time_spent_sec"], 420);

    // 5. Cross-tenant timer update must be rejected (404)
    let cross_t = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/sessions/{sid}/timer"))
                .header("content-type", "application/json")
                .header("authorization", &tenant_b)
                .body(Body::from(
                    json!({"elapsed_sec": 10, "timer_paused": true}).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_t.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn test_wp05_evidence_based_candidate_comparison_and_rubric_warnings() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    let admin = format!(
        "Bearer {}",
        login_token(&app, "admin@acme.dev", "Admin123!").await
    );

    // 1. Create two distinct positions (Senior Backend vs Junior Backend)
    let p1_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/positions")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "title": "Senior Java Payments Engineer",
                        "department": "FinTech",
                        "target_role": "senior",
                        "jd_text": "Java 21 Spring Boot PostgreSQL"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let p1: Value =
        serde_json::from_slice(&p1_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let p1_id = p1["id"].as_str().unwrap().to_string();

    let p2_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/positions")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    json!({
                        "title": "Junior Java Developer",
                        "department": "Core",
                        "target_role": "junior",
                        "jd_text": "Java OOP"
                    })
                    .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let p2: Value =
        serde_json::from_slice(&p2_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let p2_id = p2["id"].as_str().unwrap().to_string();

    // 2. Create 2 candidates on Position 1 (Senior) and 1 candidate on Position 2 (Junior)
    let mk_cand = |name: &str, role: &str, pid: &str, skills: Vec<&str>| {
        json!({
            "display_name": name,
            "target_role": role,
            "position_id": pid,
            "years_experience": 6,
            "skills": skills,
            "resume_text": format!("{name} resume claims expertise in Java and Distributed Systems")
        })
    };

    let c1_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    mk_cand("Nadia S.", "senior", &p1_id, vec!["Java 21", "Kafka"]).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let c1_id =
        serde_json::from_slice::<Value>(&c1_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();

    let c2_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    mk_cand("Omar K.", "senior", &p1_id, vec!["Java 17", "Spring"]).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let _c2_id =
        serde_json::from_slice::<Value>(&c2_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();

    let c3_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("authorization", &admin)
                .body(Body::from(
                    mk_cand("Youssef J.", "junior", &p2_id, vec!["Java"]).to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    let c3_id =
        serde_json::from_slice::<Value>(&c3_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string();

    // 3. Conduct an interview for Nadia (senior, combined) with a recorded human note & decision,
    //    and for Youssef (junior, theory)
    for (cid, role, mode, note, rec) in [
        (
            &c1_id,
            "senior",
            "combined",
            "Explained outbox & idempotency clearly",
            "HIRE",
        ),
        (
            &c3_id,
            "junior",
            "theory",
            "Understood basics of JVM heap",
            "LEAN_HIRE",
        ),
    ] {
        let s_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/sessions")
                    .header("content-type", "application/json")
                    .header("authorization", &admin)
                    .body(Body::from(
                        json!({
                            "candidate_id": cid,
                            "target_role": role,
                            "interview_mode": mode,
                            "topic_slugs": ["java-core", "spring"],
                            "sample_question_ids": ["JAVA-CONC-L3-04"]
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        let sess: Value =
            serde_json::from_slice(&s_resp.into_body().collect().await.unwrap().to_bytes())
                .unwrap();
        let sid = sess["session"]["id"].as_str().unwrap();
        let sq_id = sess["questions"][0]["session_question_id"]
            .as_str()
            .unwrap();

        let _ = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/sessions/{sid}/questions/{sq_id}/evaluate"))
                    .header("content-type", "application/json")
                    .header("authorization", &admin)
                    .body(Body::from(
                        json!({
                            "outcome": "STRONG",
                            "score": 5,
                            "notes": note
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();

        let _ = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri(format!("/api/sessions/{sid}/wrapup"))
                    .header("content-type", "application/json")
                    .header("authorization", &admin)
                    .body(Body::from(
                        json!({
                            "final_recommendation": rec,
                            "final_rationale": format!("Human decision rationale for {role}")
                        })
                        .to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
    }

    // 4. Same-position filter (?position_id=p1_id) -> returns ONLY Nadia & Omar (NOT Junior Youssef)
    let same_pos_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/candidates/compare?position_id={p1_id}"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(same_pos_resp.status(), StatusCode::OK);
    let sp: Value = serde_json::from_slice(
        &same_pos_resp
            .into_body()
            .collect()
            .await
            .unwrap()
            .to_bytes(),
    )
    .unwrap();
    assert_eq!(sp["ranking_policy"], "evidence_based_no_single_score_rank");
    let sp_cands = sp["candidates"].as_array().unwrap();
    assert_eq!(
        sp_cands.len(),
        2,
        "Same-position filter must only include candidates for that position"
    );
    assert!(sp_cands.iter().all(|c| c["position_id"] == p1_id));

    let nadia = sp_cands
        .iter()
        .find(|c| c["candidate_id"] == c1_id)
        .unwrap();
    // Verify 4-way separation: resume_claims, ai_and_system_guidance, demonstrated_evidence, human_decisions
    assert_eq!(nadia["resume_claims"]["skills"][0], "Java 21");
    assert!(nadia["ai_and_system_guidance"]["assessment_readiness"]["status"].is_string());
    assert!(nadia["demonstrated_evidence"]["missing_competencies"]
        .as_array()
        .unwrap()
        .iter()
        .any(|m| m.as_str().unwrap_or("").contains("Spring")));
    assert_eq!(nadia["human_decisions"]["latest_recommendation"], "HIRE");
    assert!(nadia["human_decisions"]["interviewer_notes"]
        .as_array()
        .unwrap()
        .iter()
        .any(|n| n.as_str().unwrap_or("").contains("outbox")));

    // 5. Cross-rubric comparison (Nadia senior/combined vs Youssef junior/theory) -> incompatible warnings triggered!
    let cross_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri(format!("/api/candidates/compare?ids={c1_id},{c3_id}"))
                .header("authorization", &admin)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(cross_resp.status(), StatusCode::OK);
    let cross: Value =
        serde_json::from_slice(&cross_resp.into_body().collect().await.unwrap().to_bytes())
            .unwrap();
    assert_eq!(cross["compatibility"]["compatible"], false);
    let warns: Vec<&str> = cross["compatibility"]["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|w| w.as_str())
        .collect();
    assert!(warns.iter().any(|w| w.contains("different job positions")));
    assert!(warns
        .iter()
        .any(|w| w.contains("Incompatible target role rubrics")));
    assert!(warns
        .iter()
        .any(|w| w.contains("different interview modes")));
}
