use crate::db::{new_id, now_iso};
use crate::error::{AppError, AppResult};
use crate::models::{
    FollowupLinkSpec, KnowledgePointSpec, LocalizedList, LocalizedPrompt, LocalizedText,
    QuestionBankFile, QuestionLinksSpec, QuestionSpec, ScenarioStepSpec,
};
use crate::validator::{validate_bank, ValidationReport};
use rusqlite::{params, Connection};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn load_bank_dir(bank_dir: &Path) -> AppResult<Vec<QuestionSpec>> {
    if !bank_dir.exists() {
        return Ok(Vec::new());
    }
    let mut files: Vec<PathBuf> = fs::read_dir(bank_dir)?
        .filter_map(|e| e.ok().map(|x| x.path()))
        .filter(|p| {
            matches!(
                p.extension().and_then(|s| s.to_str()),
                Some("yaml") | Some("yml")
            )
        })
        .collect();
    files.sort();

    let mut all = Vec::new();
    for file in files {
        let raw = fs::read_to_string(&file)?;
        let parsed = parse_questions_yaml(&raw).map_err(|e| {
            AppError::Validation(format!("Failed parsing {}: {e}", file.display()))
        })?;
        all.extend(parsed);
    }
    Ok(all)
}

pub fn parse_questions_yaml(raw: &str) -> AppResult<Vec<QuestionSpec>> {
    if let Ok(wrapped) = serde_yaml::from_str::<QuestionBankFile>(raw) {
        return Ok(wrapped.questions);
    }
    let list: Vec<QuestionSpec> = serde_yaml::from_str(raw)?;
    Ok(list)
}

pub fn parse_questions_json(raw: &str) -> AppResult<Vec<QuestionSpec>> {
    if let Ok(wrapped) = serde_json::from_str::<QuestionBankFile>(raw) {
        return Ok(wrapped.questions);
    }
    let list: Vec<QuestionSpec> = serde_json::from_str(raw)?;
    Ok(list)
}

pub fn parse_questions_csv(raw: &str) -> AppResult<Vec<QuestionSpec>> {
    let mut rdr = csv::Reader::from_reader(raw.as_bytes());
    let mut out = Vec::new();
    for result in rdr.records() {
        let rec = result?;
        let get = |idx: usize| rec.get(idx).unwrap_or("").trim().to_string();
        let id = get(0);
        if id.is_empty() {
            continue;
        }
        let kps: Vec<KnowledgePointSpec> = get(10)
            .split('|')
            .filter(|s| !s.trim().is_empty())
            .enumerate()
            .map(|(i, part)| {
                let mut sp = part.splitn(2, ':');
                let code = sp.next().unwrap_or("").trim();
                let txt = sp.next().unwrap_or(code).trim();
                KnowledgePointSpec {
                    id: if code.is_empty() {
                        format!("kp-{}", i + 1)
                    } else {
                        code.to_string()
                    },
                    text: txt.to_string(),
                    text_ar: String::new(),
                }
            })
            .collect();

        let split_pipe = |s: String| -> Vec<String> {
            s.split('|')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect()
        };

        out.push(QuestionSpec {
            id,
            topic: get(1),
            subtopic: get(2),
            level: get(3).parse::<i32>().unwrap_or(2),
            question_type: if get(4).is_empty() {
                "scenario".into()
            } else {
                get(4)
            },
            status: if get(5).is_empty() {
                "draft".into()
            } else {
                get(5)
            },
            en: LocalizedPrompt {
                question: get(6),
                scenario: get(7),
            },
            ar: LocalizedPrompt {
                question: get(8),
                scenario: get(9),
            },
            knowledge_points: if kps.is_empty() {
                vec![KnowledgePointSpec {
                    id: "kp-core".into(),
                    text: "Core concept".into(),
                    text_ar: String::new(),
                }]
            } else {
                kps
            },
            strong_indicators: split_pipe(get(11)),
            weak_indicators: split_pipe(get(12)),
            twist_probe: LocalizedText {
                en: get(13),
                ar: get(14),
            },
            roles: vec![
                "backend".into(),
                "senior".into(),
                "lead".into(),
                "architect".into(),
            ],
            needs_verification: false,
            ar_needs_review: false,
            source: "csv-import".into(),
            misconceptions: Vec::new(),
            hints: LocalizedList::default(),
            scenario_steps: Vec::new(),
            links: QuestionLinksSpec::default(),
            evaluation_criteria: Vec::new(),
            tags: Vec::new(),
            version_num: None,
        });
    }
    Ok(out)
}

