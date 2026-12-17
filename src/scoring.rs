use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringThresholds {
    pub confidence_high_min_answers: usize,
    pub confidence_high_min_levels: usize,
    pub confidence_high_max_spread: i32,
    pub confidence_low_max_answers: usize,
    pub divergence_high_feeling: i32,
    pub divergence_low_tech: f64,
    pub divergence_low_feeling: i32,
    pub divergence_high_tech: f64,
    pub role_senior_min_tech: f64,
    pub role_senior_min_ceiling: i32,
    pub role_lead_min_tech: f64,
    pub role_lead_min_leadership: f64,
    pub role_architect_min_sysdesign: f64,
}

impl Default for ScoringThresholds {
    fn default() -> Self {
        Self {
            confidence_high_min_answers: 3,
            confidence_high_min_levels: 2,
            confidence_high_max_spread: 2,
            confidence_low_max_answers: 1,
            divergence_high_feeling: 8,
            divergence_low_tech: 3.0,
            divergence_low_feeling: 4,
            divergence_high_tech: 4.5,
            role_senior_min_tech: 3.8,
            role_senior_min_ceiling: 4,
            role_lead_min_tech: 4.2,
            role_lead_min_leadership: 4.0,
            role_architect_min_sysdesign: 4.8,
        }
    }
}

