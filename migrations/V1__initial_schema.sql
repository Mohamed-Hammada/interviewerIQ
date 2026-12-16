-- Stage 0 Schema Draft (100% Standard SQL — Portable across SQLite & PostgreSQL)

CREATE TABLE IF NOT EXISTS interviewer (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    preferred_lang TEXT NOT NULL DEFAULT 'both',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS topic (
    id TEXT PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name_en TEXT NOT NULL,
    name_ar TEXT NOT NULL,
    category TEXT NOT NULL DEFAULT 'core',
    display_order INTEGER NOT NULL DEFAULT 0,
    is_optional INTEGER NOT NULL DEFAULT 0 CHECK (is_optional IN (0, 1))
);

CREATE TABLE IF NOT EXISTS subtopic (
    id TEXT PRIMARY KEY,
    topic_id TEXT NOT NULL REFERENCES topic(id) ON DELETE CASCADE,
    slug TEXT NOT NULL,
    name_en TEXT NOT NULL,
    name_ar TEXT NOT NULL,
    display_order INTEGER NOT NULL DEFAULT 0,
    UNIQUE(topic_id, slug)
);
CREATE INDEX IF NOT EXISTS idx_subtopic_topic ON subtopic(topic_id);

CREATE TABLE IF NOT EXISTS question (
    id TEXT PRIMARY KEY,
    topic_id TEXT NOT NULL REFERENCES topic(id),
    subtopic_id TEXT NOT NULL REFERENCES subtopic(id),
    level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 5),
    question_type TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'draft',
    needs_verification INTEGER NOT NULL DEFAULT 0 CHECK (needs_verification IN (0, 1)),
    ar_needs_review INTEGER NOT NULL DEFAULT 0 CHECK (ar_needs_review IN (0, 1)),
    source TEXT NOT NULL DEFAULT 'new',
    current_version_id TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_question_topic ON question(topic_id);
CREATE INDEX IF NOT EXISTS idx_question_subtopic ON question(subtopic_id);

CREATE TABLE IF NOT EXISTS question_version (
    id TEXT PRIMARY KEY,
    question_id TEXT NOT NULL REFERENCES question(id) ON DELETE CASCADE,
    version_num INTEGER NOT NULL,
    roles_json TEXT NOT NULL,
    strong_indicators_json TEXT NOT NULL,
    weak_indicators_json TEXT NOT NULL,
    misconceptions_json TEXT NOT NULL,
    evaluation_criteria_json TEXT NOT NULL,
    scenario_steps_json TEXT NOT NULL DEFAULT '[]',
    created_at TEXT NOT NULL,
    UNIQUE(question_id, version_num)
);
CREATE INDEX IF NOT EXISTS idx_qver_question ON question_version(question_id);

CREATE TABLE IF NOT EXISTS question_text (
    id TEXT PRIMARY KEY,
    question_version_id TEXT NOT NULL REFERENCES question_version(id) ON DELETE CASCADE,
    lang TEXT NOT NULL CHECK (lang IN ('en', 'ar')),
    question_text TEXT NOT NULL,
    scenario_text TEXT NOT NULL DEFAULT '',
    twist_probe_text TEXT NOT NULL DEFAULT '',
    hints_json TEXT NOT NULL DEFAULT '[]',
    UNIQUE(question_version_id, lang)
);
CREATE INDEX IF NOT EXISTS idx_qtext_ver ON question_text(question_version_id);

CREATE TABLE IF NOT EXISTS knowledge_point (
    id TEXT PRIMARY KEY,
    question_version_id TEXT NOT NULL REFERENCES question_version(id) ON DELETE CASCADE,
    kp_code TEXT NOT NULL,
    description_en TEXT NOT NULL,
    description_ar TEXT NOT NULL DEFAULT '',
    display_order INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX IF NOT EXISTS idx_kp_ver ON knowledge_point(question_version_id);

CREATE TABLE IF NOT EXISTS question_link (
    id TEXT PRIMARY KEY,
    from_question_id TEXT NOT NULL REFERENCES question(id) ON DELETE CASCADE,
    to_question_id TEXT NOT NULL REFERENCES question(id) ON DELETE CASCADE,
    link_type TEXT NOT NULL,
    when_outcome TEXT NOT NULL DEFAULT '',
    probes_json TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS idx_qlink_from ON question_link(from_question_id);
CREATE INDEX IF NOT EXISTS idx_qlink_to ON question_link(to_question_id);

CREATE TABLE IF NOT EXISTS question_tag (
    id TEXT PRIMARY KEY,
    question_id TEXT NOT NULL REFERENCES question(id) ON DELETE CASCADE,
    tag TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_qtag_question ON question_tag(question_id);

CREATE TABLE IF NOT EXISTS candidate (
    id TEXT PRIMARY KEY,
    display_name TEXT NOT NULL,
    target_role TEXT NOT NULL,
    years_experience INTEGER,
    reference_code TEXT NOT NULL DEFAULT '',
    notes TEXT NOT NULL DEFAULT '',
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS interview_template (
    id TEXT PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name_en TEXT NOT NULL,
    name_ar TEXT NOT NULL,
    target_role TEXT NOT NULL,
    default_time_budget_min INTEGER NOT NULL DEFAULT 60,
    topic_weights_json TEXT NOT NULL,
    starting_levels_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS domain_template (
    id TEXT PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE,
    name_en TEXT NOT NULL,
    name_ar TEXT NOT NULL,
    default_main_entity TEXT NOT NULL,
    stages_json TEXT NOT NULL,
    extension_json TEXT NOT NULL DEFAULT '[]'
);

CREATE TABLE IF NOT EXISTS interview_session (
    id TEXT PRIMARY KEY,
    candidate_id TEXT NOT NULL REFERENCES candidate(id) ON DELETE CASCADE,
    interviewer_id TEXT NOT NULL REFERENCES interviewer(id),
    template_id TEXT REFERENCES interview_template(id),
    target_role TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'active',
    ui_lang TEXT NOT NULL DEFAULT 'both',
    time_budget_min INTEGER NOT NULL DEFAULT 60,
    elapsed_sec INTEGER NOT NULL DEFAULT 0,
    feeling_score INTEGER CHECK (feeling_score IS NULL OR (feeling_score BETWEEN 1 AND 10)),
    final_recommendation TEXT NOT NULL DEFAULT '',
    final_rationale TEXT NOT NULL DEFAULT '',
    recommended_role_level TEXT NOT NULL DEFAULT '',
    started_at TEXT NOT NULL,
    completed_at TEXT
);
CREATE INDEX IF NOT EXISTS idx_session_candidate ON interview_session(candidate_id);

CREATE TABLE IF NOT EXISTS session_topic (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES interview_session(id) ON DELETE CASCADE,
    topic_id TEXT NOT NULL REFERENCES topic(id),
    weight REAL NOT NULL DEFAULT 1.0,
    start_level INTEGER NOT NULL DEFAULT 2,
    current_level INTEGER NOT NULL DEFAULT 2,
    ceiling_level INTEGER NOT NULL DEFAULT 0,
    consecutive_failures INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'open',
    feeling_score INTEGER CHECK (feeling_score IS NULL OR (feeling_score BETWEEN 1 AND 10)),
    display_order INTEGER NOT NULL DEFAULT 0,
    UNIQUE(session_id, topic_id)
);
CREATE INDEX IF NOT EXISTS idx_stopic_session ON session_topic(session_id);

CREATE TABLE IF NOT EXISTS session_question (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES interview_session(id) ON DELETE CASCADE,
    topic_id TEXT NOT NULL REFERENCES topic(id),
    question_id TEXT REFERENCES question(id),
    question_version_id TEXT REFERENCES question_version(id),
    display_order INTEGER NOT NULL,
    origin TEXT NOT NULL DEFAULT 'suggested',
    adhoc_question_en TEXT NOT NULL DEFAULT '',
    adhoc_question_ar TEXT NOT NULL DEFAULT '',
    adhoc_level INTEGER NOT NULL DEFAULT 2,
    snapshot_json TEXT NOT NULL,
    revealed_steps INTEGER NOT NULL DEFAULT 0,
    step_notes_json TEXT NOT NULL DEFAULT '[]',
    asked_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_squestion_session ON session_question(session_id);

CREATE TABLE IF NOT EXISTS answer_evaluation (
    id TEXT PRIMARY KEY,
    session_question_id TEXT NOT NULL UNIQUE REFERENCES session_question(id) ON DELETE CASCADE,
    outcome TEXT NOT NULL,
    score INTEGER NOT NULL CHECK (score BETWEEN 1 AND 6),
    practical_rating INTEGER CHECK (practical_rating IS NULL OR (practical_rating BETWEEN 1 AND 6)),
    problem_solving_rating INTEGER CHECK (problem_solving_rating IS NULL OR (problem_solving_rating BETWEEN 1 AND 6)),
    depth_rating INTEGER CHECK (depth_rating IS NULL OR (depth_rating BETWEEN 1 AND 6)),
    communication_rating INTEGER CHECK (communication_rating IS NULL OR (communication_rating BETWEEN 1 AND 6)),
    memorization_flag TEXT NOT NULL DEFAULT 'none',
    twist_asked INTEGER NOT NULL DEFAULT 0 CHECK (twist_asked IN (0, 1)),
    twist_passed INTEGER CHECK (twist_passed IS NULL OR (twist_passed IN (0, 1))),
    hints_used INTEGER NOT NULL DEFAULT 0,
    time_spent_sec INTEGER NOT NULL DEFAULT 0,
    notes TEXT NOT NULL DEFAULT '',
    evaluated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS answer_knowledge_point_result (
    id TEXT PRIMARY KEY,
    answer_evaluation_id TEXT NOT NULL REFERENCES answer_evaluation(id) ON DELETE CASCADE,
    kp_code TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('hit', 'partial', 'missed'))
);
CREATE INDEX IF NOT EXISTS idx_akp_eval ON answer_knowledge_point_result(answer_evaluation_id);

CREATE TABLE IF NOT EXISTS interviewer_note (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES interview_session(id) ON DELETE CASCADE,
    topic_id TEXT REFERENCES topic(id),
    note_text TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_inote_session ON interviewer_note(session_id);

CREATE TABLE IF NOT EXISTS business_assessment (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL UNIQUE REFERENCES interview_session(id) ON DELETE CASCADE,
    domain_template_id TEXT REFERENCES domain_template(id),
    domain_slug TEXT NOT NULL,
    project_name TEXT NOT NULL,
    main_entity TEXT NOT NULL,
    candidate_role TEXT NOT NULL,
    stage_scores_json TEXT NOT NULL DEFAULT '{}',
    payment_checks_json TEXT NOT NULL DEFAULT '{}',
    overall_score REAL,
    confidence TEXT NOT NULL DEFAULT 'low',
    notes TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS system_design_assessment (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL UNIQUE REFERENCES interview_session(id) ON DELETE CASCADE,
    scenario_title TEXT NOT NULL DEFAULT '',
    rubric_scores_json TEXT NOT NULL DEFAULT '{}',
    leadership_scores_json TEXT NOT NULL DEFAULT '{}',
    system_design_score REAL,
    leadership_score REAL,
    notes TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS score_snapshot (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES interview_session(id) ON DELETE CASCADE,
    technical_score REAL,
    business_score REAL,
    system_design_score REAL,
    leadership_score REAL,
    problem_solving_score REAL,
    communication_score REAL,
    payload_json TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_snapshot_session ON score_snapshot(session_id);

CREATE TABLE IF NOT EXISTS report_export (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES interview_session(id) ON DELETE CASCADE,
    format TEXT NOT NULL,
    lang TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_export_session ON report_export(session_id);

CREATE TABLE IF NOT EXISTS app_setting (
    setting_key TEXT PRIMARY KEY,
    setting_value TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