pub fn export_questions_csv(questions: &[QuestionSpec]) -> AppResult<String> {
    let mut wtr = csv::Writer::from_writer(vec![]);
    wtr.write_record([
        "id",
        "topic",
        "subtopic",
        "level",
        "type",
        "status",
        "en_question",
        "en_scenario",
        "ar_question",
        "ar_scenario",
        "knowledge_points",
        "strong_indicators",
        "weak_indicators",
        "twist_en",
        "twist_ar",
    ])?;
    for q in questions {
        let kps = q
            .knowledge_points
            .iter()
            .map(|k| format!("{}:{}", k.id, k.text))
            .collect::<Vec<_>>()
            .join(" | ");
        wtr.write_record([
            &q.id,
            &q.topic,
            &q.subtopic,
            &q.level.to_string(),
            &q.question_type,
            &q.status,
            &q.en.question,
            &q.en.scenario,
            &q.ar.question,
            &q.ar.scenario,
            &kps,
            &q.strong_indicators.join(" | "),
            &q.weak_indicators.join(" | "),
            &q.twist_probe.en,
            &q.twist_probe.ar,
        ])?;
    }
    let bytes = wtr.into_inner().map_err(|e| AppError::Validation(e.to_string()))?;
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

pub fn import_questions_into_db(
    conn: &mut Connection,
    questions: &[QuestionSpec],
    create_new_version_on_edit: bool,
) -> AppResult<ValidationReport> {
    let existing_ids: HashSet<String> = {
        let mut stmt = conn.prepare("SELECT id FROM question")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        rows.filter_map(|r| r.ok()).collect()
    };

    let report = validate_bank(questions, Some(&existing_ids));
    if !report.valid {
        return Err(AppError::Validation(format!(
            "Question bank validation failed: {}",
            report.errors.join("; ")
        )));
    }

    let tx = conn.transaction()?;
    let now = now_iso();

    // Pass 1: Ensure topics/subtopics & upsert question + question_version + texts + KPs
    for q in questions {
        let topic_id = ensure_topic(&tx, &q.topic)?;
        let subtopic_id = ensure_subtopic(&tx, &topic_id, &q.topic, &q.subtopic)?;

        let existing_ver: Option<(String, i32)> = tx
            .query_row(
                "SELECT q.current_version_id, COALESCE(v.version_num, 1)
                 FROM question q
                 LEFT JOIN question_version v ON v.id = q.current_version_id
                 WHERE q.id = ?1",
                params![q.id],
                |r| Ok((r.get::<_, Option<String>>(0)?.unwrap_or_default(), r.get(1)?)),
            )
            .ok();

        if existing_ver.is_none() {
            tx.execute(
                "INSERT INTO question
                 (id, topic_id, subtopic_id, level, question_type, status, needs_verification, ar_needs_review, source, current_version_id, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL, ?10, ?10)",
                params![
                    q.id,
                    topic_id,
                    subtopic_id,
                    q.level,
                    q.question_type,
                    q.status,
                    i32::from(q.needs_verification),
                    i32::from(q.ar_needs_review),
                    q.source,
                    now
                ],
            )?;
            let ver_id = insert_question_version(&tx, q, 1, &now)?;
            tx.execute(
                "UPDATE question SET current_version_id = ?1 WHERE id = ?2",
                params![ver_id, q.id],
            )?;
        } else if create_new_version_on_edit {
            let (_, cur_num) = existing_ver.unwrap();
            let next_num = cur_num + 1;
            let ver_id = insert_question_version(&tx, q, next_num, &now)?;
            tx.execute(
                "UPDATE question
                 SET topic_id = ?1, subtopic_id = ?2, level = ?3, question_type = ?4,
                     status = ?5, needs_verification = ?6, ar_needs_review = ?7,
                     current_version_id = ?8, updated_at = ?9
                 WHERE id = ?10",
                params![
                    topic_id,
                    subtopic_id,
                    q.level,
                    q.question_type,
                    q.status,
                    i32::from(q.needs_verification),
                    i32::from(q.ar_needs_review),
                    ver_id,
                    now,
                    q.id
                ],
            )?;
        } else if let Some((ver_id, _)) = existing_ver {
            // Backfill bilingual hints on existing DB records when YAML bank adds them
            if !ver_id.is_empty() {
                if !q.hints.en.is_empty() {
                    tx.execute(
                        "UPDATE question_text SET hints_json = ?1
                         WHERE question_version_id = ?2 AND lang = 'en'
                           AND (hints_json = '' OR hints_json = '[]')",
                        params![serde_json::to_string(&q.hints.en)?, ver_id],
                    )?;
                }
                if !q.hints.ar.is_empty() {
                    tx.execute(
                        "UPDATE question_text SET hints_json = ?1
                         WHERE question_version_id = ?2 AND lang = 'ar'
                           AND (hints_json = '' OR hints_json = '[]')",
                        params![serde_json::to_string(&q.hints.ar)?, ver_id],
                    )?;
                }
            }
        }

        // Sync tags idempotently
        tx.execute("DELETE FROM question_tag WHERE question_id = ?1", params![q.id])?;
        for tag in &q.tags {
            tx.execute(
                "INSERT INTO question_tag (id, question_id, tag) VALUES (?1, ?2, ?3)",
                params![new_id(), q.id, tag],
            )?;
        }
    }

    // Pass 2: Sync links once all question IDs exist
    for q in questions {
        tx.execute(
            "DELETE FROM question_link WHERE from_question_id = ?1",
            params![q.id],
        )?;
        for target in &q.links.easier {
            tx.execute(
                "INSERT INTO question_link (id, from_question_id, to_question_id, link_type, when_outcome, probes_json)
                 VALUES (?1, ?2, ?3, 'easier', '', '[]')",
                params![new_id(), q.id, target],
            )?;
        }
        for target in &q.links.harder {
            tx.execute(
                "INSERT INTO question_link (id, from_question_id, to_question_id, link_type, when_outcome, probes_json)
                 VALUES (?1, ?2, ?3, 'harder', '', '[]')",
                params![new_id(), q.id, target],
            )?;
        }
        for target in &q.links.alternative {
            tx.execute(
                "INSERT INTO question_link (id, from_question_id, to_question_id, link_type, when_outcome, probes_json)
                 VALUES (?1, ?2, ?3, 'alternative', '', '[]')",
                params![new_id(), q.id, target],
            )?;
        }
        for f in &q.links.followups {
            tx.execute(
                "INSERT INTO question_link (id, from_question_id, to_question_id, link_type, when_outcome, probes_json)
                 VALUES (?1, ?2, ?3, 'followup', ?4, ?5)",
                params![
                    new_id(),
                    q.id,
                    f.to,
                    f.when,
                    serde_json::to_string(&f.probes)?
                ],
            )?;
        }
    }

    tx.commit()?;
    Ok(report)
}

fn insert_question_version(
    conn: &Connection,
    q: &QuestionSpec,
    version_num: i32,
    now: &str,
) -> AppResult<String> {
    let ver_id = new_id();
    conn.execute(
        "INSERT INTO question_version
         (id, question_id, version_num, roles_json, strong_indicators_json, weak_indicators_json,
          misconceptions_json, evaluation_criteria_json, scenario_steps_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            ver_id,
            q.id,
            version_num,
            serde_json::to_string(&q.roles)?,
            serde_json::to_string(&q.strong_indicators)?,
            serde_json::to_string(&q.weak_indicators)?,
            serde_json::to_string(&q.misconceptions)?,
            serde_json::to_string(&q.evaluation_criteria)?,
            serde_json::to_string(&q.scenario_steps)?,
            now
        ],
    )?;

    conn.execute(
        "INSERT INTO question_text
         (id, question_version_id, lang, question_text, scenario_text, twist_probe_text, hints_json)
         VALUES (?1, ?2, 'en', ?3, ?4, ?5, ?6)",
        params![
            new_id(),
            ver_id,
            q.en.question,
            q.en.scenario,
            q.twist_probe.en,
            serde_json::to_string(&q.hints.en)?
        ],
    )?;

    conn.execute(
        "INSERT INTO question_text
         (id, question_version_id, lang, question_text, scenario_text, twist_probe_text, hints_json)
         VALUES (?1, ?2, 'ar', ?3, ?4, ?5, ?6)",
        params![
            new_id(),
            ver_id,
            q.ar.question,
            q.ar.scenario,
            q.twist_probe.ar,
            serde_json::to_string(&q.hints.ar)?
        ],
    )?;

    for (idx, kp) in q.knowledge_points.iter().enumerate() {
        conn.execute(
            "INSERT INTO knowledge_point
             (id, question_version_id, kp_code, description_en, description_ar, display_order)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                new_id(),
                ver_id,
                kp.id,
                kp.text,
                kp.text_ar,
                (idx + 1) as i32
            ],
        )?;
    }

    Ok(ver_id)
}

