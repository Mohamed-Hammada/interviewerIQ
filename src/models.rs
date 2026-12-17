use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalizedPrompt {
    pub question: String,
    #[serde(default)]
    pub scenario: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocalizedText {
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub ar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LocalizedList {
    #[serde(default)]
    pub en: Vec<String>,
    #[serde(default)]
    pub ar: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgePointSpec {
    pub id: String,
    pub text: String,
    #[serde(default)]
    pub text_ar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FollowupLinkSpec {
    pub to: String,
    #[serde(default)]
    pub when: String,
    #[serde(default)]
    pub probes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct QuestionLinksSpec {
    #[serde(default)]
    pub followups: Vec<FollowupLinkSpec>,
    #[serde(default)]
    pub easier: Vec<String>,
    #[serde(default)]
    pub harder: Vec<String>,
    #[serde(default)]
    pub alternative: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioStepSpec {
    pub step: usize,
    pub title_en: String,
    pub title_ar: String,
    pub clue_en: String,
    pub clue_ar: String,
    #[serde(default)]
    pub expected_inquiry_en: String,
}

/// Canonical YAML / JSON representation of a question in the question bank.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionSpec {
    pub id: String,
    pub topic: String,
    pub subtopic: String,
    pub level: i32,
    #[serde(rename = "type")]
    pub question_type: String,
    #[serde(default = "default_roles")]
    pub roles: Vec<String>,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(default)]
    pub needs_verification: bool,
    #[serde(default)]
    pub ar_needs_review: bool,
    #[serde(default = "default_source")]
    pub source: String,
    pub en: LocalizedPrompt,
    pub ar: LocalizedPrompt,
    #[serde(default)]
    pub knowledge_points: Vec<KnowledgePointSpec>,
    #[serde(default)]
    pub strong_indicators: Vec<String>,
    #[serde(default)]
    pub weak_indicators: Vec<String>,
    #[serde(default)]
    pub misconceptions: Vec<String>,
    #[serde(default)]
    pub twist_probe: LocalizedText,
    #[serde(default)]
    pub hints: LocalizedList,
    #[serde(default)]
    pub scenario_steps: Vec<ScenarioStepSpec>,
    #[serde(default)]
    pub links: QuestionLinksSpec,
    #[serde(default)]
    pub evaluation_criteria: Vec<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub version_num: Option<i32>,
    #[serde(default = "default_global_owner")]
    pub company_id: String,
}

fn default_global_owner() -> String {
    "global".to_string()
}

fn default_roles() -> Vec<String> {
    vec![
        "backend".to_string(),
        "senior".to_string(),
        "lead".to_string(),
        "architect".to_string(),
    ]
}

fn default_status() -> String {
    "draft".to_string()
}

fn default_source() -> String {
    "new".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionBankFile {
    #[serde(default)]
    pub topic: Option<String>,
    pub questions: Vec<QuestionSpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicDto {
    pub id: String,
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    pub category: String,
    pub display_order: i32,
    pub is_optional: bool,
    pub question_count: usize,
    pub subtopics: Vec<SubtopicDto>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtopicDto {
    pub id: String,
    pub topic_id: String,
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    pub display_order: i32,
    pub question_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyDto {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub plan: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCompanyReq {
    pub name: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default = "default_plan")]
    pub plan: String,
}

fn default_plan() -> String {
    "standard".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterviewerDto {
    pub id: String,
    pub company_id: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub preferred_lang: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInterviewerReq {
    pub display_name: String,
    #[serde(default)]
    pub email: String,
    #[serde(default = "default_interviewer_role")]
    pub role: String,
}

fn default_interviewer_role() -> String {
    "interviewer".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CandidateDto {
    pub id: String,
    pub display_name: String,
    pub target_role: String,
    pub years_experience: Option<i32>,
    pub reference_code: String,
    pub notes: String,
    #[serde(default)]
    pub resume_text: String,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub position_id: Option<String>,
    pub created_at: String,
    #[serde(default)]
    pub session_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCandidateReq {
    pub display_name: String,
    pub target_role: String,
    pub years_experience: Option<i32>,
    #[serde(default)]
    pub reference_code: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub resume_text: String,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub position_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCandidateReq {
    pub display_name: String,
    pub target_role: String,
    pub years_experience: Option<i32>,
    #[serde(default)]
    pub reference_code: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub resume_text: String,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub position_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InterviewTemplateDto {
    pub id: String,
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    pub target_role: String,
    pub default_time_budget_min: i32,
    pub topic_weights: BTreeMap<String, f64>,
    pub starting_levels: BTreeMap<String, i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainStagePrompt {
    pub stage_num: usize,
    pub slug: String,
    pub title_en: String,
    pub title_ar: String,
    pub prompts_en: Vec<String>,
    pub prompts_ar: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainExtensionItem {
    pub code: String,
    pub title_en: String,
    pub title_ar: String,
    pub probe_en: String,
    pub probe_ar: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomainTemplateDto {
    pub id: String,
    pub slug: String,
    pub name_en: String,
    pub name_ar: String,
    pub default_main_entity: String,
    pub stages: Vec<DomainStagePrompt>,
    pub extensions: Vec<DomainExtensionItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StartSessionReq {
    pub candidate_id: String,
    pub target_role: String,
    #[serde(default)]
    pub template_slug: Option<String>,
    #[serde(default = "default_lang")]
    pub ui_lang: String,
    #[serde(default = "default_budget")]
    pub time_budget_min: i32,
    /// Optional explicit topic configs: slug -> (weight, start_level)
    #[serde(default)]
    pub topics: Vec<SessionTopicInit>,
    /// Optional interviewer-selected sample questions per category
    #[serde(default)]
    pub sample_question_ids: Vec<String>,
    /// theory | coding | behavioral | combined
    #[serde(default = "default_interview_mode")]
    pub interview_mode: String,
    #[serde(default)]
    pub scheduled_at: Option<String>,
    #[serde(default)]
    pub meeting_link: String,
}

fn default_interview_mode() -> String {
    "combined".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionTopicInit {
    pub topic_slug: String,
    pub weight: f64,
    pub start_level: i32,
}

fn default_lang() -> String {
    "both".to_string()
}

fn default_budget() -> i32 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KpEvaluationInput {
    pub kp_code: String,
    pub status: String, // hit | partial | missed
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvaluateAnswerReq {
    pub outcome: String, // EXCEPTIONAL | STRONG | CORRECT | PARTIAL | MEMORIZED | INCORRECT | NO_ANSWER
    pub score: i32,      // 1..=6
    pub practical_rating: Option<i32>,
    pub problem_solving_rating: Option<i32>,
    pub depth_rating: Option<i32>,
    pub communication_rating: Option<i32>,
    #[serde(default = "default_memo_flag")]
    pub memorization_flag: String, // none | suspected | confirmed
    #[serde(default)]
    pub twist_asked: bool,
    pub twist_passed: Option<bool>,
    #[serde(default)]
    pub hints_used: i32,
    #[serde(default)]
    pub time_spent_sec: i32,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub evidence_quote: String,
    #[serde(default)]
    pub misconception: String,
    #[serde(default)]
    pub next_validation: String,
    #[serde(default)]
    pub kp_results: Vec<KpEvaluationInput>,
}

fn default_memo_flag() -> String {
    "none".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AskQuestionReq {
    pub question_id: Option<String>,
    #[serde(default = "default_origin")]
    pub origin: String, // suggested | manual | adhoc
    pub topic_slug: Option<String>,
    #[serde(default)]
    pub adhoc_question_en: String,
    #[serde(default)]
    pub adhoc_question_ar: String,
    #[serde(default = "default_level")]
    pub adhoc_level: i32,
}

fn default_origin() -> String {
    "suggested".to_string()
}

fn default_level() -> i32 {
    2
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStepProgressReq {
    pub revealed_steps: i32,
    pub step_notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSessionWrapupReq {
    pub feeling_score: Option<i32>,
    #[serde(default)]
    pub final_recommendation: String,
    #[serde(default)]
    pub final_rationale: String,
    #[serde(default)]
    pub elapsed_sec: Option<i32>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateSessionTimerReq {
    pub elapsed_sec: i32,
    #[serde(default)]
    pub timer_paused: bool,
    #[serde(default)]
    pub active_sq_id: Option<String>,
    #[serde(default)]
    pub active_sq_time_spent_sec: Option<i32>,
    #[serde(default)]
    pub time_budget_min: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveBusinessAssessmentReq {
    pub domain_slug: String,
    pub project_name: String,
    pub main_entity: String,
    pub candidate_role: String,
    pub stage_scores: BTreeMap<String, i32>,
    #[serde(default)]
    pub payment_checks: BTreeMap<String, i32>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSystemDesignReq {
    pub scenario_title: String,
    pub rubric_scores: BTreeMap<String, i32>,
    pub leadership_scores: BTreeMap<String, i32>,
    #[serde(default)]
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterCompanyReq {
    pub company_name: String,
    #[serde(default = "default_plan_iam")]
    pub plan: String,
    pub admin_name: String,
    pub email: String,
    pub password: String,
}

fn default_plan_iam() -> String {
    "pro".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IamUserDto {
    pub id: String,
    pub company_id: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub is_active: bool,
    pub last_login_at: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateIamUserReq {
    pub name: String,
    pub email: String,
    pub password: String,
    #[serde(default = "default_interviewer_role_iam")]
    pub role: String,
}

fn default_interviewer_role_iam() -> String {
    "interviewer".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateIamUserReq {
    pub name: Option<String>,
    pub role: Option<String>,
    pub is_active: Option<bool>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditLogDto {
    pub id: String,
    pub company_id: String,
    pub actor_user_id: Option<String>,
    pub actor_name: String,
    pub actor_role: String,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub details: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalyzeJdReq {
    pub title: String,
    #[serde(default = "default_auto_role")]
    pub target_role: String,
    pub raw_jd_text: String,
    #[serde(default = "default_true_bp")]
    pub save: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateBlueprintReq {
    pub title: String,
    pub target_role: String,
    pub suggested_plan: crate::blueprint::SuggestedInterviewPlan,
    #[serde(default)]
    pub gaps: Option<Vec<String>>,
}

fn default_auto_role() -> String {
    "auto".to_string()
}

fn default_true_bp() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelAssignmentInput {
    pub interviewer_id: String,
    pub focus_area: String,
    #[serde(default)]
    pub topic_slugs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePanelReq {
    pub candidate_id: String,
    pub title: String,
    #[serde(default = "default_senior_role")]
    pub target_role: String,
    pub assignments: Vec<PanelAssignmentInput>,
}

fn default_senior_role() -> String {
    "senior".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubmitPanelEvalReq {
    pub score_summary: f64,
    pub recommendation: String, // STRONG_HIRE | HIRE | LEAN_HIRE | NO_HIRE
    pub rationale: String,
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClosePanelReq {
    pub final_decision: String,
    pub final_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobPositionReq {
    pub title: String,
    #[serde(default = "default_dept")]
    pub department: String,
    #[serde(default = "default_senior_role")]
    pub target_role: String,
    #[serde(default = "default_pos_status")]
    pub status: String,
    #[serde(default)]
    pub jd_text: String,
    #[serde(default)]
    pub blueprint_id: Option<String>,
}

fn default_dept() -> String {
    "Engineering".to_string()
}

fn default_pos_status() -> String {
    "open".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiFollowupReq {
    pub question_en: String,
    #[serde(default)]
    pub question_ar: String,
    #[serde(default)]
    pub candidate_answer: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default = "default_level")]
    pub level: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiEvalDraftReq {
    pub question_en: String,
    #[serde(default)]
    pub expected_answer_en: String,
    pub candidate_answer: String,
    #[serde(default)]
    pub knowledge_points: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiResumeJdReq {
    pub resume_text: String,
    pub jd_text: String,
    #[serde(default = "default_senior_role")]
    pub target_role: String,
}
