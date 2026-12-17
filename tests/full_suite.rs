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
    assert_eq!(rec_memo.auto_memorization_flag.as_deref(), Some("suspected"));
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
            missed_kps: vec!["kp-lock-ordering".into()],
            notes: "Confident delivery but suggested Thread.yield()".into(),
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
            missed_kps: vec!["kp-visibility".into()],
            notes: "".into(),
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

#[tokio::test]
async fn test_full_interview_api_flow_versioning_and_bilingual_exports() {
    let pool = DbPool::in_memory(Path::new("migrations")).unwrap();
    bootstrap_bank(&pool, Path::new("question-bank")).unwrap();
    let app = build_app(pool, Path::new("static"));

    // 1. Create candidate
    let req = Request::builder()
        .method("POST")
        .uri("/api/candidates")
        .header("content-type", "application/json")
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

    // 4. Edit JAVA-CONC-L3-04 in bank -> creates v2 while past session snapshot stays intact!
    let get_q = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/questions/JAVA-CONC-L3-04")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let mut q_obj: Value =
        serde_json::from_slice(&get_q.into_body().collect().await.unwrap().to_bytes()).unwrap();
    q_obj["en"]["scenario"] = json!("Updated v2 scenario text");
    let put_q = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri("/api/questions/JAVA-CONC-L3-04")
                .header("content-type", "application/json")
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
                .uri("/api/questions/JAVA-CONC-L3-04")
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
                .uri(format!("/api/sessions/{session_id}/questions/{sq_id}/evaluate"))
                .header("content-type", "application/json")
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

    // 1. Create a second SaaS company ("Nova FinTech")
    let co_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/companies")
                .header("content-type", "application/json")
                .body(Body::from(json!({"name": "Nova FinTech", "plan": "enterprise"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(co_resp.status(), StatusCode::OK);
    let nova: Value = serde_json::from_slice(&co_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let nova_id = nova["id"].as_str().unwrap().to_string();

    // 2. Add an interviewer under Nova FinTech
    let iv_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/interviewers")
                .header("content-type", "application/json")
                .header("x-company-id", &nova_id)
                .body(Body::from(json!({"display_name": "Hossam El-Sayed", "email": "hossam@nova.io", "role": "staff"}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(iv_resp.status(), StatusCode::OK);
    let iv: Value = serde_json::from_slice(&iv_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let iv_id = iv["id"].as_str().unwrap().to_string();

    // 3. Create & edit candidate under Nova FinTech
    let c_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/candidates")
                .header("content-type", "application/json")
                .header("x-company-id", &nova_id)
                .body(Body::from(json!({"display_name": "Youssef T.", "target_role": "backend", "years_experience": 4}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    let cand: Value = serde_json::from_slice(&c_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    let cand_id = cand["id"].as_str().unwrap().to_string();

    let edit_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("PUT")
                .uri(format!("/api/candidates/{cand_id}"))
                .header("content-type", "application/json")
                .header("x-company-id", &nova_id)
                .body(Body::from(json!({"display_name": "Youssef Tarek", "target_role": "senior", "years_experience": 6}).to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(edit_resp.status(), StatusCode::OK);

    // 4. Verify strict SaaS isolation: default-company MUST NOT see Nova FinTech's candidate!
    let def_list_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/candidates")
                .header("x-company-id", "default-company")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let def_list: Value = serde_json::from_slice(&def_list_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(def_list.as_array().unwrap().len(), 0);

    // 5. Start session with interviewer attribution + sample questions per category
    let sess_resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/sessions")
                .header("content-type", "application/json")
                .header("x-company-id", &nova_id)
                .header("x-interviewer-id", &iv_id)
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
    let sess: Value = serde_json::from_slice(&sess_resp.into_body().collect().await.unwrap().to_bytes()).unwrap();
    assert_eq!(sess["session"]["interviewer_name"], "Hossam El-Sayed");
    assert_eq!(sess["session"]["company_name"], "Nova FinTech");
    assert_eq!(sess["questions"].as_array().unwrap().len(), 2);
}