fn ensure_topic(conn: &Connection, slug: &str) -> AppResult<String> {
    if let Ok(id) = conn.query_row(
        "SELECT id FROM topic WHERE slug = ?1",
        params![slug],
        |r| r.get::<_, String>(0),
    ) {
        return Ok(id);
    }
    let id = format!("topic-{slug}");
    let title = slug.replace('-', " ").to_uppercase();
    conn.execute(
        "INSERT INTO topic (id, slug, name_en, name_ar, category, display_order, is_optional)
         VALUES (?1, ?2, ?3, ?3, 'custom', 99, 0)",
        params![id, slug, title],
    )?;
    Ok(id)
}

fn ensure_subtopic(
    conn: &Connection,
    topic_id: &str,
    topic_slug: &str,
    sub_slug: &str,
) -> AppResult<String> {
    if let Ok(id) = conn.query_row(
        "SELECT id FROM subtopic WHERE topic_id = ?1 AND slug = ?2",
        params![topic_id, sub_slug],
        |r| r.get::<_, String>(0),
    ) {
        return Ok(id);
    }
    let id = format!("sub-{topic_slug}-{sub_slug}");
    let title = sub_slug.replace('-', " ");
    conn.execute(
        "INSERT INTO subtopic (id, topic_id, slug, name_en, name_ar, display_order)
         VALUES (?1, ?2, ?3, ?4, ?4, 99)",
        params![id, topic_id, sub_slug, title],
    )?;
    Ok(id)
}

