use crate::error::AppResult;
use crate::scoring::{score_label_ar, score_label_en, ScoredAnswerInput, SessionScoreReport};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FullReportPayload {
    pub session_id: String,
    pub company_name: String,
    pub interviewer_name: String,
    pub candidate_name: String,
    pub target_role: String,
    pub started_at: String,
    pub completed_at: Option<String>,
    pub elapsed_sec: i32,
    pub final_recommendation: String,
    pub final_rationale: String,
    pub scores: SessionScoreReport,
    pub answers: Vec<ScoredAnswerInput>,
    pub business_notes: String,
    pub sysdesign_notes: String,
}

pub fn render_markdown_report(p: &FullReportPayload, lang: &str) -> String {
    let ar = lang.eq_ignore_ascii_case("ar");
    // Prepend UTF-8 BOM so Windows editors/viewers always detect UTF-8 for Arabic text
    let mut out = String::from("\u{FEFF}");
    let fmt_opt = |v: Option<f64>| {
        v.map(|x| format!("{x:.2} / 6.00")).unwrap_or_else(|| {
            if ar {
                "غير مقيّم".into()
            } else {
                "N/A".into()
            }
        })
    };

    if ar {
        out.push_str(&format!(
            "# تقرير المقابلة التقنية — {}\n\n",
            p.candidate_name
        ));
        out.push_str(&format!(
            "- **الشركة:** `{}` | **المحاور:** `{}`\n",
            p.company_name, p.interviewer_name
        ));
        out.push_str(&format!("- **معرّف الجلسة:** `{}`\n", p.session_id));
        out.push_str(&format!("- **الدور المستهدف:** `{}`\n", p.target_role));
        out.push_str(&format!("- **تاريخ البدء:** `{}`\n", p.started_at));
        out.push_str(&format!(
            "- **المستوى الوظيفي المقترح (آلياً بالأدلة):** **{}** — {}\n",
            p.scores.recommended_role_level, p.scores.recommended_role_evidence_ar
        ));
        out.push_str(&format!(
            "- **القرار النهائي للمحاور:** **{}**\n",
            if p.final_recommendation.is_empty() {
                "قيد المراجعة"
            } else {
                &p.final_recommendation
            }
        ));
        if !p.final_rationale.is_empty() {
            out.push_str(&format!("- **حيثيات القرار:** {}\n", p.final_rationale));
        }
        let ar_r = &p.scores.assessment_readiness;
        out.push_str(&format!(
            "- **جاهزية التقييم (كفاية الأدلة — منفصلة عن الدرجة التقنية وقرار التوظيف):** **{}**\n",
            ar_r.status_ar
        ));
        if let Some(cov) = ar_r.coverage_pct {
            out.push_str(&format!(
                "  - التغطية: `{}%` ({}/{}) | اكتمال الأدلة: `{}%` | الثقة العامة: `{}`\n",
                cov,
                ar_r.assessed_competencies_count,
                ar_r.required_competencies_count,
                ar_r.evidence_completeness_pct.unwrap_or(0),
                ar_r.overall_confidence
            ));
        } else {
            out.push_str(&format!(
                "  - التغطية: **غير كافية لحساب نسبة** ({}/{}) | الثقة العامة: `{}`\n",
                ar_r.assessed_competencies_count,
                ar_r.required_competencies_count,
                ar_r.overall_confidence
            ));
        }
        for reason in &ar_r.reasons_ar {
            out.push_str(&format!("  - {}\n", reason));
        }
        out.push_str("\n## 1. ملخص الدرجات (التقنية مقابل الانطباع والتواصل المنفصل)\n\n");
        out.push_str("| المحور | الدرجة | ملاحظة |\n|---|---|---|\n");
        out.push_str(&format!(
            "| **المعدل التقني العام (Technical Overall)** | **{}** | متوسط موزون للمواضيع التقنية فقط |\n",
            fmt_opt(p.scores.technical_overall)
        ));
        out.push_str(&format!(
            "| فهم مجال العمل (Business Domain) | {} | الثقة: `{}` |\n",
            fmt_opt(p.scores.business_understanding),
            p.scores.business_confidence
        ));
        out.push_str(&format!(
            "| تصميم الأنظمة (System Design) | {} | مقياس معماري 1–6 |\n",
            fmt_opt(p.scores.system_design)
        ));
        out.push_str(&format!(
            "| القيادة التقنية (Leadership) | {} | سيناريوهات القيادة والحوادث |\n",
            fmt_opt(p.scores.leadership)
        ));
        out.push_str(&format!(
            "| حل المشكلات (Problem-Solving) | {} | عبر جميع الأسئلة |\n",
            fmt_opt(p.scores.problem_solving)
        ));
        out.push_str(&format!(
            "| التواصل (Communication — منفصل تماماً) | {} | لا يدخل أبداً في حساب الدرجة التقنية |\n",
            fmt_opt(p.scores.communication_separate)
        ));
        out.push_str(&format!(
            "| انطباع المحاور (Feeling Score — منفصل 1-10) | {} | للرصد المحايد فقط |\n\n",
            p.scores
                .feeling_score
                .map(|f| format!("{f} / 10"))
                .unwrap_or_else(|| "غير مسجل".into())
        ));

        if let Some(div) = &p.scores.feeling_divergence_notice_ar {
            out.push_str(&format!("> **تنبيه تباين الأدلة:** {div}\n\n"));
        }
        if let Some(al) = &p.scores.recommendation_alignment_notice_ar {
            out.push_str(&format!("> **ملاحظة اتساق التوصية:** {al}\n\n"));
        }

        out.push_str("## 2. تفصيل المواضيع وسقف المستوى والثقة\n\n");
        out.push_str("| الموضوع | عدد الإجابات | المعدل | السقف (Ceiling) | مستوى الثقة | سبب الثقة |\n|---|---:|---:|---:|---|---|\n");
        for t in &p.scores.topic_summaries {
            out.push_str(&format!(
                "| {} | {} | {} | L{} | `{}` | {} |\n",
                t.topic_name_ar,
                t.answer_count,
                fmt_opt(t.mean_score),
                t.ceiling_level,
                t.confidence,
                t.confidence_reason_ar
            ));
        }

        out.push_str("\n## 3. نقاط القوة المثبتة بالأدلة\n\n");
        if p.scores.strong_areas.is_empty() {
            out.push_str("- لا توجد إجابات عند مستوى Strong/Expert مسجلة بعد.\n");
        } else {
            for e in &p.scores.strong_areas {
                out.push_str(&format!(
                    "- **`{}`** ({}, `{}`, {}): {} — *ملاحظات:* {}\n",
                    e.question_id,
                    e.topic_slug,
                    e.outcome,
                    score_label_ar(e.score),
                    e.summary_ar,
                    if e.notes.is_empty() { "—" } else { &e.notes }
                ));
            }
        }

        out.push_str("\n## 4. نقاط الضعف والفجوات المعرفية\n\n");
        if p.scores.knowledge_gaps.is_empty() && p.scores.weak_areas.is_empty() {
            out.push_str("- لا توجد فجوات حرجة مسجلة.\n");
        } else {
            for e in &p.scores.knowledge_gaps {
                out.push_str(&format!(
                    "- **`{}`** (L{}, الدرجة {}): {} — *ملاحظات:* {}\n",
                    e.question_id,
                    e.level,
                    e.score,
                    e.summary_ar,
                    if e.notes.is_empty() { "—" } else { &e.notes }
                ));
            }
        }

        out.push_str("\n## 5. إجابات يُشتبه أنها محفوظة نظرياً (Memorization Alerts)\n\n");
        if p.scores.memorized_suspects.is_empty() {
            out.push_str("- لم يُسجل أي اشتباه حفظ نظري أو فشل في سؤال Twist.\n");
        } else {
            for e in &p.scores.memorized_suspects {
                out.push_str(&format!(
                    "- **`{}`** (L{}, الدرجة {}): {} — *ملاحظات:* {}\n",
                    e.question_id,
                    e.level,
                    e.score,
                    e.summary_ar,
                    if e.notes.is_empty() { "—" } else { &e.notes }
                ));
            }
        }

        out.push_str("\n## 6. سجل الأسئلة الكامل والأدلة\n\n");
        for (idx, a) in p.answers.iter().enumerate() {
            out.push_str(&format!(
                "{}. **`{}`** [{} / L{}] — النتيجة: `{}` | الدرجة: **{}** | الحفظ: `{}`\n   - السؤال: {}\n   - ملاحظات المحاور: {}\n",
                idx + 1,
                a.question_id,
                a.topic_name_ar,
                a.level,
                a.outcome,
                score_label_ar(a.score),
                a.memorization_flag,
                a.question_ar,
                if a.notes.is_empty() { "—" } else { &a.notes }
            ));
        }
    } else {
        out.push_str(&format!(
            "# Technical Interview Evidence Report — {}\n\n",
            p.candidate_name
        ));
        out.push_str(&format!(
            "- **Company:** `{}` | **Interviewer:** `{}`\n",
            p.company_name, p.interviewer_name
        ));
        out.push_str(&format!("- **Session ID:** `{}`\n", p.session_id));
        out.push_str(&format!("- **Target Role:** `{}`\n", p.target_role));
        out.push_str(&format!("- **Started At:** `{}`\n", p.started_at));
        out.push_str(&format!(
            "- **Rule-Based Recommended Level:** **{}** — {}\n",
            p.scores.recommended_role_level, p.scores.recommended_role_evidence_en
        ));
        out.push_str(&format!(
            "- **Interviewer Final Decision:** **{}**\n",
            if p.final_recommendation.is_empty() {
                "Pending"
            } else {
                &p.final_recommendation
            }
        ));
        if !p.final_rationale.is_empty() {
            out.push_str(&format!(
                "- **Decision Rationale:** {}\n",
                p.final_rationale
            ));
        }
        let r = &p.scores.assessment_readiness;
        out.push_str(&format!(
            "- **Assessment Readiness (Evidence Sufficiency — separate from Technical Score & Hiring Decision):** **{}**\n",
            r.status
        ));
        if let Some(cov) = r.coverage_pct {
            out.push_str(&format!(
                "  - Competency Coverage: `{}%` ({}/{}) | Evidence Completeness: `{}%` | Overall Confidence: `{}`\n",
                cov,
                r.assessed_competencies_count,
                r.required_competencies_count,
                r.evidence_completeness_pct.unwrap_or(0),
                r.overall_confidence
            ));
        } else {
            out.push_str(&format!(
                "  - Competency Coverage: **Not reported (Insufficient Evidence)** ({}/{}) | Overall Confidence: `{}`\n",
                r.assessed_competencies_count,
                r.required_competencies_count,
                r.overall_confidence
            ));
        }
        for reason in &r.reasons_en {
            out.push_str(&format!("  - {}\n", reason));
        }
        if !r.unresolved_critical_gaps.is_empty() {
            out.push_str("  - **Unresolved Critical Gaps:**\n");
            for g in &r.unresolved_critical_gaps {
                out.push_str(&format!("    - {}\n", g));
            }
        }

        out.push_str("\n## 1. Score Summary (Technical vs Isolated Communication & Feeling)\n\n");
        out.push_str("| Dimension | Score | Notes |\n|---|---|---|\n");
        out.push_str(&format!(
            "| **Technical Overall** | **{}** | Weighted mean across technical topics |\n",
            fmt_opt(p.scores.technical_overall)
        ));
        out.push_str(&format!(
            "| Business Understanding | {} | Confidence: `{}` |\n",
            fmt_opt(p.scores.business_understanding),
            p.scores.business_confidence
        ));
        out.push_str(&format!(
            "| System Design | {} | 9-criteria architecture rubric & design questions |\n",
            fmt_opt(p.scores.system_design)
        ));
        out.push_str(&format!(
            "| Technical Leadership | {} | Leadership & staged incident handling |\n",
            fmt_opt(p.scores.leadership)
        ));
        out.push_str(&format!(
            "| Problem-Solving | {} | Mean across rated answers |\n",
            fmt_opt(p.scores.problem_solving)
        ));
        out.push_str(&format!(
            "| Communication (Separate) | {} | Never mixed into Technical score |\n",
            fmt_opt(p.scores.communication_separate)
        ));
        out.push_str(&format!(
            "| Interviewer Feeling (1–10 Separate) | {} | Never used in any score calculation |\n\n",
            p.scores
                .feeling_score
                .map(|f| format!("{f} / 10"))
                .unwrap_or_else(|| "Not recorded".into())
        ));

        if let Some(div) = &p.scores.feeling_divergence_notice_en {
            out.push_str(&format!("> **Divergence Notice:** {div}\n\n"));
        }
        if let Some(al) = &p.scores.recommendation_alignment_notice_en {
            out.push_str(&format!("> **Alignment Note:** {al}\n\n"));
        }

        out.push_str("## 2. Topic Breakdown, Ceilings & Assessment Confidence\n\n");
        out.push_str("| Topic | Answers | Mean Score | Ceiling | Confidence | Reason |\n|---|---:|---:|---:|---|---|\n");
        for t in &p.scores.topic_summaries {
            out.push_str(&format!(
                "| {} | {} | {} | L{} | `{}` | {} |\n",
                t.topic_name_en,
                t.answer_count,
                fmt_opt(t.mean_score),
                t.ceiling_level,
                t.confidence,
                t.confidence_reason_en
            ));
        }

        out.push_str("\n## 3. Strong Areas (Evidence-Linked)\n\n");
        if p.scores.strong_areas.is_empty() {
            out.push_str("- No Strong/Expert answers recorded yet.\n");
        } else {
            for e in &p.scores.strong_areas {
                out.push_str(&format!(
                    "- **`{}`** ({}, `{}`, {}): {} — *Notes:* {}\n",
                    e.question_id,
                    e.topic_slug,
                    e.outcome,
                    score_label_en(e.score),
                    e.summary_en,
                    if e.notes.is_empty() { "—" } else { &e.notes }
                ));
            }
        }

        out.push_str("\n## 4. Weak Areas & Knowledge Gaps\n\n");
        if p.scores.knowledge_gaps.is_empty() && p.scores.weak_areas.is_empty() {
            out.push_str("- No major knowledge gaps recorded.\n");
        } else {
            for e in &p.scores.knowledge_gaps {
                out.push_str(&format!(
                    "- **`{}`** (L{}, Score {}): {} — *Notes:* {}\n",
                    e.question_id,
                    e.level,
                    e.score,
                    e.summary_en,
                    if e.notes.is_empty() { "—" } else { &e.notes }
                ));
            }
        }

        out.push_str("\n## 5. Suspected Memorized Answers & Failed Twists\n\n");
        if p.scores.memorized_suspects.is_empty() {
            out.push_str("- None flagged.\n");
        } else {
            for e in &p.scores.memorized_suspects {
                out.push_str(&format!(
                    "- **`{}`** (L{}, Score {}): {} — *Notes:* {}\n",
                    e.question_id,
                    e.level,
                    e.score,
                    e.summary_en,
                    if e.notes.is_empty() { "—" } else { &e.notes }
                ));
            }
        }

        out.push_str("\n## 6. Areas Requiring Further Verification\n\n");
        if p.scores.needs_further_verification.is_empty() {
            out.push_str("- Sufficient coverage achieved across assessed topics.\n");
        } else {
            for item in &p.scores.needs_further_verification {
                out.push_str(&format!("- {item}\n"));
            }
        }

        out.push_str("\n## 7. Complete Question & Answer Log\n\n");
        for (idx, a) in p.answers.iter().enumerate() {
            out.push_str(&format!(
                "{}. **`{}`** [{} / L{}] — Outcome: `{}` | Score: **{}** | Memorization: `{}`\n   - Prompt: {}\n   - Notes: {}\n",
                idx + 1,
                a.question_id,
                a.topic_name_en,
                a.level,
                a.outcome,
                score_label_en(a.score),
                a.memorization_flag,
                a.question_en,
                if a.notes.is_empty() { "—" } else { &a.notes }
            ));
        }
    }

    out
}