impl ScoringThresholds {
    pub fn from_map(map: &BTreeMap<String, String>) -> Self {
        let mut d = Self::default();
        if let Some(v) = map
            .get("confidence_high_min_answers")
            .and_then(|s| s.parse().ok())
        {
            d.confidence_high_min_answers = v;
        }
        if let Some(v) = map
            .get("confidence_high_min_levels")
            .and_then(|s| s.parse().ok())
        {
            d.confidence_high_min_levels = v;
        }
        if let Some(v) = map
            .get("confidence_high_max_spread")
            .and_then(|s| s.parse().ok())
        {
            d.confidence_high_max_spread = v;
        }
        if let Some(v) = map
            .get("confidence_low_max_answers")
            .and_then(|s| s.parse().ok())
        {
            d.confidence_low_max_answers = v;
        }
        if let Some(v) = map
            .get("divergence_high_feeling")
            .and_then(|s| s.parse().ok())
        {
            d.divergence_high_feeling = v;
        }
        if let Some(v) = map.get("divergence_low_tech").and_then(|s| s.parse().ok()) {
            d.divergence_low_tech = v;
        }
        if let Some(v) = map
            .get("divergence_low_feeling")
            .and_then(|s| s.parse().ok())
        {
            d.divergence_low_feeling = v;
        }
        if let Some(v) = map.get("divergence_high_tech").and_then(|s| s.parse().ok()) {
            d.divergence_high_tech = v;
        }
        if let Some(v) = map.get("role_senior_min_tech").and_then(|s| s.parse().ok()) {
            d.role_senior_min_tech = v;
        }
        if let Some(v) = map
            .get("role_senior_min_ceiling")
            .and_then(|s| s.parse().ok())
        {
            d.role_senior_min_ceiling = v;
        }
        if let Some(v) = map.get("role_lead_min_tech").and_then(|s| s.parse().ok()) {
            d.role_lead_min_tech = v;
        }
        if let Some(v) = map
            .get("role_lead_min_leadership")
            .and_then(|s| s.parse().ok())
        {
            d.role_lead_min_leadership = v;
        }
        if let Some(v) = map
            .get("role_architect_min_sysdesign")
            .and_then(|s| s.parse().ok())
        {
            d.role_architect_min_sysdesign = v;
        }
        d
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredAnswerInput {
    pub question_id: String,
    pub question_en: String,
    pub question_ar: String,
    pub topic_slug: String,
    pub topic_name_en: String,
    pub topic_name_ar: String,
    pub subtopic_slug: String,
    pub level: i32,
    pub outcome: String,
    pub score: i32,
    pub practical_rating: Option<i32>,
    pub problem_solving_rating: Option<i32>,
    pub depth_rating: Option<i32>,
    pub communication_rating: Option<i32>,
    pub memorization_flag: String, // none | suspected | confirmed
    pub twist_asked: bool,
    pub twist_passed: Option<bool>,
    #[serde(default)]
    pub hit_kps: Vec<String>,
    pub missed_kps: Vec<String>,
    pub notes: String,
    #[serde(default)]
    pub evidence_quote: String,
    #[serde(default)]
    pub misconception: String,
    #[serde(default)]
    pub next_validation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicScoreSummary {
    pub topic_slug: String,
    pub topic_name_en: String,
    pub topic_name_ar: String,
    pub weight: f64,
    pub answer_count: usize,
    pub not_demonstrated_count: usize,
    pub mean_score: Option<f64>,
    pub ceiling_level: i32,
    pub confidence: String, // high | medium | low
    pub confidence_reason_en: String,
    pub confidence_reason_ar: String,
    pub memorization_flags: usize,
    pub subtopic_scores: BTreeMap<String, f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvidenceItem {
    pub question_id: String,
    pub topic_slug: String,
    pub level: i32,
    pub score: i32,
    pub outcome: String,
    pub summary_en: String,
    pub summary_ar: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssessmentReadiness {
    /// "Insufficient Evidence" | "Partially Assessed" | "Sufficient Evidence"
    pub status: String,
    pub status_ar: String,
    pub required_competencies_count: usize,
    pub assessed_competencies_count: usize,
    /// None when status == "Insufficient Evidence" (never manufacture a percentage when insufficient)
    pub coverage_pct: Option<i32>,
    /// None when status == "Insufficient Evidence"
    pub evidence_completeness_pct: Option<i32>,
    pub overall_confidence: String, // high | medium | low
    pub unresolved_critical_gaps: Vec<String>,
    pub reasons_en: Vec<String>,
    pub reasons_ar: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionScoreReport {
    pub technical_overall: Option<f64>,
    pub business_understanding: Option<f64>,
    pub business_confidence: String,
    pub system_design: Option<f64>,
    pub leadership: Option<f64>,
    pub problem_solving: Option<f64>,
    pub practical_understanding: Option<f64>,
    pub depth_of_knowledge: Option<f64>,
    /// Strictly isolated from technical_overall!
    pub communication_separate: Option<f64>,
    /// Strictly isolated from technical_overall!
    pub feeling_score: Option<i32>,
    pub feeling_divergence_notice_en: Option<String>,
    pub feeling_divergence_notice_ar: Option<String>,
    pub recommended_role_level: String,
    pub recommended_role_evidence_en: String,
    pub recommended_role_evidence_ar: String,
    pub recommendation_alignment_notice_en: Option<String>,
    pub recommendation_alignment_notice_ar: Option<String>,
    /// Explainable evidence-sufficiency indicator — strictly separate from technical score,
    /// recommended role level, and human hiring decision.
    pub assessment_readiness: AssessmentReadiness,
    pub topic_summaries: Vec<TopicScoreSummary>,
    pub strong_areas: Vec<EvidenceItem>,
    pub weak_areas: Vec<EvidenceItem>,
    pub knowledge_gaps: Vec<EvidenceItem>,
    pub memorized_suspects: Vec<EvidenceItem>,
    pub needs_further_verification: Vec<String>,
}

pub fn score_label_en(score: i32) -> &'static str {
    match score {
        1 => "1 - Poor",
        2 => "2 - Weak (Memorized definitions, cannot apply)",
        3 => "3 - Basic",
        4 => "4 - Good",
        5 => "5 - Strong",
        6 => "6 - Expert",
        _ => "Unrated",
    }
}

pub fn score_label_ar(score: i32) -> &'static str {
    match score {
        1 => "1 - ضعيف جداً (Poor)",
        2 => "2 - ضعيف / حفظ نظري بدون تطبيق (Weak / Memorized)",
        3 => "3 - أساسي (Basic)",
        4 => "4 - جيد (Good)",
        5 => "5 - قوي (Strong)",
        6 => "6 - خبير (Expert)",
        _ => "غير مقيّم",
    }
}

#[allow(clippy::too_many_arguments)]
pub fn compute_session_scores(
    answers: &[ScoredAnswerInput],
    topic_weights: &BTreeMap<String, (String, String, f64)>, // slug -> (name_en, name_ar, weight)
    business_module_score: Option<(f64, String)>,
    sysdesign_module_score: Option<f64>,
    leadership_module_score: Option<f64>,
    feeling_score: Option<i32>,
    final_recommendation: &str,
    thresholds: &ScoringThresholds,
) -> SessionScoreReport {
    let mut topic_summaries = Vec::new();
    let mut weighted_sum = 0.0;
    let mut weight_total = 0.0;

    // Group answers by topic_slug
    let mut grouped: BTreeMap<String, Vec<&ScoredAnswerInput>> = BTreeMap::new();
    for a in answers {
        grouped.entry(a.topic_slug.clone()).or_default().push(a);
    }

    for (slug, (name_en, name_ar, weight)) in topic_weights {
        let list = grouped.remove(slug).unwrap_or_default();
        let summary = summarize_topic(slug, name_en, name_ar, *weight, &list, thresholds);
        if !matches!(slug.as_str(), "business-domain" | "leadership") {
            if let Some(mean) = summary.mean_score {
                if *weight > 0.0 {
                    weighted_sum += mean * (*weight);
                    weight_total += *weight;
                }
            }
        }
        topic_summaries.push(summary);
    }

    // Include any ad-hoc topics asked outside initial weights
    for (slug, list) in grouped {
        let first = list[0];
        let summary = summarize_topic(
            &slug,
            &first.topic_name_en,
            &first.topic_name_ar,
            1.0,
            &list,
            thresholds,
        );
        if !matches!(slug.as_str(), "business-domain" | "leadership") {
            if let Some(mean) = summary.mean_score {
                weighted_sum += mean;
                weight_total += 1.0;
            }
        }
        topic_summaries.push(summary);
    }

    let technical_overall = if weight_total > 0.0 {
        Some(round2(weighted_sum / weight_total))
    } else {
        None
    };

    // Dimension averages across all demonstrated answers
    let demonstrated: Vec<&ScoredAnswerInput> = answers
        .iter()
        .filter(|a| !a.outcome.eq_ignore_ascii_case("NO_ANSWER"))
        .collect();

    let problem_solving = mean_opt(demonstrated.iter().filter_map(|a| a.problem_solving_rating));
    let practical_understanding = mean_opt(demonstrated.iter().filter_map(|a| a.practical_rating));
    let depth_of_knowledge = mean_opt(demonstrated.iter().filter_map(|a| a.depth_rating));
    // Strictly separate Communication score!
    let communication_separate =
        mean_opt(demonstrated.iter().filter_map(|a| a.communication_rating));

    // Combine module scores or topic scores for Business, System Design, Leadership
    let (business_understanding, business_confidence) =
        if let Some((bs, bc)) = business_module_score {
            (Some(round2(bs)), bc)
        } else if let Some(ts) = topic_summaries
            .iter()
            .find(|t| t.topic_slug == "business-domain")
        {
            (ts.mean_score, ts.confidence.clone())
        } else {
            (None, "low".into())
        };

    let system_design = match (
        sysdesign_module_score,
        topic_summaries
            .iter()
            .find(|t| t.topic_slug == "system-design")
            .and_then(|t| t.mean_score),
    ) {
        (Some(a), Some(b)) => Some(round2((a + b) / 2.0)),
        (Some(a), None) => Some(round2(a)),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };

    let leadership = match (
        leadership_module_score,
        topic_summaries
            .iter()
            .find(|t| t.topic_slug == "leadership")
            .and_then(|t| t.mean_score),
    ) {
        (Some(a), Some(b)) => Some(round2((a + b) / 2.0)),
        (Some(a), None) => Some(round2(a)),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };

    // Feeling divergence check (neutral notice, never alters math)
    let mut div_en = None;
    let mut div_ar = None;
    if let (Some(feel), Some(tech)) = (feeling_score, technical_overall) {
        if feel >= thresholds.divergence_high_feeling && tech < thresholds.divergence_low_tech {
            div_en = Some(format!(
                "Review the evidence: Interviewer Feeling Score is high ({feel}/10) while Technical Score is {:.2}/6.0. Ensure fluency or confidence is not masking technical gaps.",
                tech
            ));
            div_ar = Some(format!(
                "راجع الأدلة المسجلة: انطباع المحاور مرتفع ({feel}/10) بينما الدرجة التقنية ({:.2}/6.0). تأكد أن طلاقة التحدث لا تغطي على فجوات تقنية.",
                tech
            ));
        } else if feel <= thresholds.divergence_low_feeling
            && tech > thresholds.divergence_high_tech
        {
            div_en = Some(format!(
                "Review the evidence: Interviewer Feeling Score is low ({feel}/10) while Technical Score is strong ({:.2}/6.0). Check whether nervousness affected impression despite solid answers.",
                tech
            ));
            div_ar = Some(format!(
                "راجع الأدلة المسجلة: انطباع المحاور منخفض ({feel}/10) بينما الدرجة التقنية قوية ({:.2}/6.0). تحقق مما إذا كان التوتر قد أثر على الانطباع رغم صحة الإجابات.",
                tech
            ));
        }
    }

    // Evidence buckets
    let mut strong_areas = Vec::new();
    let mut weak_areas = Vec::new();
    let mut knowledge_gaps = Vec::new();
    let mut memorized_suspects = Vec::new();
    let mut needs_further_verification = Vec::new();

    for a in answers {
        if a.outcome.eq_ignore_ascii_case("NO_ANSWER") {
            needs_further_verification.push(format!(
                "[{}] {} (L{}) — Not demonstrated / skipped",
                a.question_id, a.topic_slug, a.level
            ));
            continue;
        }
        if a.score >= 5
            || a.outcome.eq_ignore_ascii_case("EXCEPTIONAL")
            || a.outcome.eq_ignore_ascii_case("STRONG")
        {
            strong_areas.push(EvidenceItem {
                question_id: a.question_id.clone(),
                topic_slug: a.topic_slug.clone(),
                level: a.level,
                score: a.score,
                outcome: a.outcome.clone(),
                summary_en: format!(
                    "Demonstrated strong mastery at L{} ({})",
                    a.level, a.question_en
                ),
                summary_ar: format!(
                    "أظهر فهماً عميقاً عند المستوى L{} ({})",
                    a.level, a.question_ar
                ),
                notes: a.notes.clone(),
            });
        }
        if a.score <= 2 {
            weak_areas.push(EvidenceItem {
                question_id: a.question_id.clone(),
                topic_slug: a.topic_slug.clone(),
                level: a.level,
                score: a.score,
                outcome: a.outcome.clone(),
                summary_en: format!("Struggled at L{} ({})", a.level, a.question_en),
                summary_ar: format!("تعثر عند المستوى L{} ({})", a.level, a.question_ar),
                notes: a.notes.clone(),
            });
        }
        if !a.missed_kps.is_empty() || a.outcome.eq_ignore_ascii_case("INCORRECT") {
            let missed_str = if a.missed_kps.is_empty() {
                "core mechanism".to_string()
            } else {
                a.missed_kps.join(", ")
            };
            knowledge_gaps.push(EvidenceItem {
                question_id: a.question_id.clone(),
                topic_slug: a.topic_slug.clone(),
                level: a.level,
                score: a.score,
                outcome: a.outcome.clone(),
                summary_en: format!(
                    "Missed knowledge points [{}] on {}",
                    missed_str, a.question_id
                ),
                summary_ar: format!(
                    "فجوة معرفية في النقاط [{}] في السؤال {}",
                    missed_str, a.question_id
                ),
                notes: a.notes.clone(),
            });
        }
        if a.memorization_flag != "none"
            || a.outcome.eq_ignore_ascii_case("MEMORIZED")
            || (a.twist_asked && a.twist_passed == Some(false))
        {
            let twist_note = if a.twist_asked && a.twist_passed == Some(false) {
                "Failed twist probe"
            } else {
                "Flagged memorization pattern"
            };
            memorized_suspects.push(EvidenceItem {
                question_id: a.question_id.clone(),
                topic_slug: a.topic_slug.clone(),
                level: a.level,
                score: a.score,
                outcome: a.outcome.clone(),
                summary_en: format!(
                    "{} ({}) — {}",
                    twist_note, a.memorization_flag, a.question_en
                ),
                summary_ar: format!(
                    "اشتباه حفظ نظري ({}) — {}",
                    a.memorization_flag, a.question_ar
                ),
                notes: a.notes.clone(),
            });
        }
    }

    for ts in &topic_summaries {
        if ts.answer_count > 0 && ts.confidence == "low" {
            needs_further_verification.push(format!(
                "Topic '{}' has LOW confidence ({})",
                ts.topic_name_en, ts.confidence_reason_en
            ));
        }
    }

    let (rec_role, rec_ev_en, rec_ev_ar) = recommend_role_level(
        technical_overall,
        system_design,
        leadership,
        &topic_summaries,
        thresholds,
    );

    let (align_en, align_ar) =
        check_recommendation_alignment(final_recommendation, technical_overall);

    let assessment_readiness =
        compute_assessment_readiness(answers, &topic_summaries, &memorized_suspects);

    SessionScoreReport {
        technical_overall,
        business_understanding,
        business_confidence,
        system_design,
        leadership,
        problem_solving,
        practical_understanding,
        depth_of_knowledge,
        communication_separate,
        feeling_score,
        feeling_divergence_notice_en: div_en,
        feeling_divergence_notice_ar: div_ar,
        recommended_role_level: rec_role,
        recommended_role_evidence_en: rec_ev_en,
        recommended_role_evidence_ar: rec_ev_ar,
        recommendation_alignment_notice_en: align_en,
        recommendation_alignment_notice_ar: align_ar,
        assessment_readiness,
        topic_summaries,
        strong_areas,
        weak_areas,
        knowledge_gaps,
        memorized_suspects,
        needs_further_verification,
    }
}

pub fn compute_assessment_readiness(
    answers: &[ScoredAnswerInput],
    topic_summaries: &[TopicScoreSummary],
    memorized_suspects: &[EvidenceItem],
) -> AssessmentReadiness {
    let required_topics: Vec<&TopicScoreSummary> =
        topic_summaries.iter().filter(|t| t.weight > 0.0).collect();
    let required_count = required_topics.len();
    let assessed_topics: Vec<&TopicScoreSummary> = required_topics
        .iter()
        .copied()
        .filter(|t| t.answer_count > 0)
        .collect();
    let assessed_count = assessed_topics.len();

    let demonstrated: Vec<&ScoredAnswerInput> = answers
        .iter()
        .filter(|a| !a.outcome.eq_ignore_ascii_case("NO_ANSWER"))
        .collect();
    let documented_count = demonstrated
        .iter()
        .filter(|a| {
            !a.notes.trim().is_empty()
                || !a.evidence_quote.trim().is_empty()
                || !a.hit_kps.is_empty()
                || !a.missed_kps.is_empty()
        })
        .count();

    let low_conf_topics: Vec<&TopicScoreSummary> = assessed_topics
        .iter()
        .copied()
        .filter(|t| t.confidence == "low")
        .collect();
    let high_conf_count = assessed_topics
        .iter()
        .filter(|t| t.confidence == "high")
        .count();

    let overall_confidence = if assessed_count == 0 || !low_conf_topics.is_empty() {
        "low".to_string()
    } else if high_conf_count == assessed_count && assessed_count > 0 {
        "high".to_string()
    } else {
        "medium".to_string()
    };

    let mut unresolved_critical_gaps: Vec<String> = Vec::new();
    for t in &required_topics {
        if t.answer_count == 0 {
            unresolved_critical_gaps.push(format!(
                "Required competency '{}' has not been assessed yet.",
                t.topic_name_en
            ));
        }
    }
    for m in memorized_suspects {
        unresolved_critical_gaps.push(format!(
            "Unresolved memorization/twist flag on [{}] ({}).",
            m.question_id, m.topic_slug
        ));
    }
    for a in answers {
        if a.outcome.eq_ignore_ascii_case("NO_ANSWER") {
            unresolved_critical_gaps.push(format!(
                "Question [{}] ({}) was skipped / not demonstrated.",
                a.question_id, a.topic_slug
            ));
        }
    }

    let raw_coverage_pct = if required_count > 0 {
        ((assessed_count as f64 / required_count as f64) * 100.0).round() as i32
    } else {
        0
    };
    let raw_completeness_pct = if !demonstrated.is_empty() {
        ((documented_count as f64 / demonstrated.len() as f64) * 100.0).round() as i32
    } else {
        0
    };

    let is_insufficient = demonstrated.len() < 2
        || assessed_count == 0
        || (required_count >= 2 && assessed_count * 2 < required_count);

    let is_sufficient = !is_insufficient
        && required_count > 0
        && assessed_count == required_count
        && low_conf_topics.is_empty()
        && memorized_suspects.is_empty()
        && raw_completeness_pct >= 60;

    let (status, status_ar, coverage_pct, evidence_completeness_pct) = if is_insufficient {
        (
            "Insufficient Evidence".to_string(),
            "أدلة غير كافية (Insufficient Evidence)".to_string(),
            None, // Never manufacture a percentage when evidence is insufficient
            None,
        )
    } else if is_sufficient {
        (
            "Sufficient Evidence".to_string(),
            "أدلة كافية للتقييم (Sufficient Evidence)".to_string(),
            Some(raw_coverage_pct),
            Some(raw_completeness_pct),
        )
    } else {
        (
            "Partially Assessed".to_string(),
            "تقييم جزئي (Partially Assessed)".to_string(),
            Some(raw_coverage_pct),
            Some(raw_completeness_pct),
        )
    };

    let mut reasons_en: Vec<String> = Vec::new();
    let mut reasons_ar: Vec<String> = Vec::new();

    if demonstrated.len() < 2 {
        reasons_en.push(format!(
            "Only {} demonstrated answer(s) recorded (minimum 2 required for baseline evidence).",
            demonstrated.len()
        ));
        reasons_ar.push(format!(
            "تم تسجيل {} إجابة مثبتة فقط (الحد الأدنى إجابتان لتكوين أساس أدلة).",
            demonstrated.len()
        ));
    }

    reasons_en.push(format!(
        "Competency coverage: {assessed_count} of {required_count} planned competencies assessed."
    ));
    reasons_ar.push(format!(
        "تغطية الكفاءات: تم تقييم {assessed_count} من أصل {required_count} كفاءة مخططة."
    ));

    if !demonstrated.is_empty() {
        reasons_en.push(format!(
            "Evidence completeness: {documented_count} of {} scored answer(s) include recorded notes, quotes, or knowledge-point evidence.",
            demonstrated.len()
        ));
        reasons_ar.push(format!(
            "اكتمال الأدلة: {documented_count} من أصل {} إجابة مقيّمة تحتوي على ملاحظات أو اقتباسات أو نقاط معرفة مسجلة.",
            demonstrated.len()
        ));
    }

    if !low_conf_topics.is_empty() {
        let names: Vec<&str> = low_conf_topics
            .iter()
            .map(|t| t.topic_name_en.as_str())
            .collect();
        reasons_en.push(format!(
            "Low confidence in {} topic(s): {}.",
            low_conf_topics.len(),
            names.join(", ")
        ));
        reasons_ar.push(format!(
            "ثقة منخفضة في {} موضوع(ات): {}.",
            low_conf_topics.len(),
            names.join("، ")
        ));
    }

    if !memorized_suspects.is_empty() {
        reasons_en.push(format!(
            "{} unresolved memorization or failed-twist flag(s) require follow-up validation.",
            memorized_suspects.len()
        ));
        reasons_ar.push(format!(
            "يوجد {} مؤشر حفظ نظري أو فشل في سؤال Twist يتطلب تحققاً إضافياً.",
            memorized_suspects.len()
        ));
    }

    if is_sufficient {
        reasons_en.push(
            "All planned competencies were assessed with medium/high confidence and documented evidence. This measures evidence sufficiency only — not hiring probability.".into()
        );
        reasons_ar.push(
            "تم تقييم جميع الكفاءات المخططة بثقة متوسطة/عالية وأدلة موثقة. يقيس هذا المؤشر كفاية الأدلة فقط وليس احتمالية التوظيف.".into()
        );
    }

    AssessmentReadiness {
        status,
        status_ar,
        required_competencies_count: required_count,
        assessed_competencies_count: assessed_count,
        coverage_pct,
        evidence_completeness_pct,
        overall_confidence,
        unresolved_critical_gaps,
        reasons_en,
        reasons_ar,
    }
}

fn summarize_topic(
    slug: &str,
    name_en: &str,
    name_ar: &str,
    weight: f64,
    list: &[&ScoredAnswerInput],
    thresholds: &ScoringThresholds,
) -> TopicScoreSummary {
    let mut not_demo = 0usize;
    let mut scores = Vec::new();
    let mut levels = HashSet::new();
    let mut ceiling = 0i32;
    let mut memo_flags = 0usize;
    let mut sub_buckets: BTreeMap<String, Vec<i32>> = BTreeMap::new();

    for a in list {
        if a.outcome.eq_ignore_ascii_case("NO_ANSWER") {
            not_demo += 1;
            continue;
        }
        scores.push(a.score);
        levels.insert(a.level);
        if a.score >= 4 {
            ceiling = ceiling.max(a.level);
        }
        if a.memorization_flag != "none" || a.outcome.eq_ignore_ascii_case("MEMORIZED") {
            memo_flags += 1;
        }
        sub_buckets
            .entry(a.subtopic_slug.clone())
            .or_default()
            .push(a.score);
    }

    let n = scores.len();
    let mean_score = if n > 0 {
        let sum: i32 = scores.iter().sum();
        Some(round2(sum as f64 / n as f64))
    } else {
        None
    };

    let spread = if n > 0 {
        scores.iter().max().copied().unwrap_or(0) - scores.iter().min().copied().unwrap_or(0)
    } else {
        0
    };

    let (confidence, reason_en, reason_ar) = if n <= thresholds.confidence_low_max_answers {
        (
            "low".to_string(),
            format!("Only {n} scored answer(s) recorded"),
            format!("عدد الإجابات المقيّمة قليل ({n} فقط)"),
        )
    } else if memo_flags > 0 {
        (
            "low".to_string(),
            format!("{memo_flags} unresolved memorization flag(s) in this topic"),
            format!("يوجد {memo_flags} مؤشر حفظ نظري غير محسوم في هذا الموضوع"),
        )
    } else if n >= thresholds.confidence_high_min_answers
        && levels.len() >= thresholds.confidence_high_min_levels
        && spread <= thresholds.confidence_high_max_spread
    {
        (
            "high".to_string(),
            format!(
                "{n} consistent answers across {} levels (spread {spread})",
                levels.len()
            ),
            format!(
                "{n} إجابات متسقة عبر {} مستويات (المدى {spread})",
                levels.len()
            ),
        )
    } else {
        (
            "medium".to_string(),
            format!(
                "{n} answers across {} level(s), score spread {spread}",
                levels.len()
            ),
            format!(
                "{n} إجابات عبر {} مستوى، مدى الدرجات {spread}",
                levels.len()
            ),
        )
    };

    let subtopic_scores = sub_buckets
        .into_iter()
        .map(|(k, vals)| {
            let s: i32 = vals.iter().sum();
            (k, round2(s as f64 / vals.len() as f64))
        })
        .collect();

    TopicScoreSummary {
        topic_slug: slug.to_string(),
        topic_name_en: name_en.to_string(),
        topic_name_ar: name_ar.to_string(),
        weight,
        answer_count: n,
        not_demonstrated_count: not_demo,
        mean_score,
        ceiling_level: ceiling,
        confidence,
        confidence_reason_en: reason_en,
        confidence_reason_ar: reason_ar,
        memorization_flags: memo_flags,
        subtopic_scores,
    }
}

fn recommend_role_level(
    tech: Option<f64>,
    sysdesign: Option<f64>,
    leadership: Option<f64>,
    topics: &[TopicScoreSummary],
    th: &ScoringThresholds,
) -> (String, String, String) {
    let Some(t) = tech else {
        return (
            "Insufficient Evidence".into(),
            "No technical answers have been scored yet.".into(),
            "لم يتم تقييم إجابات تقنية كافية بعد.".into(),
        );
    };

    let max_core_ceiling = topics
        .iter()
        .filter(|x| {
            matches!(
                x.topic_slug.as_str(),
                "java-core" | "spring" | "databases" | "microservices"
            )
        })
        .map(|x| x.ceiling_level)
        .max()
        .filter(|&c| c > 0)
        .unwrap_or_else(|| topics.iter().map(|x| x.ceiling_level).max().unwrap_or(0));

    let sd = sysdesign.unwrap_or(0.0);
    let lead = leadership.unwrap_or(0.0);

    if t >= 4.6 && sd >= th.role_architect_min_sysdesign && max_core_ceiling >= 4 {
        (
            "Software Architect".into(),
            format!(
                "Technical {:.2}/6, System Design {:.2}/6, and core ceiling L{} meet Architect bar.",
                t, sd, max_core_ceiling
            ),
            format!(
                "المعدل التقني {:.2}/6 وتصميم الأنظمة {:.2}/6 وسقف المواضيع L{} يحقق مستوى Architect.",
                t, sd, max_core_ceiling
            ),
        )
    } else if t >= th.role_lead_min_tech
        && lead >= th.role_lead_min_leadership
        && sd >= 4.0
        && max_core_ceiling >= 4
    {
        (
            "Technical Lead".into(),
            format!(
                "Technical {:.2}/6, Leadership {:.2}/6, System Design {:.2}/6, core ceiling L{}.",
                t, lead, sd, max_core_ceiling
            ),
            format!(
                "المعدل التقني {:.2}/6 والقيادة {:.2}/6 وتصميم الأنظمة {:.2}/6 وسقف L{}.",
                t, lead, sd, max_core_ceiling
            ),
        )
    } else if t >= th.role_senior_min_tech && max_core_ceiling >= th.role_senior_min_ceiling {
        (
            "Senior Java Backend Developer".into(),
            format!(
                "Technical {:.2}/6 with demonstrated L{} ceiling on core Java/backend topics.",
                t, max_core_ceiling
            ),
            format!(
                "المعدل التقني {:.2}/6 مع إثبات سقف مستوى L{} في مواضيع Backend الأساسية.",
                t, max_core_ceiling
            ),
        )
    } else if t >= 2.8 && max_core_ceiling >= 2 {
        (
            "Java Backend Developer (Mid-Level)".into(),
            format!(
                "Technical {:.2}/6 and ceiling L{} align with practical Mid-Level Backend role.",
                t, max_core_ceiling
            ),
            format!(
                "المعدل التقني {:.2}/6 وسقف المستوى L{} يتوافق مع مطور Backend متوسط الخبرة.",
                t, max_core_ceiling
            ),
        )
    } else {
        (
            "Junior / Below Target Bar".into(),
            format!(
                "Technical {:.2}/6 and ceiling L{} indicate foundational gaps requiring mentorship.",
                t, max_core_ceiling
            ),
            format!(
                "المعدل التقني {:.2}/6 وسقف المستوى L{} يوضحان فجوات أساسية دون المستوى المستهدف.",
                t, max_core_ceiling
            ),
        )
    }
}

fn check_recommendation_alignment(
    rec: &str,
    tech: Option<f64>,
) -> (Option<String>, Option<String>) {
    let Some(t) = tech else {
        return (None, None);
    };
    let r = rec.to_uppercase();
    if (r == "STRONG_HIRE" || r == "HIRE") && t < 3.2 {
        (
            Some(format!(
                "Note: Final decision is '{}' while recorded Technical Score is {:.2}/6.0. Ensure written rationale documents the compensating evidence.",
                rec, t
            )),
            Some(format!(
                "ملاحظة محايدة: القرار النهائي '{}' بينما الدرجة التقنية المسجلة {:.2}/6.0. يُرجى التأكد من توثيق المبررات في الحيثيات.",
                rec, t
            )),
        )
    } else if r == "NO_HIRE" && t >= 4.5 {
        (
            Some(format!(
                "Note: Final decision is 'No Hire' despite a high Technical Score ({:.2}/6.0). Ensure rationale explains the non-technical or domain blocker.",
                t
            )),
            Some(format!(
                "ملاحظة محايدة: القرار النهائي 'عدم التوظيف' رغم ارتفاع الدرجة التقنية ({:.2}/6.0). يُرجى توضيح السبب في الحيثيات.",
                t
            )),
        )
    } else {
        (None, None)
    }
}

fn mean_opt<I: Iterator<Item = i32>>(iter: I) -> Option<f64> {
    let vals: Vec<i32> = iter.collect();
    if vals.is_empty() {
        None
    } else {
        let s: i32 = vals.iter().sum();
        Some(round2(s as f64 / vals.len() as f64))
    }
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}