pub fn load_all_questions_from_db(
    conn: &Connection,
    include_retired: bool,
) -> AppResult<Vec<QuestionSpec>> {
    let sql = if include_retired {
        "SELECT q.id, t.slug, st.slug, q.level, q.question_type, q.status,
                q.needs_verification, q.ar_needs_review, q.source, q.current_version_id,
                v.version_num, v.roles_json, v.strong_indicators_json, v.weak_indicators_json,
                v.misconceptions_json, v.evaluation_criteria_json, v.scenario_steps_json
         FROM question q
         JOIN topic t ON t.id = q.topic_id
         JOIN subtopic st ON st.id = q.subtopic_id
         JOIN question_version v ON v.id = q.current_version_id
         ORDER BY t.display_order, st.display_order, q.level, q.id"
    } else {
        "SELECT q.id, t.slug, st.slug, q.level, q.question_type, q.status,
                q.needs_verification, q.ar_needs_review, q.source, q.current_version_id,
                v.version_num, v.roles_json, v.strong_indicators_json, v.weak_indicators_json,
                v.misconceptions_json, v.evaluation_criteria_json, v.scenario_steps_json
         FROM question q
         JOIN topic t ON t.id = q.topic_id
         JOIN subtopic st ON st.id = q.subtopic_id
         JOIN question_version v ON v.id = q.current_version_id
         WHERE q.status != 'retired'
         ORDER BY t.display_order, st.display_order, q.level, q.id"
    };

    let mut stmt = conn.prepare(sql)?;
    let base_rows: Vec<(
        String,
        String,
        String,
        i32,
        String,
        String,
        bool,
        bool,
        String,
        String,
        i32,
        String,
        String,
        String,
        String,
        String,
        String,
    )> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get::<_, i32>(6)? != 0,
                r.get::<_, i32>(7)? != 0,
                r.get(8)?,
                r.get(9)?,
                r.get(10)?,
                r.get(11)?,
                r.get(12)?,
                r.get(13)?,
                r.get(14)?,
                r.get(15)?,
                r.get(16)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut out = Vec::with_capacity(base_rows.len());
    for (
        id,
        topic,
        subtopic,
        level,
        qtype,
        status,
        needs_ver,
        ar_rev,
        source,
        ver_id,
        ver_num,
        roles_j,
        strong_j,
        weak_j,
        misc_j,
        crit_j,
        steps_j,
    ) in base_rows
    {
        let (en_q, en_s, en_tw, en_hints) = load_text(conn, &ver_id, "en")?;
        let (ar_q, ar_s, ar_tw, ar_hints) = load_text(conn, &ver_id, "ar")?;
        let kps = load_kps(conn, &ver_id)?;
        let links = load_links(conn, &id)?;
        let tags = load_tags(conn, &id)?;

        out.push(QuestionSpec {
            id,
            topic,
            subtopic,
            level,
            question_type: qtype,
            roles: serde_json::from_str(&roles_j).unwrap_or_default(),
            status,
            needs_verification: needs_ver,
            ar_needs_review: ar_rev,
            source,
            en: LocalizedPrompt {
                question: en_q,
                scenario: en_s,
            },
            ar: LocalizedPrompt {
                question: ar_q,
                scenario: ar_s,
            },
            knowledge_points: kps,
            strong_indicators: serde_json::from_str(&strong_j).unwrap_or_default(),
            weak_indicators: serde_json::from_str(&weak_j).unwrap_or_default(),
            misconceptions: serde_json::from_str(&misc_j).unwrap_or_default(),
            twist_probe: LocalizedText {
                en: en_tw,
                ar: ar_tw,
            },
            hints: LocalizedList {
                en: en_hints,
                ar: ar_hints,
            },
            scenario_steps: serde_json::from_str::<Vec<ScenarioStepSpec>>(&steps_j)
                .unwrap_or_default(),
            links,
            evaluation_criteria: serde_json::from_str(&crit_j).unwrap_or_default(),
            tags,
            version_num: Some(ver_num),
        });
    }

    Ok(out)
}