pub fn render_html_report(p: &FullReportPayload, lang: &str) -> String {
    let ar = lang.eq_ignore_ascii_case("ar");
    let dir = if ar { "rtl" } else { "ltr" };
    let lang_attr = if ar { "ar" } else { "en" };
    let fmt_opt = |v: Option<f64>| {
        v.map(|x| format!("{x:.2} / 6.00"))
            .unwrap_or_else(|| if ar { "—" } else { "N/A" }.to_string())
    };

    let mut topic_rows = String::new();
    for t in &p.scores.topic_summaries {
        topic_rows.push_str(&format!(
            "<tr><td>{}</td><td>{}</td><td><strong>{}</strong></td><td>L{}</td><td><span class='badge badge-{}'>{}</span></td><td>{}</td></tr>",
            html_esc(if ar { &t.topic_name_ar } else { &t.topic_name_en }),
            t.answer_count,
            fmt_opt(t.mean_score),
            t.ceiling_level,
            html_esc(&t.confidence),
            html_esc(&t.confidence.to_uppercase()),
            html_esc(if ar { &t.confidence_reason_ar } else { &t.confidence_reason_en })
        ));
    }

    let mut answer_rows = String::new();
    for (i, a) in p.answers.iter().enumerate() {
        answer_rows.push_str(&format!(
            "<tr><td>{}</td><td><code dir='ltr'>{}</code></td><td>{}</td><td>L{}</td><td>{}</td><td><strong>{}</strong></td><td>{}</td><td>{}</td></tr>",
            i + 1,
            html_esc(&a.question_id),
            html_esc(if ar { &a.topic_name_ar } else { &a.topic_name_en }),
            a.level,
            html_esc(&a.outcome),
            html_esc(if ar { score_label_ar(a.score) } else { score_label_en(a.score) }),
            html_esc(&a.memorization_flag),
            html_esc(&a.notes)
        ));
    }

    let notice_html = match if ar {
        &p.scores.feeling_divergence_notice_ar
    } else {
        &p.scores.feeling_divergence_notice_en
    } {
        Some(msg) => format!("<div class='notice'>{}</div>", html_esc(msg)),
        None => String::new(),
    };

    let ar_r = &p.scores.assessment_readiness;
    let r_badge_cls = match ar_r.status.as_str() {
        "Sufficient Evidence" => "badge-high",
        "Partially Assessed" => "badge-medium",
        _ => "badge-low",
    };
    let r_reasons = if ar {
        &ar_r.reasons_ar
    } else {
        &ar_r.reasons_en
    };
    let r_reasons_html: String = r_reasons
        .iter()
        .map(|x| format!("<li>{}</li>", html_esc(x)))
        .collect();
    let r_cov_text = match ar_r.coverage_pct {
        Some(pct) => format!(
            "{pct}% ({}/{}) · {}: {}%",
            ar_r.assessed_competencies_count,
            ar_r.required_competencies_count,
            if ar {
                "اكتمال الأدلة"
            } else {
                "Evidence Completeness"
            },
            ar_r.evidence_completeness_pct.unwrap_or(0)
        ),
        None => format!(
            "{} ({}/{})",
            if ar {
                "لا تُحسب نسبة عند عدم كفاية الأدلة"
            } else {
                "Percentage withheld (Insufficient Evidence)"
            },
            ar_r.assessed_competencies_count,
            ar_r.required_competencies_count
        ),
    };
    let readiness_html = format!(
        "<div class='card' style='margin:14px 0;'><div class='k'>{hdr}</div><div style='margin:6px 0;'><span class='badge {cls}'>{st}</span> &nbsp; <small>{cov}</small></div><ul style='margin:6px 0 0 18px;font-size:13px;'>{reasons}</ul></div>",
        hdr = if ar {
            "جاهزية التقييم (كفاية الأدلة — منفصلة عن الدرجة التقنية وقرار التوظيف)"
        } else {
            "Assessment Readiness (Evidence Sufficiency — separate from Technical Score & Hiring Decision)"
        },
        cls = r_badge_cls,
        st = html_esc(if ar { &ar_r.status_ar } else { &ar_r.status }),
        cov = html_esc(&r_cov_text),
        reasons = r_reasons_html
    );

    format!(
        r#"<!DOCTYPE html>
<html lang="{lang_attr}" dir="{dir}">
<head>
<meta charset="UTF-8">
<title>{title} — {cand}</title>
<style>
  body {{ font-family: 'Segoe UI', Tahoma, system-ui, sans-serif; margin: 32px auto; max-width: 1020px; color: #111827; line-height: 1.6; padding: 0 20px; }}
  h1, h2 {{ color: #0f172a; border-bottom: 2px solid #e2e8f0; padding-bottom: 6px; }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fit, minmax(210px, 1fr)); gap: 12px; margin: 18px 0; }}
  .card {{ border: 1px solid #cbd5e1; border-radius: 10px; padding: 14px; background: #f8fafc; }}
  .card .k {{ font-size: 12px; color: #475569; text-transform: uppercase; }}
  .card .v {{ font-size: 22px; font-weight: 700; color: #0f172a; margin-top: 4px; }}
  table {{ width: 100%; border-collapse: collapse; margin: 14px 0 24px; font-size: 14px; }}
  th, td {{ border: 1px solid #cbd5e1; padding: 8px 10px; text-align: start; vertical-align: top; }}
  th {{ background: #f1f5f9; }}
  code {{ direction: ltr; unicode-bidi: embed; background: #e2e8f0; padding: 2px 5px; border-radius: 4px; }}
  .notice {{ background: #fef3c7; border-inline-start: 4px solid #d97706; padding: 12px 16px; border-radius: 6px; margin: 16px 0; }}
  .badge {{ padding: 2px 8px; border-radius: 99px; font-size: 11px; font-weight: 700; }}
  .badge-high {{ background: #dcfce7; color: #166534; }}
  .badge-medium {{ background: #fef9c3; color: #854d0e; }}
  .badge-low {{ background: #fee2e2; color: #991b1b; }}
  @media print {{ body {{ margin: 0; }} .no-print {{ display: none; }} }}
</style>
</head>
<body>
  <div class="no-print" style="margin-bottom:16px;">
    <button onclick="window.print()" style="padding:8px 16px;cursor:pointer;border-radius:6px;border:1px solid #0f172a;background:#0f172a;color:#fff;">{print_btn}</button>
  </div>
  <h1>{title} — {cand}</h1>
  <p><strong>{role_lbl}:</strong> {role} &nbsp;|&nbsp; <strong>{rec_role_lbl}:</strong> {rec_role} &nbsp;|&nbsp; <strong>{dec_lbl}:</strong> {dec}</p>
  <p><strong>{rat_lbl}:</strong> {rat}</p>
  {readiness_html}
  {notice_html}
  <div class="grid">
    <div class="card"><div class="k">{tech_lbl}</div><div class="v">{tech}</div></div>
    <div class="card"><div class="k">{biz_lbl}</div><div class="v">{biz}</div></div>
    <div class="card"><div class="k">{sd_lbl}</div><div class="v">{sd}</div></div>
    <div class="card"><div class="k">{lead_lbl}</div><div class="v">{lead}</div></div>
    <div class="card"><div class="k">{comm_lbl}</div><div class="v">{comm}</div></div>
    <div class="card"><div class="k">{feel_lbl}</div><div class="v">{feel}</div></div>
  </div>
  <h2>{topics_hdr}</h2>
  <table>
    <thead><tr><th>{th_topic}</th><th>{th_cnt}</th><th>{th_mean}</th><th>{th_ceil}</th><th>{th_conf}</th><th>{th_reason}</th></tr></thead>
    <tbody>{topic_rows}</tbody>
  </table>
  <h2>{log_hdr}</h2>
  <table>
    <thead><tr><th>#</th><th>ID</th><th>{th_topic}</th><th>Lvl</th><th>Outcome</th><th>Score</th><th>Memo</th><th>Notes</th></tr></thead>
    <tbody>{answer_rows}</tbody>
  </table>
</body>
</html>"#,
        lang_attr = lang_attr,
        dir = dir,
        title = if ar {
            "تقرير المقابلة التقنية"
        } else {
            "Technical Interview Report"
        },
        cand = html_esc(&p.candidate_name),
        print_btn = if ar {
            "طباعة / حفظ كملف PDF"
        } else {
            "Print / Save as PDF"
        },
        role_lbl = if ar {
            "الدور المستهدف"
        } else {
            "Target Role"
        },
        role = html_esc(&p.target_role),
        rec_role_lbl = if ar {
            "المستوى المقترح بالأدلة"
        } else {
            "Recommended Level"
        },
        rec_role = html_esc(&p.scores.recommended_role_level),
        dec_lbl = if ar {
            "قرار المحاور"
        } else {
            "Final Decision"
        },
        dec = html_esc(if p.final_recommendation.is_empty() {
            "Pending"
        } else {
            &p.final_recommendation
        }),
        rat_lbl = if ar { "الحيثيات" } else { "Rationale" },
        rat = html_esc(if p.final_rationale.is_empty() {
            "—"
        } else {
            &p.final_rationale
        }),
        readiness_html = readiness_html,
        notice_html = notice_html,
        tech_lbl = if ar {
            "المعدل التقني العام"
        } else {
            "Technical Overall"
        },
        tech = fmt_opt(p.scores.technical_overall),
        biz_lbl = if ar {
            "فهم مجال العمل"
        } else {
            "Business Domain"
        },
        biz = fmt_opt(p.scores.business_understanding),
        sd_lbl = if ar {
            "تصميم الأنظمة"
        } else {
            "System Design"
        },
        sd = fmt_opt(p.scores.system_design),
        lead_lbl = if ar {
            "القيادة التقنية"
        } else {
            "Leadership"
        },
        lead = fmt_opt(p.scores.leadership),
        comm_lbl = if ar {
            "التواصل (منفصل)"
        } else {
            "Communication (Separate)"
        },
        comm = fmt_opt(p.scores.communication_separate),
        feel_lbl = if ar {
            "انطباع المحاور (1-10)"
        } else {
            "Feeling Score (1-10)"
        },
        feel = p
            .scores
            .feeling_score
            .map(|f| format!("{f} / 10"))
            .unwrap_or_else(|| "—".into()),
        topics_hdr = if ar {
            "تفصيل المواضيع وسقف المستوى والثقة"
        } else {
            "Topic Breakdown, Ceiling & Confidence"
        },
        th_topic = if ar { "الموضوع" } else { "Topic" },
        th_cnt = if ar { "الأسئلة" } else { "Answers" },
        th_mean = if ar { "المعدل" } else { "Mean" },
        th_ceil = if ar { "السقف" } else { "Ceiling" },
        th_conf = if ar { "الثقة" } else { "Confidence" },
        th_reason = if ar { "السبب" } else { "Reason" },
        topic_rows = topic_rows,
        log_hdr = if ar {
            "سجل الأسئلة والأدلة التفصيلي"
        } else {
            "Detailed Question & Evidence Log"
        },
        answer_rows = answer_rows,
    )
}

pub fn render_csv_report(p: &FullReportPayload) -> AppResult<String> {
    let mut wtr = csv::Writer::from_writer(vec![]);
    wtr.write_record([
        "session_id",
        "candidate",
        "question_id",
        "topic",
        "subtopic",
        "level",
        "outcome",
        "score",
        "score_label",
        "memorization_flag",
        "practical",
        "problem_solving",
        "depth",
        "communication_separate",
        "missed_kps",
        "notes",
    ])?;
    for a in &p.answers {
        wtr.write_record([
            &p.session_id,
            &p.candidate_name,
            &a.question_id,
            &a.topic_slug,
            &a.subtopic_slug,
            &a.level.to_string(),
            &a.outcome,
            &a.score.to_string(),
            score_label_en(a.score),
            &a.memorization_flag,
            &a.practical_rating
                .map(|v| v.to_string())
                .unwrap_or_default(),
            &a.problem_solving_rating
                .map(|v| v.to_string())
                .unwrap_or_default(),
            &a.depth_rating.map(|v| v.to_string()).unwrap_or_default(),
            &a.communication_rating
                .map(|v| v.to_string())
                .unwrap_or_default(),
            &a.missed_kps.join("|"),
            &a.notes,
        ])?;
    }
    let bytes = wtr
        .into_inner()
        .map_err(|e| crate::error::AppError::Validation(e.to_string()))?;
    // Prepend UTF-8 BOM so Microsoft Excel on Windows/macOS renders Arabic UTF-8 cleanly
    Ok(format!("\u{FEFF}{}", String::from_utf8_lossy(&bytes)))
}

fn html_esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
