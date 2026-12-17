use crate::models::QuestionSpec;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationReport {
    pub valid: bool,
    pub question_count: usize,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
    pub duplicate_pairs: Vec<(String, String, f64)>,
}

const VALID_TYPES: &[&str] = &[
    "scenario",
    "troubleshooting",
    "code-reading",
    "trade-off",
    "failure-mode",
    "teach-back",
    "experience",
    "staged-incident",
    "design",
];

const FORBIDDEN_L2_PREFIXES_EN: &[&str] =
    &["what is ", "what are ", "define ", "list ", "name the "];

const FORBIDDEN_L2_PREFIXES_AR: &[&str] =
    &["ما هو ", "ما هي ", "عرف ", "عرّف ", "عدد ", "اذكر أنواع "];

pub fn validate_bank(
    questions: &[QuestionSpec],
    check_external_ids: Option<&HashSet<String>>,
) -> ValidationReport {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    let mut seen_ids = HashSet::new();

    for q in questions {
        let id = q.id.trim();
        if id.is_empty() {
            errors.push("Question with empty ID found".to_string());
            continue;
        }
        if !seen_ids.insert(id.to_string()) {
            errors.push(format!("[{id}] Duplicate question ID"));
        }
        if !(1..=5).contains(&q.level) {
            errors.push(format!("[{id}] Invalid level {} (must be 1..=5)", q.level));
        }
        let qtype = q.question_type.to_lowercase();
        if !VALID_TYPES.contains(&qtype.as_str()) {
            errors.push(format!(
                "[{id}] Invalid question type '{}'",
                q.question_type
            ));
        }
        if q.topic.trim().is_empty() || q.subtopic.trim().is_empty() {
            errors.push(format!("[{id}] Topic and subtopic are mandatory"));
        }

        let en_q = q.en.question.trim();
        let ar_q = q.ar.question.trim();
        if en_q.is_empty() {
            errors.push(format!("[{id}] Missing English question text"));
        }
        if ar_q.is_empty() {
            errors.push(format!("[{id}] Missing Arabic question text"));
        }

        // Arabic script check
        if !ar_q.is_empty() && !ar_q.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) {
            errors.push(format!(
                "[{id}] Arabic question text contains no Arabic characters"
            ));
        }

        if q.knowledge_points.is_empty() {
            errors.push(format!("[{id}] Must define at least one knowledge_point"));
        }
        if q.strong_indicators.is_empty() {
            errors.push(format!("[{id}] Must define at least one strong_indicator"));
        }
        if q.weak_indicators.is_empty() {
            errors.push(format!("[{id}] Must define at least one weak_indicator"));
        }
        if q.hints.en.is_empty() || q.hints.ar.is_empty() {
            warnings.push(format!(
                "[{id}] Missing bilingual interviewer coaching hints (hints.en / hints.ar)"
            ));
        }

        if q.level >= 2 {
            if q.twist_probe.en.trim().is_empty() || q.twist_probe.ar.trim().is_empty() {
                errors.push(format!(
                    "[{id}] Level {} question must include bilingual twist_probe (en & ar)",
                    q.level
                ));
            }
            let lower_en = en_q.to_lowercase();
            for prefix in FORBIDDEN_L2_PREFIXES_EN {
                if lower_en.starts_with(prefix) {
                    errors.push(format!(
                        "[{id}] Level {} question starts with definition prefix '{}'",
                        q.level, prefix
                    ));
                }
            }
            for prefix in FORBIDDEN_L2_PREFIXES_AR {
                if ar_q.starts_with(prefix) {
                    errors.push(format!(
                        "[{id}] Level {} Arabic question starts with direct definition prefix '{}'",
                        q.level, prefix
                    ));
                }
            }
        }
    }

    let mut all_known_ids = seen_ids.clone();
    if let Some(ext) = check_external_ids {
        for x in ext {
            all_known_ids.insert(x.clone());
        }
    }

    // Link resolution & harder graph build
    let mut harder_adj: HashMap<String, Vec<String>> = HashMap::new();
    let mut subtopic_levels: HashMap<(String, String), HashSet<i32>> = HashMap::new();

    for q in questions {
        subtopic_levels
            .entry((q.topic.clone(), q.subtopic.clone()))
            .or_default()
            .insert(q.level);

        for target in &q.links.easier {
            if !all_known_ids.contains(target) {
                errors.push(format!("[{}] Broken easier link to '{}'", q.id, target));
            }
        }
        for target in &q.links.harder {
            if !all_known_ids.contains(target) {
                errors.push(format!("[{}] Broken harder link to '{}'", q.id, target));
            }
            harder_adj
                .entry(q.id.clone())
                .or_default()
                .push(target.clone());
        }
        for target in &q.links.alternative {
            if !all_known_ids.contains(target) {
                errors.push(format!(
                    "[{}] Broken alternative link to '{}'",
                    q.id, target
                ));
            }
        }
        for f in &q.links.followups {
            if !all_known_ids.contains(&f.to) {
                errors.push(format!("[{}] Broken followup link to '{}'", q.id, f.to));
            }
        }
    }

    // Cycle detection on `harder` chains using 3-color DFS
    let mut color: HashMap<String, u8> = HashMap::new(); // 0=unvisited, 1=visiting, 2=visited
    for id in seen_ids.iter() {
        if color.get(id).copied().unwrap_or(0) == 0 && has_cycle_dfs(id, &harder_adj, &mut color) {
            errors.push(format!(
                "[{id}] Cycle detected in harder question link chain"
            ));
        }
    }

    // Progression warnings
    for q in questions {
        let levels = subtopic_levels.get(&(q.topic.clone(), q.subtopic.clone()));
        if q.level >= 2 && q.links.easier.is_empty() {
            let has_lower = levels
                .map(|ls| ls.iter().any(|&l| l < q.level))
                .unwrap_or(false);
            if !has_lower {
                warnings.push(format!(
                    "[{}] Level {} has no easier link and no lower-level question in subtopic '{}/{}'",
                    q.id, q.level, q.topic, q.subtopic
                ));
            }
        }
        if q.level <= 4 && q.links.harder.is_empty() {
            let has_higher = levels
                .map(|ls| ls.iter().any(|&l| l > q.level))
                .unwrap_or(false);
            if !has_higher {
                warnings.push(format!(
                    "[{}] Level {} has no harder link and no higher-level question in subtopic '{}/{}'",
                    q.id, q.level, q.topic, q.subtopic
                ));
            }
        }
    }

    let duplicate_pairs = detect_duplicates(questions, 0.72);
    for (a, b, sim) in &duplicate_pairs {
        warnings.push(format!(
            "Potential duplicate ({:.0}% similarity): {} <-> {}",
            sim * 100.0,
            a,
            b
        ));
    }

    ValidationReport {
        valid: errors.is_empty(),
        question_count: questions.len(),
        errors,
        warnings,
        duplicate_pairs,
    }
}