fn load_text(
    conn: &Connection,
    ver_id: &str,
    lang: &str,
) -> AppResult<(String, String, String, Vec<String>)> {
    let res = conn.query_row(
        "SELECT question_text, scenario_text, twist_probe_text, hints_json
         FROM question_text WHERE question_version_id = ?1 AND lang = ?2",
        params![ver_id, lang],
        |r| {
            let q: String = r.get(0)?;
            let s: String = r.get(1)?;
            let tw: String = r.get(2)?;
            let hj: String = r.get(3)?;
            Ok((q, s, tw, hj))
        },
    );
    match res {
        Ok((q, s, tw, hj)) => Ok((
            q,
            s,
            tw,
            serde_json::from_str::<Vec<String>>(&hj).unwrap_or_default(),
        )),
        Err(_) => Ok((String::new(), String::new(), String::new(), Vec::new())),
    }
}

fn load_kps(conn: &Connection, ver_id: &str) -> AppResult<Vec<KnowledgePointSpec>> {
    let mut stmt = conn.prepare(
        "SELECT kp_code, description_en, description_ar
         FROM knowledge_point WHERE question_version_id = ?1 ORDER BY display_order",
    )?;
    let rows = stmt.query_map(params![ver_id], |r| {
        Ok(KnowledgePointSpec {
            id: r.get(0)?,
            text: r.get(1)?,
            text_ar: r.get(2)?,
        })
    })?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}

fn load_links(conn: &Connection, question_id: &str) -> AppResult<QuestionLinksSpec> {
    let mut spec = QuestionLinksSpec::default();
    let mut stmt = conn.prepare(
        "SELECT to_question_id, link_type, when_outcome, probes_json
         FROM question_link WHERE from_question_id = ?1",
    )?;
    let rows = stmt.query_map(params![question_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
        ))
    })?;
    for row in rows.flatten() {
        let (to, ltype, when, probes_j) = row;
        match ltype.as_str() {
            "easier" => spec.easier.push(to),
            "harder" => spec.harder.push(to),
            "alternative" => spec.alternative.push(to),
            "followup" => spec.followups.push(FollowupLinkSpec {
                to,
                when,
                probes: serde_json::from_str(&probes_j).unwrap_or_default(),
            }),
            _ => {}
        }
    }
    Ok(spec)
}

fn load_tags(conn: &Connection, question_id: &str) -> AppResult<Vec<String>> {
    let mut stmt = conn.prepare("SELECT tag FROM question_tag WHERE question_id = ?1")?;
    let rows = stmt.query_map(params![question_id], |r| r.get::<_, String>(0))?;
    Ok(rows.filter_map(|r| r.ok()).collect())
}
