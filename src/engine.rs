use crate::models::QuestionSpec;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicCursorState {
    pub topic_slug: String,
    pub weight: f64,
    pub start_level: i32,
    pub current_level: i32,
    pub ceiling_level: i32,
    pub consecutive_failures: i32,
    pub status: String, // open | closed
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskedAnswerRecord {
    pub question_id: String,
    pub topic_slug: String,
    pub subtopic_slug: String,
    pub level: i32,
    pub question_type: String,
    pub outcome: String,
    pub score: i32,
    pub missed_kps: Vec<String>,
    pub memorization_flag: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveSessionState {
    pub target_role: String,
    pub current_topic_slug: String,
    pub topics: Vec<TopicCursorState>,
    pub history: Vec<AskedAnswerRecord>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionSuggestion {
    pub question_id: String,
    pub topic: String,
    pub subtopic: String,
    pub level: i32,
    pub question_type: String,
    pub title_en: String,
    pub title_ar: String,
    pub priority_tier: u8,
    pub reason_en: String,
    pub reason_ar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdaptiveRecommendation {
    pub updated_ceiling: i32,
    pub updated_current_level: i32,
    pub updated_consecutive_failures: i32,
    pub should_close_topic: bool,
    pub close_reason_en: Option<String>,
    pub close_reason_ar: Option<String>,
    pub prompt_twist_first: bool,
    pub auto_memorization_flag: Option<String>,
    pub suggestions: Vec<QuestionSuggestion>,
}

pub fn default_starting_level(role: &str, topic_slug: &str) -> i32 {
    match role.to_lowercase().as_str() {
        "backend" => 2,
        "senior" => 3,
        "lead" | "architect" => {
            if matches!(topic_slug, "system-design" | "leadership") {
                4
            } else {
                3
            }
        }
        _ => 2,
    }
}

/// Pure, deterministic adaptive engine with zero I/O and zero randomness.
pub fn suggest_next(state: &AdaptiveSessionState, bank: &[QuestionSpec]) -> AdaptiveRecommendation {
    let active_bank: Vec<&QuestionSpec> = bank.iter().filter(|q| q.status != "retired").collect();
    let by_id: HashMap<&str, &QuestionSpec> =
        active_bank.iter().map(|q| (q.id.as_str(), *q)).collect();

    let asked_ids: HashSet<&str> = state
        .history
        .iter()
        .map(|h| h.question_id.as_str())
        .collect();

    let used_types: HashSet<&str> = state
        .history
        .iter()
        .map(|h| h.question_type.as_str())
        .collect();

    // Count consecutive questions in the most recent subtopic
    let (last_subtopic, subtopic_streak) = compute_subtopic_streak(&state.history);

    let cursor = state
        .topics
        .iter()
        .find(|t| t.topic_slug == state.current_topic_slug)
        .cloned()
        .unwrap_or(TopicCursorState {
            topic_slug: state.current_topic_slug.clone(),
            weight: 1.0,
            start_level: default_starting_level(&state.target_role, &state.current_topic_slug),
            current_level: default_starting_level(&state.target_role, &state.current_topic_slug),
            ceiling_level: 0,
            consecutive_failures: 0,
            status: "open".into(),
            display_order: 1,
        });

    let last_in_topic = state
        .history
        .iter()
        .rev()
        .find(|h| h.topic_slug == cursor.topic_slug);

    // Compute updated ceiling, failure streak, target level, and closure checks
    let mut ceiling = cursor.ceiling_level;
    let mut failures = cursor.consecutive_failures;
    let mut target_level = cursor.current_level;
    let mut should_close = false;
    let mut close_en = None;
    let mut close_ar = None;
    let mut prompt_twist = false;
    let mut auto_memo = None;

    if let Some(last) = last_in_topic {
        if last.score >= 4 {
            ceiling = ceiling.max(last.level);
        }
        let outcome = last.outcome.to_uppercase();
        match outcome.as_str() {
            "EXCEPTIONAL" => {
                failures = 0;
                if last.level >= 5 {
                    should_close = true;
                    close_en = Some("Candidate passed Level 5 with an Exceptional answer.".into());
                    close_ar = Some("اجتاز المرشح المستوى 5 بإجابة استثنائية.".into());
                } else {
                    target_level = if last.level < 4 { 4 } else { 5 };
                }
            }
            "STRONG" => {
                failures = 0;
                if last.level >= 5 && last.score >= 4 {
                    should_close = true;
                    close_en = Some("Level 5 mastered; topic ceiling reached (L5).".into());
                    close_ar = Some("تم إتقان المستوى 5 والوصول لأعلى سقف في الموضوع.".into());
                } else {
                    target_level = (last.level + 1).min(5);
                }
            }
            "CORRECT" => {
                failures = 0;
                prompt_twist = true;
                target_level = (last.level + 1).min(5);
            }
            "PARTIAL" => {
                failures = 0;
                target_level = last.level;
            }
            "MEMORIZED" => {
                failures += 1;
                auto_memo = Some("suspected".into());
                target_level = (last.level - 1).max(1);
            }
            "INCORRECT" => {
                failures += 1;
                target_level = (last.level - 1).max(1);
            }
            "NO_ANSWER" => {
                failures += 1;
                target_level = (last.level - 1).max(1);
            }
            _ => {}
        }

        if failures >= 2 {
            should_close = true;
            ceiling = ceiling.max(0).min((last.level - 1).max(0));
            close_en = Some(format!(
                "Two consecutive unsuccessful answers; recommend closing '{}' with ceiling L{}.",
                cursor.topic_slug, ceiling
            ));
            close_ar = Some(format!(
                "إجابتان متتاليتان غير ناجحتين؛ يُنصح بإغلاق الموضوع '{}' عند سقف مستوى L{}.",
                cursor.topic_slug, ceiling
            ));
        }
    }

    let mut ranked: Vec<(i32, QuestionSuggestion)> = Vec::new();
    let mut pushed_ids: HashSet<String> = HashSet::new();

    let role_ok = |q: &QuestionSpec| -> bool {
        q.roles.is_empty()
            || q.roles
                .iter()
                .any(|r| r.eq_ignore_ascii_case(&state.target_role))
    };

    // Tier 1: Explicit graph links from last question in current topic
    if !should_close {
        if let Some(last) = last_in_topic {
            if let Some(prev_q) = by_id.get(last.question_id.as_str()) {
                let outcome = last.outcome.to_lowercase();

                // 1a. Followups matching `when` or probing missed KPs
                for f in &prev_q.links.followups {
                    if asked_ids.contains(f.to.as_str()) {
                        continue;
                    }
                    if let Some(cand) = by_id.get(f.to.as_str()) {
                        let when_matches =
                            f.when.is_empty() || f.when.eq_ignore_ascii_case(&outcome);
                        let missed_overlap: Vec<&String> = f
                            .probes
                            .iter()
                            .filter(|p| last.missed_kps.contains(p))
                            .collect();
                        if when_matches || !missed_overlap.is_empty() {
                            let (r_en, r_ar) = if !missed_overlap.is_empty() {
                                let k = missed_overlap
                                    .iter()
                                    .map(|s| s.as_str())
                                    .collect::<Vec<_>>()
                                    .join(", ");
                                (
                                    format!("Direct follow-up probing missed point(s): {k}"),
                                    format!("سؤال متابعة مباشر يفحص النقاط الفائتة: {k}"),
                                )
                            } else {
                                (
                                    format!(
                                        "Linked follow-up for '{}' outcome on {}",
                                        last.outcome, prev_q.id
                                    ),
                                    format!(
                                        "سؤال متابعة مرتبط بنتيجة '{}' للسؤال {}",
                                        last.outcome, prev_q.id
                                    ),
                                )
                            };
                            push_candidate(
                                &mut ranked,
                                &mut pushed_ids,
                                cand,
                                1,
                                1000 + (missed_overlap.len() as i32 * 25),
                                r_en,
                                r_ar,
                            );
                        }
                    }
                }

                // 1b. Harder / Easier explicit links
                match last.outcome.to_uppercase().as_str() {
                    "EXCEPTIONAL" | "STRONG" | "CORRECT" => {
                        for h_id in &prev_q.links.harder {
                            if !asked_ids.contains(h_id.as_str()) {
                                if let Some(cand) = by_id.get(h_id.as_str()) {
                                    push_candidate(
                                        &mut ranked,
                                        &mut pushed_ids,
                                        cand,
                                        1,
                                        950 - (cand.level - target_level).abs() * 10,
                                        format!(
                                            "Explicit harder progression (L{}) from {}",
                                            cand.level, prev_q.id
                                        ),
                                        format!(
                                            "تدرج أصعب مباشر (مستوى L{}) بعد {}",
                                            cand.level, prev_q.id
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    "INCORRECT" | "MEMORIZED" => {
                        for e_id in &prev_q.links.easier {
                            if !asked_ids.contains(e_id.as_str()) {
                                if let Some(cand) = by_id.get(e_id.as_str()) {
                                    let practical_bonus = if last
                                        .outcome
                                        .eq_ignore_ascii_case("MEMORIZED")
                                        && matches!(
                                            cand.question_type.as_str(),
                                            "scenario" | "troubleshooting" | "code-reading"
                                        ) {
                                        40
                                    } else {
                                        0
                                    };
                                    push_candidate(
                                        &mut ranked,
                                        &mut pushed_ids,
                                        cand,
                                        1,
                                        940 + practical_bonus,
                                        format!(
                                            "Diagnostic step-down (L{}) from {} to verify fundamentals",
                                            cand.level, prev_q.id
                                        ),
                                        format!(
                                            "سؤال تشخيصي أبسط (مستوى L{}) للتحقق من الأساسيات بعد {}",
                                            cand.level, prev_q.id
                                        ),
                                    );
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    // Tier 2: Same subtopic (if streak < 3 and topic not closing), target level, probing missed KPs
    let avoid_subtopic = if subtopic_streak >= 3 {
        last_subtopic.as_deref()
    } else {
        None
    };

    if !should_close {
        if let Some(last) = last_in_topic {
            if avoid_subtopic != Some(last.subtopic_slug.as_str()) {
                for cand in &active_bank {
                    if asked_ids.contains(cand.id.as_str())
                        || !role_ok(cand)
                        || cand.topic != cursor.topic_slug
                        || cand.subtopic != last.subtopic_slug
                    {
                        continue;
                    }
                    let level_diff = (cand.level - target_level).abs();
                    if level_diff > 1 {
                        continue;
                    }
                    let kp_hits: Vec<&str> = cand
                        .knowledge_points
                        .iter()
                        .filter(|kp| last.missed_kps.contains(&kp.id))
                        .map(|kp| kp.id.as_str())
                        .collect();
                    let type_bonus = if !used_types.contains(cand.question_type.as_str()) {
                        15
                    } else {
                        0
                    };
                    let memo_bonus = if last.outcome.eq_ignore_ascii_case("MEMORIZED")
                        && matches!(
                            cand.question_type.as_str(),
                            "troubleshooting" | "code-reading" | "scenario"
                        ) {
                        30
                    } else {
                        0
                    };
                    let score = 800 - (level_diff * 40)
                        + (kp_hits.len() as i32 * 35)
                        + type_bonus
                        + memo_bonus;
                    let (r_en, r_ar) = if !kp_hits.is_empty() {
                        let joined = kp_hits.join(", ");
                        (
                            format!(
                                "Same subtopic '{}' at L{}, probes missed KP ({joined})",
                                cand.subtopic, cand.level
                            ),
                            format!(
                                "نفس الفرع '{}' عند مستوى L{} ويفحص النقاط الفائتة ({joined})",
                                cand.subtopic, cand.level
                            ),
                        )
                    } else {
                        (
                            format!(
                                "Continues '{}' at target level L{} ({})",
                                cand.subtopic, cand.level, cand.question_type
                            ),
                            format!(
                                "متابعة في '{}' عند المستوى المستهدف L{} ({})",
                                cand.subtopic, cand.level, cand.question_type
                            ),
                        )
                    };
                    push_candidate(&mut ranked, &mut pushed_ids, cand, 2, score, r_en, r_ar);
                }
            }
        }
    }

    // Tier 3: Another subtopic of the current topic (or first question in current topic)
    if !should_close {
        for cand in &active_bank {
            if asked_ids.contains(cand.id.as_str())
                || !role_ok(cand)
                || cand.topic != cursor.topic_slug
            {
                continue;
            }
            if avoid_subtopic == Some(cand.subtopic.as_str()) {
                continue;
            }
            let level_diff = (cand.level - target_level).abs();
            if level_diff > 1 {
                continue;
            }
            let type_bonus = if !used_types.contains(cand.question_type.as_str()) {
                20
            } else {
                0
            };
            let score = 650 - (level_diff * 45) + type_bonus;
            let (r_en, r_ar) = if state.history.is_empty() || last_in_topic.is_none() {
                (
                    format!(
                        "Opening question for '{}' at role starting level L{}",
                        cand.topic, cand.level
                    ),
                    format!(
                        "سؤال البداية لموضوع '{}' عند مستوى الدور L{}",
                        cand.topic, cand.level
                    ),
                )
            } else if subtopic_streak >= 3 {
                (
                    format!(
                        "Rotating to fresh subtopic '{}' (L{}) after 3 questions in one subtopic",
                        cand.subtopic, cand.level
                    ),
                    format!(
                        "الانتقال لفرع جديد '{}' (مستوى L{}) لتنويع التقييم بعد 3 أسئلة متتالية",
                        cand.subtopic, cand.level
                    ),
                )
            } else {
                (
                    format!(
                        "Broadens '{}' coverage via subtopic '{}' (L{})",
                        cand.topic, cand.subtopic, cand.level
                    ),
                    format!(
                        "توسيع تغطية '{}' عبر فرع '{}' (مستوى L{})",
                        cand.topic, cand.subtopic, cand.level
                    ),
                )
            };
            push_candidate(&mut ranked, &mut pushed_ids, cand, 3, score, r_en, r_ar);
        }
    }

    // Tier 4: Next open topic in interview plan (ordered by weight DESC, display_order ASC)
    let mut next_topics: Vec<&TopicCursorState> = state
        .topics
        .iter()
        .filter(|t| t.status == "open" && t.topic_slug != cursor.topic_slug)
        .collect();
    next_topics.sort_by(|a, b| {
        b.weight
            .partial_cmp(&a.weight)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.display_order.cmp(&b.display_order))
    });

    for nt in next_topics {
        let nt_level = nt.current_level;
        for cand in &active_bank {
            if asked_ids.contains(cand.id.as_str()) || !role_ok(cand) || cand.topic != nt.topic_slug
            {
                continue;
            }
            let level_diff = (cand.level - nt_level).abs();
            if level_diff > 1 {
                continue;
            }
            let weight_bonus = (nt.weight * 10.0) as i32;
            let score = 450 + weight_bonus - (level_diff * 40);
            push_candidate(
                &mut ranked,
                &mut pushed_ids,
                cand,
                4,
                score,
                format!(
                    "Transition to next planned topic '{}' at L{} (weight {:.1})",
                    nt.topic_slug, cand.level, nt.weight
                ),
                format!(
                    "الانتقال للموضوع التالي في الخطة '{}' عند مستوى L{} (الوزن {:.1})",
                    nt.topic_slug, cand.level, nt.weight
                ),
            );
        }
    }

    // Deterministic sort: highest score first, tie-break by priority_tier ASC, then question_id ASC
    ranked.sort_by(|(sa, qa), (sb, qb)| {
        sb.cmp(sa)
            .then_with(|| qa.priority_tier.cmp(&qb.priority_tier))
            .then_with(|| qa.question_id.cmp(&qb.question_id))
    });

    let suggestions = ranked.into_iter().take(3).map(|(_, s)| s).collect();

    AdaptiveRecommendation {
        updated_ceiling: ceiling,
        updated_current_level: target_level,
        updated_consecutive_failures: failures,
        should_close_topic: should_close,
        close_reason_en: close_en,
        close_reason_ar: close_ar,
        prompt_twist_first: prompt_twist,
        auto_memorization_flag: auto_memo,
        suggestions,
    }
}

fn compute_subtopic_streak(history: &[AskedAnswerRecord]) -> (Option<String>, usize) {
    let Some(last) = history.last() else {
        return (None, 0);
    };
    let target = &last.subtopic_slug;
    let count = history
        .iter()
        .rev()
        .take_while(|h| &h.subtopic_slug == target)
        .count();
    (Some(target.clone()), count)
}

fn push_candidate(
    ranked: &mut Vec<(i32, QuestionSuggestion)>,
    pushed_ids: &mut HashSet<String>,
    cand: &QuestionSpec,
    tier: u8,
    score: i32,
    reason_en: String,
    reason_ar: String,
) {
    if !pushed_ids.insert(cand.id.clone()) {
        return;
    }
    ranked.push((
        score,
        QuestionSuggestion {
            question_id: cand.id.clone(),
            topic: cand.topic.clone(),
            subtopic: cand.subtopic.clone(),
            level: cand.level,
            question_type: cand.question_type.clone(),
            title_en: truncate_line(&cand.en.question, 110),
            title_ar: truncate_line(&cand.ar.question, 110),
            priority_tier: tier,
            reason_en,
            reason_ar,
        },
    ));
}

fn truncate_line(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        s.to_string()
    } else {
        let prefix: String = chars.into_iter().take(max_chars).collect();
        format!("{prefix}…")
    }
}