fn has_cycle_dfs(
    node: &str,
    adj: &HashMap<String, Vec<String>>,
    color: &mut HashMap<String, u8>,
) -> bool {
    color.insert(node.to_string(), 1);
    if let Some(neighbors) = adj.get(node) {
        for next in neighbors {
            match color.get(next).copied().unwrap_or(0) {
                1 => return true,
                0 if has_cycle_dfs(next, adj, color) => return true,
                _ => {}
            }
        }
    }
    color.insert(node.to_string(), 2);
    false
}

/// Jaccard token similarity to detect likely duplicate questions.
pub fn detect_duplicates(questions: &[QuestionSpec], threshold: f64) -> Vec<(String, String, f64)> {
    let tokenized: Vec<(&str, HashSet<String>)> = questions
        .iter()
        .map(|q| (q.id.as_str(), tokenize(&q.en.question)))
        .collect();

    let mut pairs = Vec::new();
    for i in 0..tokenized.len() {
        for j in (i + 1)..tokenized.len() {
            let (id_a, set_a) = &tokenized[i];
            let (id_b, set_b) = &tokenized[j];
            if set_a.is_empty() || set_b.is_empty() {
                continue;
            }
            let inter = set_a.intersection(set_b).count() as f64;
            let union = set_a.union(set_b).count() as f64;
            let sim = inter / union;
            if sim >= threshold {
                pairs.push((id_a.to_string(), id_b.to_string(), sim));
            }
        }
    }
    pairs
}

fn tokenize(s: &str) -> HashSet<String> {
    const STOP: &[&str] = &[
        "the", "and", "for", "that", "with", "this", "from", "your", "have", "what", "how", "why",
        "when", "would", "you", "are", "into", "inside", "does", "can",
    ];
    s.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| w.len() >= 3 && !STOP.contains(w))
        .map(|w| w.to_string())
        .collect()
}
