use crate::db::{new_id, now_iso, DbPool};
use crate::engine::{
    default_starting_level, suggest_next, AdaptiveRecommendation, AdaptiveSessionState,
    AskedAnswerRecord, TopicCursorState,
};
use crate::error::{AppError, AppResult};
use crate::importer::{
    export_questions_csv, import_questions_for_company, load_questions_for_company,
    parse_questions_csv, parse_questions_json, parse_questions_yaml,
};
use crate::models::*;
use crate::report::{
    render_csv_report, render_html_report, render_markdown_report, FullReportPayload,
};
use crate::scoring::{compute_session_scores, ScoredAnswerInput, ScoringThresholds};
use crate::validator::validate_bank;
use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, post, put},
    Json, Router,
};
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;

fn ensure_session_tenant(conn: &Connection, session_id: &str, company_id: &str) -> AppResult<()> {
    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interview_session WHERE id = ?1 AND company_id = ?2",
        params![session_id, company_id],
        |r| r.get(0),
    )?;
    if exists == 0 {
        return Err(AppError::NotFound(format!(
            "Session {session_id} not found"
        )));
    }
    Ok(())
}

pub fn api_router(pool: DbPool) -> Router {
    Router::new()
        .route("/api/auth/login", post(auth_login))
        .route("/api/auth/register", post(auth_register))
        .route("/api/auth/logout", post(auth_logout))
        .route("/api/auth/me", get(auth_me))
        .route("/api/iam/roles", get(iam_roles))
        .route("/api/iam/users", get(iam_list_users).post(iam_create_user))
        .route("/api/iam/users/:id", put(iam_update_user))
        .route("/api/iam/users/:id/companies", put(iam_set_user_companies))
        .route("/api/iam/audit", get(iam_list_audit))
        .route("/api/companies", get(list_companies).post(create_company))
        .route(
            "/api/interviewers",
            get(list_interviewers).post(create_interviewer),
        )
        .route("/api/dashboard", get(get_dashboard))
        .route("/api/dashboard/analytics", get(get_dashboard_analytics))
        .route("/api/analytics/calibration", get(get_calibration_analytics))
        .route("/api/blueprints", get(list_blueprints))
        .route("/api/blueprints/analyze", post(analyze_jd_blueprint))
        .route(
            "/api/blueprints/:id",
            put(update_blueprint).delete(delete_blueprint),
        )
        .route("/api/panels", get(list_panels).post(create_panel))
        .route("/api/panels/:id", get(get_panel_detail))
        .route("/api/panels/:id/submit", post(submit_panel_evaluation))
        .route("/api/panels/:id/close", post(close_panel))
        .route("/api/positions", get(list_positions).post(create_position))
        .route(
            "/api/positions/:id",
            put(update_position).delete(delete_position),
        )
        .route("/api/candidates/compare", get(compare_candidates))
        .route("/api/ai/config", get(get_ai_config).put(update_ai_config))
        .route("/api/ai/test", post(test_ai_connection))
        .route("/api/ai/followup", post(ai_generate_followup))
        .route("/api/ai/evaluate-draft", post(ai_evaluate_answer_draft))
        .route("/api/ai/analyze-resume-jd", post(ai_analyze_resume_jd))
        .route("/api/topics", get(list_topics).post(create_topic))
        .route("/api/topics/:slug/subtopics", post(create_subtopic))
        .route("/api/templates", get(list_templates))
        .route("/api/domains", get(list_domains))
        .route("/api/questions", get(list_questions).post(upsert_question))
        .route("/api/questions/validate", get(validate_current_bank))
        .route("/api/questions/import", post(import_questions_api))
        .route("/api/questions/export", get(export_questions_api))
        .route(
            "/api/questions/:id",
            get(get_question)
                .put(update_question)
                .delete(retire_question),
        )
        .route("/api/questions/:id/review", post(mark_question_reviewed))
        .route("/api/questions/:id/customize", post(customize_question))
        .route(
            "/api/candidates",
            get(list_candidates).post(create_candidate),
        )
        .route(
            "/api/candidates/:id",
            get(get_candidate_history)
                .put(update_candidate)
                .delete(delete_candidate),
        )
        .route("/api/sessions", get(list_sessions).post(start_session))
        .route("/api/sessions/:id", get(get_session_detail))
        .route("/api/sessions/:id/ask", post(ask_session_question))
        .route(
            "/api/sessions/:id/questions/:sq_id/evaluate",
            post(evaluate_session_question),
        )
        .route(
            "/api/sessions/:id/questions/:sq_id/notes",
            put(autosave_question_notes),
        )
        .route(
            "/api/sessions/:id/questions/:sq_id/steps",
            put(update_incident_steps),
        )
        .route(
            "/api/sessions/:id/topics/:topic_slug",
            put(update_session_topic),
        )
        .route(
            "/api/sessions/:id/business",
            get(get_business_assessment).put(save_business_assessment),
        )
        .route(
            "/api/sessions/:id/sysdesign",
            get(get_sysdesign_assessment).put(save_sysdesign_assessment),
        )
        .route("/api/sessions/:id/wrapup", put(save_session_wrapup))
        .route("/api/sessions/:id/timer", put(update_session_timer))
        .route("/api/sessions/:id/report", get(get_session_report))
        .route("/api/sessions/:id/export", get(export_session_report))
        .route("/api/settings", get(get_settings).put(update_settings))
        .with_state(pool)
}

async fn auth_login(
    State(pool): State<DbPool>,
    Json(req): Json<LoginReq>,
) -> AppResult<Json<Value>> {
    let email = req.email.trim().to_lowercase();
    if email.is_empty() || req.password.is_empty() {
        return Err(AppError::Validation(
            "Email and password are required".into(),
        ));
    }
    crate::iam::check_login_rate_limit(&email)?;
    let conn = pool.conn.lock().unwrap();
    type LoginRow = (
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        String,
        i64,
    );
    let row: Option<LoginRow> = conn
        .query_row(
            "SELECT u.id, u.company_id, c.name, c.plan, u.display_name, u.email, u.role, u.password_hash, u.is_active
             FROM interviewer u
             JOIN company c ON c.id = u.company_id
             WHERE lower(u.email) = ?1",
            params![email],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                ))
            },
        )
        .ok();

    let Some((
        user_id,
        company_id,
        company_name,
        company_plan,
        name,
        stored_email,
        role,
        pw_hash,
        is_active,
    )) = row
    else {
        crate::iam::record_login_failure(&email);
        return Err(AppError::Unauthorized("Invalid email or password".into()));
    };

    if is_active == 0 {
        return Err(AppError::Forbidden(
            "This account has been disabled by your administrator".into(),
        ));
    }
    if !crate::iam::verify_password(&req.password, &pw_hash) {
        crate::iam::record_login_failure(&email);
        return Err(AppError::Unauthorized("Invalid email or password".into()));
    }
    crate::iam::clear_login_failures(&email);

    let (token, expires_at) = crate::iam::issue_session_token(&conn, &user_id, &company_id)?;
    crate::iam::record_audit(
        &conn,
        &company_id,
        Some(&user_id),
        &name,
        &role,
        "LOGIN",
        "auth_session",
        Some(&user_id),
        &format!("Signed in ({})", stored_email),
    );
    let mut allowed_companies = crate::iam::load_allowed_companies(&conn, &user_id)?;
    if allowed_companies.is_empty() {
        allowed_companies.push(crate::iam::CompanyAccessDto {
            company_id: company_id.clone(),
            company_name: company_name.clone(),
            company_plan: company_plan.clone(),
            role: role.clone(),
        });
    }
    let user = crate::iam::AuthUser {
        user_id,
        company_id,
        company_name,
        company_plan,
        name,
        email: stored_email,
        permissions: crate::iam::permissions_for_role(&role),
        role,
        allowed_companies,
    };
    Ok(Json(json!({
        "token": token,
        "expires_at": expires_at,
        "user": user
    })))
}

async fn auth_register(
    State(pool): State<DbPool>,
    Json(req): Json<RegisterCompanyReq>,
) -> AppResult<Json<Value>> {
    let company_name = req.company_name.trim().to_string();
    let admin_name = req.admin_name.trim().to_string();
    let email = req.email.trim().to_lowercase();
    if company_name.is_empty() || admin_name.is_empty() || email.is_empty() {
        return Err(AppError::Validation(
            "Company name, admin name, and email are required".into(),
        ));
    }
    if !email.contains('@') {
        return Err(AppError::Validation(
            "Please enter a valid email address".into(),
        ));
    }
    if req.password.len() < 6 {
        return Err(AppError::Validation(
            "Password must be at least 6 characters".into(),
        ));
    }

    let conn = pool.conn.lock().unwrap();
    let dup: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interviewer WHERE lower(email) = ?1",
        params![email],
        |r| r.get(0),
    )?;
    if dup > 0 {
        return Err(AppError::Validation(
            "An account with this email already exists".into(),
        ));
    }

    let company_id = new_id();
    let base_slug = sanitize_slug(&company_name);
    let slug_exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM company WHERE slug = ?1",
        params![base_slug],
        |r| r.get(0),
    )?;
    let slug = if slug_exists > 0 {
        format!("{}-{}", base_slug, &company_id[..6])
    } else {
        base_slug
    };
    let user_id = new_id();
    let now = now_iso();
    let pw_hash = crate::iam::hash_password(&req.password);

    conn.execute(
        "INSERT INTO company (id, slug, name, plan, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![company_id, slug, company_name, req.plan, now],
    )?;
    conn.execute(
        "INSERT INTO interviewer (id, company_id, display_name, email, role, preferred_lang, password_hash, is_active, created_at)
         VALUES (?1, ?2, ?3, ?4, 'admin', 'both', ?5, 1, ?6)",
        params![user_id, company_id, admin_name, email, pw_hash, now],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO user_company_access (user_id, company_id, role, created_at)
         VALUES (?1, ?2, 'admin', ?3)",
        params![user_id, company_id, now],
    )?;

    let (token, expires_at) = crate::iam::issue_session_token(&conn, &user_id, &company_id)?;
    crate::iam::record_audit(
        &conn,
        &company_id,
        Some(&user_id),
        &admin_name,
        crate::iam::ROLE_ADMIN,
        "COMPANY_REGISTERED",
        "company",
        Some(&company_id),
        &format!("Created company '{}' ({})", company_name, req.plan),
    );
    let allowed_companies = vec![crate::iam::CompanyAccessDto {
        company_id: company_id.clone(),
        company_name: company_name.clone(),
        company_plan: req.plan.clone(),
        role: crate::iam::ROLE_ADMIN.to_string(),
    }];
    let user = crate::iam::AuthUser {
        user_id,
        company_id,
        company_name,
        company_plan: req.plan,
        name: admin_name,
        email,
        role: crate::iam::ROLE_ADMIN.to_string(),
        permissions: crate::iam::permissions_for_role(crate::iam::ROLE_ADMIN),
        allowed_companies,
    };
    Ok(Json(json!({
        "token": token,
        "expires_at": expires_at,
        "user": user
    })))
}

async fn auth_logout(State(pool): State<DbPool>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    if let Some(raw_token) = crate::iam::extract_bearer_token(&headers, None) {
        if let Ok(auth) = crate::iam::authenticate(&conn, &headers, None) {
            crate::iam::record_audit(
                &conn,
                &auth.company_id,
                Some(&auth.user_id),
                &auth.name,
                &auth.role,
                "LOGOUT",
                "auth_session",
                Some(&auth.user_id),
                "Signed out",
            );
        }
        let token_hash = crate::iam::sha256_hex(&raw_token);
        conn.execute(
            "UPDATE auth_session SET revoked_at = ?2 WHERE token_hash = ?1",
            params![token_hash, now_iso()],
        )?;
    }
    Ok(Json(json!({ "ok": true })))
}

async fn auth_me(State(pool): State<DbPool>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let user = crate::iam::authenticate(&conn, &headers, None)?;
    Ok(Json(json!({ "user": user })))
}

async fn iam_roles(State(pool): State<DbPool>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let _auth = crate::iam::authenticate(&conn, &headers, None)?;
    Ok(Json(json!({
        "roles": [
            {
                "role": "admin",
                "label": "Company Admin",
                "description": "Full workspace control: IAM users & roles, settings, question bank, candidates, interviews, reports & audit log.",
                "permissions": crate::iam::permissions_for_role("admin")
            },
            {
                "role": "interviewer",
                "label": "Interviewer",
                "description": "Conduct & resume interviews, add/edit candidates & questions, view & export reports. Cannot delete records or manage IAM/settings.",
                "permissions": crate::iam::permissions_for_role("interviewer")
            },
            {
                "role": "viewer",
                "label": "Hiring Manager (Viewer)",
                "description": "Read-only access to candidates, interview history, evidence reports, exports, and question library.",
                "permissions": crate::iam::permissions_for_role("viewer")
            }
        ]
    })))
}

async fn iam_list_users(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<IamUserDto>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;
    let mut stmt = conn.prepare(
        "SELECT id, company_id, display_name, email, role, is_active, last_login_at, created_at
         FROM interviewer WHERE company_id = ?1 ORDER BY created_at ASC",
    )?;
    let list = stmt
        .query_map(params![auth.company_id], |r| {
            Ok(IamUserDto {
                id: r.get(0)?,
                company_id: r.get(1)?,
                name: r.get(2)?,
                email: r.get(3)?,
                role: r.get(4)?,
                is_active: r.get::<_, i64>(5)? != 0,
                last_login_at: r.get(6)?,
                created_at: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

async fn iam_create_user(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<CreateIamUserReq>,
) -> AppResult<Json<IamUserDto>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;

    let name = req.name.trim().to_string();
    let email = req.email.trim().to_lowercase();
    let role = req.role.trim().to_lowercase();
    if name.is_empty() || email.is_empty() || !email.contains('@') {
        return Err(AppError::Validation(
            "Valid name and email are required".into(),
        ));
    }
    if req.password.len() < 6 {
        return Err(AppError::Validation(
            "Password must be at least 6 characters".into(),
        ));
    }
    if !crate::iam::is_valid_role(&role) {
        return Err(AppError::Validation(
            "Role must be admin, interviewer, or viewer".into(),
        ));
    }
    let dup: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interviewer WHERE lower(email) = ?1",
        params![email],
        |r| r.get(0),
    )?;
    if dup > 0 {
        return Err(AppError::Validation(
            "An account with this email already exists".into(),
        ));
    }

    let id = new_id();
    let now = now_iso();
    let pw_hash = crate::iam::hash_password(&req.password);
    conn.execute(
        "INSERT INTO interviewer (id, company_id, display_name, email, role, preferred_lang, password_hash, is_active, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'both', ?6, 1, ?7)",
        params![id, auth.company_id, name, email, role, pw_hash, now],
    )?;
    conn.execute(
        "INSERT OR IGNORE INTO user_company_access (user_id, company_id, role, created_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![id, auth.company_id, role, now],
    )?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "USER_CREATED",
        "user",
        Some(&id),
        &format!("Created {} ({}) with role {}", name, email, role),
    );
    Ok(Json(IamUserDto {
        id,
        company_id: auth.company_id,
        name,
        email,
        role,
        is_active: true,
        last_login_at: None,
        created_at: now,
    }))
}

async fn iam_update_user(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(target_id): Path<String>,
    Json(req): Json<UpdateIamUserReq>,
) -> AppResult<Json<IamUserDto>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;

    let existing: Option<(String, String, String, i64, Option<String>, String)> = conn
        .query_row(
            "SELECT display_name, email, role, is_active, last_login_at, created_at
             FROM interviewer WHERE id = ?1 AND company_id = ?2",
            params![target_id, auth.company_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            },
        )
        .ok();
    let (old_name, email, old_role, old_active, last_login_at, created_at) =
        existing.ok_or_else(|| AppError::NotFound(format!("User {target_id} not found")))?;

    let new_name = req
        .name
        .as_deref()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or(old_name);
    let new_role = req
        .role
        .as_deref()
        .map(|s| s.trim().to_lowercase())
        .unwrap_or_else(|| old_role.clone());
    if !crate::iam::is_valid_role(&new_role) {
        return Err(AppError::Validation(
            "Role must be admin, interviewer, or viewer".into(),
        ));
    }
    let new_active = req.is_active.unwrap_or(old_active != 0);

    // Prevent locking out the last active company admin
    if old_role == "admin" && (new_role != "admin" || !new_active) {
        let other_admins: i64 = conn.query_row(
            "SELECT COUNT(*) FROM interviewer WHERE company_id = ?1 AND role = 'admin' AND is_active = 1 AND id != ?2",
            params![auth.company_id, target_id],
            |r| r.get(0),
        )?;
        if other_admins == 0 {
            return Err(AppError::Validation(
                "Cannot demote or disable the last active company admin".into(),
            ));
        }
    }

    conn.execute(
        "UPDATE interviewer SET display_name = ?2, role = ?3, is_active = ?4 WHERE id = ?1",
        params![
            target_id,
            new_name,
            new_role,
            if new_active { 1 } else { 0 }
        ],
    )?;
    if let Some(pw) = req.password.as_deref().filter(|s| !s.is_empty()) {
        if pw.len() < 6 {
            return Err(AppError::Validation(
                "New password must be at least 6 characters".into(),
            ));
        }
        let pw_hash = crate::iam::hash_password(pw);
        conn.execute(
            "UPDATE interviewer SET password_hash = ?2 WHERE id = ?1",
            params![target_id, pw_hash],
        )?;
    }
    if !new_active {
        conn.execute(
            "UPDATE auth_session SET revoked_at = ?2 WHERE user_id = ?1 AND revoked_at IS NULL",
            params![target_id, now_iso()],
        )?;
    }
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "USER_UPDATED",
        "user",
        Some(&target_id),
        &format!(
            "Updated {} ({}): role {} -> {}, active={}",
            new_name, email, old_role, new_role, new_active
        ),
    );
    Ok(Json(IamUserDto {
        id: target_id,
        company_id: auth.company_id,
        name: new_name,
        email,
        role: new_role,
        is_active: new_active,
        last_login_at,
        created_at,
    }))
}

async fn iam_list_audit(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<AuditLogDto>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;
    let mut stmt = conn.prepare(
        "SELECT id, company_id, actor_user_id, actor_name, actor_role, action, target_type, target_id, details, created_at
         FROM audit_log WHERE company_id = ?1 ORDER BY created_at DESC LIMIT 100",
    )?;
    let list = stmt
        .query_map(params![auth.company_id], |r| {
            Ok(AuditLogDto {
                id: r.get(0)?,
                company_id: r.get(1)?,
                actor_user_id: r.get(2)?,
                actor_name: r.get(3)?,
                actor_role: r.get(4)?,
                action: r.get(5)?,
                target_type: r.get(6)?,
                target_id: r.get(7)?,
                details: r.get(8)?,
                created_at: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

async fn list_companies(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<CompanyDto>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut list = Vec::new();
    for co in &auth.allowed_companies {
        if let Ok(dto) = conn.query_row(
            "SELECT id, slug, name, plan, created_at FROM company WHERE id = ?1",
            params![co.company_id],
            |r| {
                Ok(CompanyDto {
                    id: r.get(0)?,
                    slug: r.get(1)?,
                    name: r.get(2)?,
                    plan: r.get(3)?,
                    created_at: r.get(4)?,
                })
            },
        ) {
            list.push(dto);
        }
    }
    Ok(Json(list))
}

#[derive(Debug, Deserialize)]
struct SetUserCompaniesReq {
    company_ids: Vec<String>,
    #[serde(default = "default_member_role")]
    role: String,
}
fn default_member_role() -> String {
    "interviewer".into()
}

async fn iam_set_user_companies(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(target_id): Path<String>,
    Json(req): Json<SetUserCompaniesReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;

    let role = req.role.trim().to_lowercase();
    if !crate::iam::is_valid_role(&role) {
        return Err(AppError::Validation(
            "Role must be admin, interviewer, or viewer".into(),
        ));
    }
    let admin_company_ids: Vec<&str> = auth
        .allowed_companies
        .iter()
        .filter(|c| c.role == crate::iam::ROLE_ADMIN)
        .map(|c| c.company_id.as_str())
        .collect();
    if req.company_ids.is_empty() {
        return Err(AppError::Validation(
            "User must belong to at least one company".into(),
        ));
    }
    for cid in &req.company_ids {
        if !admin_company_ids.contains(&cid.as_str()) {
            return Err(AppError::Forbidden(format!(
                "You do not have admin access to grant company '{cid}'"
            )));
        }
    }
    let primary_company: String = conn
        .query_row(
            "SELECT company_id FROM interviewer WHERE id = ?1",
            params![target_id],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("User {target_id} not found")))?;
    if !admin_company_ids.contains(&primary_company.as_str()) {
        return Err(AppError::Forbidden(
            "Cannot modify a user outside your managed companies".into(),
        ));
    }

    // Replace memberships across admin-managed companies
    for cid in &admin_company_ids {
        conn.execute(
            "DELETE FROM user_company_access WHERE user_id = ?1 AND company_id = ?2",
            params![target_id, cid],
        )?;
    }
    let now = now_iso();
    for cid in &req.company_ids {
        conn.execute(
            "INSERT OR REPLACE INTO user_company_access (user_id, company_id, role, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![target_id, cid, role, now],
        )?;
    }
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "USER_COMPANIES_UPDATED",
        "user",
        Some(&target_id),
        &format!(
            "Granted access to {} company workspace(s) with role {}",
            req.company_ids.len(),
            role
        ),
    );
    let updated = crate::iam::load_allowed_companies(&conn, &target_id)?;
    Ok(Json(
        json!({ "user_id": target_id, "allowed_companies": updated }),
    ))
}

async fn create_company(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<CreateCompanyReq>,
) -> AppResult<Json<CompanyDto>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;
    let name = req.name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("Company name is required".into()));
    }
    let base_slug = if req.slug.trim().is_empty() {
        sanitize_slug(&name)
    } else {
        sanitize_slug(&req.slug)
    };
    let id = new_id();
    let dup_slug: i64 = conn.query_row(
        "SELECT COUNT(*) FROM company WHERE slug = ?1",
        params![base_slug],
        |r| r.get(0),
    )?;
    let slug = if dup_slug > 0 {
        format!("{}-{}", base_slug, &id[..6])
    } else {
        base_slug
    };
    let now = now_iso();
    conn.execute(
        "INSERT INTO company (id, slug, name, plan, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, slug, name, req.plan, now],
    )?;
    // Grant the creating admin immediate multi-company access to the new workspace
    conn.execute(
        "INSERT OR IGNORE INTO user_company_access (user_id, company_id, role, created_at)
         VALUES (?1, ?2, 'admin', ?3)",
        params![auth.user_id, id, now],
    )?;
    crate::iam::record_audit(
        &conn,
        &id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "COMPANY_CREATED",
        "company",
        Some(&id),
        &format!("Created company workspace '{}' ({})", name, req.plan),
    );
    Ok(Json(CompanyDto {
        id,
        slug,
        name,
        plan: req.plan,
        created_at: now,
    }))
}

#[derive(Debug, Default, Deserialize)]
struct AnalyticsQuery {
    company_id: Option<String>,
}

async fn get_dashboard_analytics(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Query(q): Query<AnalyticsQuery>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;

    let allowed_ids: Vec<String> = auth
        .allowed_companies
        .iter()
        .map(|c| c.company_id.clone())
        .collect();

    let (scope, selected_company_id, target_ids): (&str, String, Vec<String>) =
        match q.company_id.as_deref().map(|s| s.trim()) {
            Some(s) if s.eq_ignore_ascii_case("all") => {
                ("all", "all".to_string(), allowed_ids.clone())
            }
            Some(cid) if !cid.is_empty() => {
                if !allowed_ids.iter().any(|x| x == cid) {
                    return Err(AppError::Forbidden(
                        "You do not have access to this company's analytics".into(),
                    ));
                }
                ("single", cid.to_string(), vec![cid.to_string()])
            }
            _ => (
                "single",
                auth.company_id.clone(),
                vec![auth.company_id.clone()],
            ),
        };

    let placeholders = (0..target_ids.len())
        .map(|i| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(", ");
    let params_ref: Vec<&dyn rusqlite::ToSql> = target_ids
        .iter()
        .map(|s| s as &dyn rusqlite::ToSql)
        .collect();

    let total_candidates: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM candidate WHERE company_id IN ({placeholders})"),
        params_ref.as_slice(),
        |r| r.get(0),
    )?;
    let active_sessions: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM interview_session WHERE status = 'active' AND company_id IN ({placeholders})"),
        params_ref.as_slice(),
        |r| r.get(0),
    )?;
    let completed_sessions: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM interview_session WHERE status = 'completed' AND company_id IN ({placeholders})"),
        params_ref.as_slice(),
        |r| r.get(0),
    )?;
    let total_sessions = active_sessions + completed_sessions;

    let active_interviewers: i64 = conn.query_row(
        &format!(
            "SELECT COUNT(DISTINCT u.id) FROM interviewer u
             LEFT JOIN user_company_access uca ON uca.user_id = u.id
             WHERE u.is_active = 1 AND (u.company_id IN ({placeholders}) OR uca.company_id IN ({placeholders}))"
        ),
        params_ref.as_slice(),
        |r| r.get(0),
    )?;

    let total_questions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM question WHERE status != 'retired'",
        [],
        |r| r.get(0),
    )?;
    let reviewed_questions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM question WHERE status = 'reviewed'",
        [],
        |r| r.get(0),
    )?;

    let avg_technical_score: Option<f64> = conn.query_row(
        &format!(
            "SELECT ROUND(AVG(ae.score), 2)
             FROM answer_evaluation ae
             JOIN session_question sq ON sq.id = ae.session_question_id
             JOIN interview_session s ON s.id = sq.session_id
             WHERE s.company_id IN ({placeholders}) AND UPPER(ae.outcome) != 'NO_ANSWER'"
        ),
        params_ref.as_slice(),
        |r| r.get(0),
    )?;

    // Decision breakdown
    let mut dec_counts: BTreeMap<String, i64> = BTreeMap::new();
    for k in ["STRONG_HIRE", "HIRE", "LEAN_HIRE", "NO_HIRE", "PENDING"] {
        dec_counts.insert(k.to_string(), 0);
    }
    let mut dec_stmt = conn.prepare(&format!(
        "SELECT CASE WHEN TRIM(final_recommendation) = '' THEN 'PENDING' ELSE UPPER(final_recommendation) END, COUNT(*)
         FROM interview_session
         WHERE company_id IN ({placeholders})
         GROUP BY 1"
    ))?;
    let mut decided_total: i64 = 0;
    let mut hired_total: i64 = 0;
    for row in dec_stmt
        .query_map(params_ref.as_slice(), |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?))
        })?
        .flatten()
    {
        *dec_counts.entry(row.0.clone()).or_insert(0) += row.1;
        if row.0 != "PENDING" {
            decided_total += row.1;
            if row.0 == "STRONG_HIRE" || row.0 == "HIRE" {
                hired_total += row.1;
            }
        }
    }
    let hire_rate_pct = if decided_total > 0 {
        ((hired_total as f64 / decided_total as f64) * 100.0).round() as i64
    } else {
        0
    };

    // Per-category performance
    let mut cat_stmt = conn.prepare(&format!(
        "SELECT t.slug, t.name_en, t.name_ar, COUNT(ae.id), ROUND(AVG(ae.score), 2)
         FROM answer_evaluation ae
         JOIN session_question sq ON sq.id = ae.session_question_id
         JOIN interview_session s ON s.id = sq.session_id
         JOIN topic t ON t.id = sq.topic_id
         WHERE s.company_id IN ({placeholders}) AND UPPER(ae.outcome) != 'NO_ANSWER'
         GROUP BY t.id
         ORDER BY AVG(ae.score) DESC"
    ))?;
    let category_performance: Vec<Value> = cat_stmt
        .query_map(params_ref.as_slice(), |r| {
            Ok(json!({
                "topic_slug": r.get::<_, String>(0)?,
                "topic_name_en": r.get::<_, String>(1)?,
                "topic_name_ar": r.get::<_, String>(2)?,
                "evaluated_count": r.get::<_, i64>(3)?,
                "avg_score": r.get::<_, f64>(4)?
            }))
        })?
        .flatten()
        .collect();

    // Interviewer leaderboard
    let mut iv_stmt = conn.prepare(&format!(
        "SELECT COALESCE(i.display_name, 'Interviewer'), COALESCE(c.name, 'Company'),
                COUNT(DISTINCT s.id),
                SUM(CASE WHEN s.status = 'completed' THEN 1 ELSE 0 END),
                (SELECT ROUND(AVG(ae2.score), 2)
                 FROM interview_session s2
                 JOIN session_question sq2 ON sq2.session_id = s2.id
                 JOIN answer_evaluation ae2 ON ae2.session_question_id = sq2.id
                 WHERE s2.interviewer_id = s.interviewer_id AND s2.company_id = s.company_id AND UPPER(ae2.outcome) != 'NO_ANSWER')
         FROM interview_session s
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         LEFT JOIN company c ON c.id = s.company_id
         WHERE s.company_id IN ({placeholders})
         GROUP BY s.interviewer_id, s.company_id
         ORDER BY COUNT(DISTINCT s.id) DESC
         LIMIT 10"
    ))?;
    let interviewer_leaderboard: Vec<Value> = iv_stmt
        .query_map(params_ref.as_slice(), |r| {
            Ok(json!({
                "interviewer_name": r.get::<_, String>(0)?,
                "company_name": r.get::<_, String>(1)?,
                "session_count": r.get::<_, i64>(2)?,
                "completed_count": r.get::<_, i64>(3)?,
                "avg_score": r.get::<_, Option<f64>>(4)?
            }))
        })?
        .flatten()
        .collect();

    // Company breakdown (for all user's allowed companies)
    let mut company_breakdown = Vec::new();
    for co in &auth.allowed_companies {
        let cands: i64 = conn.query_row(
            "SELECT COUNT(*) FROM candidate WHERE company_id = ?1",
            params![co.company_id],
            |r| r.get(0),
        )?;
        let act: i64 = conn.query_row(
            "SELECT COUNT(*) FROM interview_session WHERE company_id = ?1 AND status = 'active'",
            params![co.company_id],
            |r| r.get(0),
        )?;
        let comp: i64 = conn.query_row(
            "SELECT COUNT(*) FROM interview_session WHERE company_id = ?1 AND status = 'completed'",
            params![co.company_id],
            |r| r.get(0),
        )?;
        let avg_s: Option<f64> = conn.query_row(
            "SELECT ROUND(AVG(ae.score), 2)
             FROM answer_evaluation ae
             JOIN session_question sq ON sq.id = ae.session_question_id
             JOIN interview_session s ON s.id = sq.session_id
             WHERE s.company_id = ?1 AND UPPER(ae.outcome) != 'NO_ANSWER'",
            params![co.company_id],
            |r| r.get(0),
        )?;
        let hires: i64 = conn.query_row(
            "SELECT COUNT(*) FROM interview_session WHERE company_id = ?1 AND UPPER(final_recommendation) IN ('HIRE','STRONG_HIRE')",
            params![co.company_id],
            |r| r.get(0),
        )?;
        let decided: i64 = conn.query_row(
            "SELECT COUNT(*) FROM interview_session WHERE company_id = ?1 AND TRIM(final_recommendation) != ''",
            params![co.company_id],
            |r| r.get(0),
        )?;
        let hr = if decided > 0 {
            ((hires as f64 / decided as f64) * 100.0).round() as i64
        } else {
            0
        };
        company_breakdown.push(json!({
            "company_id": co.company_id,
            "company_name": co.company_name,
            "company_plan": co.company_plan,
            "role": co.role,
            "candidates": cands,
            "active_sessions": act,
            "completed_sessions": comp,
            "avg_score": avg_s,
            "hire_rate_pct": hr
        }));
    }

    // Recent sessions
    let mut rec_stmt = conn.prepare(&format!(
        "SELECT s.id, s.company_id, COALESCE(co.name, 'Company'), c.display_name, s.target_role,
                s.status, s.final_recommendation, s.started_at,
                COALESCE(i.display_name, 'Interviewer'),
                (SELECT COUNT(*) FROM session_question sq WHERE sq.session_id = s.id),
                (SELECT COUNT(*) FROM session_question sq JOIN answer_evaluation ae ON ae.session_question_id = sq.id WHERE sq.session_id = s.id)
         FROM interview_session s
         JOIN candidate c ON c.id = s.candidate_id
         LEFT JOIN company co ON co.id = s.company_id
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         WHERE s.company_id IN ({placeholders})
         ORDER BY s.started_at DESC
         LIMIT 10"
    ))?;
    let recent_sessions: Vec<Value> = rec_stmt
        .query_map(params_ref.as_slice(), |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "company_id": r.get::<_, String>(1)?,
                "company_name": r.get::<_, String>(2)?,
                "candidate_name": r.get::<_, String>(3)?,
                "target_role": r.get::<_, String>(4)?,
                "status": r.get::<_, String>(5)?,
                "final_recommendation": r.get::<_, String>(6)?,
                "started_at": r.get::<_, String>(7)?,
                "interviewer_name": r.get::<_, String>(8)?,
                "asked_count": r.get::<_, i64>(9)?,
                "evaluated_count": r.get::<_, i64>(10)?,
            }))
        })?
        .flatten()
        .collect();

    Ok(Json(json!({
        "scope": scope,
        "selected_company_id": selected_company_id,
        "multi_company_enabled": auth.allowed_companies.len() > 1,
        "allowed_companies": auth.allowed_companies,
        "kpis": {
            "total_sessions": total_sessions,
            "active_sessions": active_sessions,
            "completed_sessions": completed_sessions,
            "total_candidates": total_candidates,
            "avg_technical_score": avg_technical_score,
            "hire_rate_pct": hire_rate_pct,
            "active_interviewers": active_interviewers,
            "total_questions": total_questions,
            "reviewed_questions": reviewed_questions
        },
        "decision_breakdown": dec_counts,
        "category_performance": category_performance,
        "interviewer_leaderboard": interviewer_leaderboard,
        "company_breakdown": company_breakdown,
        "recent_sessions": recent_sessions
    })))
}

async fn list_interviewers(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<InterviewerDto>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT id, company_id, display_name, email, role, preferred_lang, created_at
         FROM interviewer WHERE company_id = ?1 AND is_active = 1 ORDER BY created_at ASC",
    )?;
    let list = stmt
        .query_map(params![auth.company_id], |r| {
            Ok(InterviewerDto {
                id: r.get(0)?,
                company_id: r.get(1)?,
                display_name: r.get(2)?,
                email: r.get(3)?,
                role: r.get(4)?,
                preferred_lang: r.get(5)?,
                created_at: r.get(6)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

async fn create_interviewer(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<CreateInterviewerReq>,
) -> AppResult<Json<InterviewerDto>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_IAM_MANAGE)?;
    let name = req.display_name.trim().to_string();
    if name.is_empty() {
        return Err(AppError::Validation("Interviewer name is required".into()));
    }
    let id = new_id();
    let now = now_iso();
    conn.execute(
        "INSERT INTO interviewer (id, company_id, display_name, email, role, preferred_lang, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'both', ?6)",
        params![id, auth.company_id, name, req.email.trim(), req.role.trim(), now],
    )?;
    Ok(Json(InterviewerDto {
        id,
        company_id: auth.company_id,
        display_name: name,
        email: req.email.trim().to_string(),
        role: req.role.trim().to_string(),
        preferred_lang: "both".into(),
        created_at: now,
    }))
}

async fn get_dashboard(State(pool): State<DbPool>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let company_id = auth.company_id;
    let total_questions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM question WHERE status != 'retired' AND (company_id = 'global' OR company_id = ?1)",
        params![company_id],
        |r| r.get(0),
    )?;
    let draft_questions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM question WHERE status = 'draft' AND (company_id = 'global' OR company_id = ?1)",
        params![company_id],
        |r| r.get(0),
    )?;
    let reviewed_questions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM question WHERE status = 'reviewed' AND (company_id = 'global' OR company_id = ?1)",
        params![company_id],
        |r| r.get(0),
    )?;
    let needs_ver: i64 = conn.query_row(
        "SELECT COUNT(*) FROM question WHERE needs_verification = 1 AND status != 'retired' AND (company_id = 'global' OR company_id = ?1)",
        params![company_id],
        |r| r.get(0),
    )?;
    let total_candidates: i64 = conn.query_row(
        "SELECT COUNT(*) FROM candidate WHERE company_id = ?1",
        params![company_id],
        |r| r.get(0),
    )?;
    let active_sessions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interview_session WHERE status = 'active' AND company_id = ?1",
        params![company_id],
        |r| r.get(0),
    )?;
    let completed_sessions: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interview_session WHERE status = 'completed' AND company_id = ?1",
        params![company_id],
        |r| r.get(0),
    )?;

    let mut stmt = conn.prepare(
        "SELECT s.id, c.display_name, s.target_role, s.status, s.started_at, s.final_recommendation,
                (SELECT COUNT(*) FROM session_question sq WHERE sq.session_id = s.id),
                COALESCE(i.display_name, 'Interviewer')
         FROM interview_session s
         JOIN candidate c ON c.id = s.candidate_id
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         WHERE s.company_id = ?1
         ORDER BY s.started_at DESC LIMIT 8",
    )?;
    let recent: Vec<Value> = stmt
        .query_map(params![company_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "candidate_name": r.get::<_, String>(1)?,
                "target_role": r.get::<_, String>(2)?,
                "status": r.get::<_, String>(3)?,
                "started_at": r.get::<_, String>(4)?,
                "final_recommendation": r.get::<_, String>(5)?,
                "asked_count": r.get::<_, i64>(6)?,
                "interviewer_name": r.get::<_, String>(7)?,
            }))
        })?
        .filter_map(|r| r.ok())
        .collect();

    Ok(Json(json!({
        "company_id": company_id,
        "stats": {
            "total_questions": total_questions,
            "draft_questions": draft_questions,
            "reviewed_questions": reviewed_questions,
            "needs_verification": needs_ver,
            "total_candidates": total_candidates,
            "active_sessions": active_sessions,
            "completed_sessions": completed_sessions
        },
        "recent_sessions": recent
    })))
}

async fn list_topics(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<TopicDto>>> {
    let conn = pool.conn.lock().unwrap();
    let _auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT t.id, t.slug, t.name_en, t.name_ar, t.category, t.display_order, t.is_optional,
                (SELECT COUNT(*) FROM question q WHERE q.topic_id = t.id AND q.status != 'retired')
         FROM topic t ORDER BY t.display_order, t.slug",
    )?;
    type TopicRow = (String, String, String, String, String, i32, bool, usize);
    let topics_raw: Vec<TopicRow> = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get::<_, i32>(6)? != 0,
                r.get::<_, i64>(7)? as usize,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut out = Vec::with_capacity(topics_raw.len());
    for (id, slug, name_en, name_ar, category, display_order, is_optional, question_count) in
        topics_raw
    {
        let mut s_stmt = conn.prepare(
            "SELECT st.id, st.topic_id, st.slug, st.name_en, st.name_ar, st.display_order,
                    (SELECT COUNT(*) FROM question q WHERE q.subtopic_id = st.id AND q.status != 'retired')
             FROM subtopic st WHERE st.topic_id = ?1 ORDER BY st.display_order, st.slug",
        )?;
        let subtopics = s_stmt
            .query_map(params![id], |r| {
                Ok(SubtopicDto {
                    id: r.get(0)?,
                    topic_id: r.get(1)?,
                    slug: r.get(2)?,
                    name_en: r.get(3)?,
                    name_ar: r.get(4)?,
                    display_order: r.get(5)?,
                    question_count: r.get::<_, i64>(6)? as usize,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;

        out.push(TopicDto {
            id,
            slug,
            name_en,
            name_ar,
            category,
            display_order,
            is_optional,
            question_count,
            subtopics,
        });
    }
    Ok(Json(out))
}

#[derive(Debug, Deserialize)]
struct CreateTopicReq {
    slug: String,
    name_en: String,
    name_ar: String,
    #[serde(default = "default_cat")]
    category: String,
    #[serde(default)]
    is_optional: bool,
}
fn default_cat() -> String {
    "custom".into()
}

async fn create_topic(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<CreateTopicReq>,
) -> AppResult<Json<Value>> {
    let slug = sanitize_slug(&req.slug);
    if slug.is_empty() || req.name_en.trim().is_empty() || req.name_ar.trim().is_empty() {
        return Err(AppError::Validation(
            "slug, name_en, and name_ar are required".into(),
        ));
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;
    let id = format!("topic-{slug}");
    conn.execute(
        "INSERT INTO topic (id, slug, name_en, name_ar, category, display_order, is_optional)
         VALUES (?1, ?2, ?3, ?4, ?5, 50, ?6)",
        params![
            id,
            slug,
            req.name_en.trim(),
            req.name_ar.trim(),
            req.category,
            i32::from(req.is_optional)
        ],
    )?;
    Ok(Json(json!({"id": id, "slug": slug})))
}

#[derive(Debug, Deserialize)]
struct CreateSubtopicReq {
    slug: String,
    name_en: String,
    name_ar: String,
}

async fn create_subtopic(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(topic_slug): Path<String>,
    Json(req): Json<CreateSubtopicReq>,
) -> AppResult<Json<Value>> {
    let sub_slug = sanitize_slug(&req.slug);
    if sub_slug.is_empty() || req.name_en.trim().is_empty() || req.name_ar.trim().is_empty() {
        return Err(AppError::Validation(
            "slug, name_en, and name_ar are required".into(),
        ));
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;
    let topic_id: String = conn
        .query_row(
            "SELECT id FROM topic WHERE slug = ?1",
            params![topic_slug],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound(format!("Topic '{topic_slug}' not found")))?;
    let id = format!("sub-{topic_slug}-{sub_slug}");
    conn.execute(
        "INSERT INTO subtopic (id, topic_id, slug, name_en, name_ar, display_order)
         VALUES (?1, ?2, ?3, ?4, ?5, 50)",
        params![
            id,
            topic_id,
            sub_slug,
            req.name_en.trim(),
            req.name_ar.trim()
        ],
    )?;
    Ok(Json(json!({"id": id, "slug": sub_slug})))
}

async fn list_templates(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<InterviewTemplateDto>>> {
    let conn = pool.conn.lock().unwrap();
    let _auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT id, slug, name_en, name_ar, target_role, default_time_budget_min, topic_weights_json, starting_levels_json
         FROM interview_template ORDER BY default_time_budget_min, slug",
    )?;
    let list = stmt
        .query_map([], |r| {
            let wj: String = r.get(6)?;
            let sj: String = r.get(7)?;
            Ok(InterviewTemplateDto {
                id: r.get(0)?,
                slug: r.get(1)?,
                name_en: r.get(2)?,
                name_ar: r.get(3)?,
                target_role: r.get(4)?,
                default_time_budget_min: r.get(5)?,
                topic_weights: serde_json::from_str(&wj).unwrap_or_default(),
                starting_levels: serde_json::from_str(&sj).unwrap_or_default(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

async fn list_domains(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<DomainTemplateDto>>> {
    let conn = pool.conn.lock().unwrap();
    let _auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT id, slug, name_en, name_ar, default_main_entity, stages_json, extension_json
         FROM domain_template ORDER BY slug",
    )?;
    let list = stmt
        .query_map([], |r| {
            let st_j: String = r.get(5)?;
            let ex_j: String = r.get(6)?;
            Ok(DomainTemplateDto {
                id: r.get(0)?,
                slug: r.get(1)?,
                name_en: r.get(2)?,
                name_ar: r.get(3)?,
                default_main_entity: r.get(4)?,
                stages: serde_json::from_str(&st_j).unwrap_or_default(),
                extensions: serde_json::from_str(&ex_j).unwrap_or_default(),
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

#[derive(Debug, Default, Deserialize)]
struct QuestionFilter {
    topic: Option<String>,
    subtopic: Option<String>,
    level: Option<i32>,
    status: Option<String>,
    qtype: Option<String>,
    search: Option<String>,
    needs_verification: Option<bool>,
    ar_needs_review: Option<bool>,
    include_retired: Option<bool>,
}

async fn list_questions(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Query(f): Query<QuestionFilter>,
) -> AppResult<Json<Vec<QuestionSpec>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let all =
        load_questions_for_company(&conn, &auth.company_id, f.include_retired.unwrap_or(false))?;
    let q_lower = f.search.as_ref().map(|s| s.to_lowercase());
    let filtered: Vec<QuestionSpec> = all
        .into_iter()
        .filter(|q| {
            if let Some(t) = &f.topic {
                if !t.is_empty() && &q.topic != t {
                    return false;
                }
            }
            if let Some(st) = &f.subtopic {
                if !st.is_empty() && &q.subtopic != st {
                    return false;
                }
            }
            if let Some(lvl) = f.level {
                if q.level != lvl {
                    return false;
                }
            }
            if let Some(s) = &f.status {
                if !s.is_empty() && &q.status != s {
                    return false;
                }
            }
            if let Some(qt) = &f.qtype {
                if !qt.is_empty() && &q.question_type != qt {
                    return false;
                }
            }
            if let Some(nv) = f.needs_verification {
                if nv && !q.needs_verification {
                    return false;
                }
            }
            if let Some(ar) = f.ar_needs_review {
                if ar && !q.ar_needs_review {
                    return false;
                }
            }
            if let Some(term) = &q_lower {
                if !term.is_empty() {
                    let hay = format!(
                        "{} {} {} {} {}",
                        q.id.to_lowercase(),
                        q.en.question.to_lowercase(),
                        q.ar.question,
                        q.topic,
                        q.subtopic
                    );
                    if !hay.contains(term) {
                        return false;
                    }
                }
            }
            true
        })
        .collect();
    Ok(Json(filtered))
}

async fn get_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<QuestionSpec>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let all = load_questions_for_company(&conn, &auth.company_id, true)?;
    let found = all
        .into_iter()
        .find(|q| q.id == id)
        .ok_or_else(|| AppError::NotFound(format!("Question '{id}' not found")))?;
    Ok(Json(found))
}

async fn upsert_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(q): Json<QuestionSpec>,
) -> AppResult<Json<Value>> {
    let mut conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;
    let report =
        import_questions_for_company(&mut conn, std::slice::from_ref(&q), true, &auth.company_id)?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "QUESTION_SAVED",
        "question",
        Some(&q.id),
        &format!("Saved company-owned question {}", q.id),
    );
    Ok(Json(
        json!({"id": q.id, "company_id": auth.company_id, "validation": report}),
    ))
}

async fn update_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(mut q): Json<QuestionSpec>,
) -> AppResult<Json<Value>> {
    q.id = id.clone();
    let mut conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;
    let report =
        import_questions_for_company(&mut conn, std::slice::from_ref(&q), true, &auth.company_id)?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "QUESTION_UPDATED",
        "question",
        Some(&id),
        &format!("Updated company-owned question {}", id),
    );
    Ok(Json(
        json!({"id": id, "company_id": auth.company_id, "validation": report}),
    ))
}

async fn customize_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(source_id): Path<String>,
) -> AppResult<Json<QuestionSpec>> {
    let mut conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;

    let visible = load_questions_for_company(&conn, &auth.company_id, false)?;
    let mut cloned = visible
        .into_iter()
        .find(|q| q.id == source_id)
        .ok_or_else(|| AppError::NotFound(format!("Question '{source_id}' not found")))?;

    let suffix = &new_id()[..6].to_uppercase();
    let new_qid = format!("{source_id}-CUST-{suffix}");
    cloned.id = new_qid.clone();
    cloned.company_id = auth.company_id.clone();
    cloned.status = "draft".to_string();
    cloned.source = format!("customized_from:{source_id}");
    cloned.version_num = Some(1);

    import_questions_for_company(
        &mut conn,
        std::slice::from_ref(&cloned),
        false,
        &auth.company_id,
    )?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "QUESTION_CUSTOMIZED",
        "question",
        Some(&new_qid),
        &format!("Created tenant-owned copy {} from {}", new_qid, source_id),
    );
    Ok(Json(cloned))
}

async fn retire_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_DELETE)?;
    let existing_co: Option<String> = conn
        .query_row(
            "SELECT company_id FROM question WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .ok();
    match existing_co.as_deref() {
        None => return Err(AppError::NotFound(format!("Question '{id}' not found"))),
        Some("global") => {
            return Err(AppError::Forbidden(
                "Global questions are immutable and cannot be retired by tenants.".into(),
            ))
        }
        Some(eco) if eco != auth.company_id => {
            return Err(AppError::Forbidden(
                "Cannot retire a question owned by another company.".into(),
            ))
        }
        _ => {}
    }
    conn.execute(
        "UPDATE question SET status = 'retired', updated_at = ?1 WHERE id = ?2 AND company_id = ?3",
        params![now_iso(), id, auth.company_id],
    )?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "QUESTION_RETIRED",
        "question",
        Some(&id),
        &format!("Retired company-owned question {}", id),
    );
    Ok(Json(json!({"id": id, "status": "retired"})))
}

async fn mark_question_reviewed(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;
    let existing_co: Option<String> = conn
        .query_row(
            "SELECT company_id FROM question WHERE id = ?1",
            params![id],
            |r| r.get(0),
        )
        .ok();
    match existing_co.as_deref() {
        None => return Err(AppError::NotFound(format!("Question '{id}' not found"))),
        Some("global") => {
            return Err(AppError::Forbidden(
                "Global questions are immutable. Customize a company copy to review or edit."
                    .into(),
            ))
        }
        Some(eco) if eco != auth.company_id => {
            return Err(AppError::Forbidden(
                "Cannot review a question owned by another company.".into(),
            ))
        }
        _ => {}
    }
    conn.execute(
        "UPDATE question SET status = 'reviewed', needs_verification = 0, ar_needs_review = 0, updated_at = ?1
         WHERE id = ?2 AND company_id = ?3",
        params![now_iso(), id, auth.company_id],
    )?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "QUESTION_REVIEWED",
        "question",
        Some(&id),
        &format!("Marked company-owned question {} as reviewed", id),
    );
    Ok(Json(json!({"id": id, "status": "reviewed"})))
}

async fn validate_current_bank(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let all = load_questions_for_company(&conn, &auth.company_id, false)?;
    let report = validate_bank(&all, None);
    Ok(Json(json!(report)))
}

#[derive(Debug, Deserialize)]
struct ImportBankReq {
    format: String, // yaml | json | csv
    content: String,
}

async fn import_questions_api(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<ImportBankReq>,
) -> AppResult<Json<Value>> {
    let parsed = match req.format.to_lowercase().as_str() {
        "yaml" | "yml" => parse_questions_yaml(&req.content)?,
        "json" => parse_questions_json(&req.content)?,
        "csv" => parse_questions_csv(&req.content)?,
        other => {
            return Err(AppError::Validation(format!(
                "Unsupported import format '{other}' (use yaml, json, or csv)"
            )))
        }
    };
    let mut conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_QUESTIONS_WRITE)?;
    let report = import_questions_for_company(&mut conn, &parsed, true, &auth.company_id)?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "QUESTIONS_IMPORTED",
        "question",
        None,
        &format!(
            "Imported {} company-owned question(s) ({})",
            parsed.len(),
            req.format
        ),
    );
    Ok(Json(json!({
        "imported": parsed.len(),
        "company_id": auth.company_id,
        "report": report
    })))
}

#[derive(Debug, Deserialize)]
struct ExportFormatQuery {
    #[serde(default = "default_yaml")]
    format: String,
    topic: Option<String>,
    token: Option<String>,
}
fn default_yaml() -> String {
    "yaml".into()
}

async fn export_questions_api(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Query(q): Query<ExportFormatQuery>,
) -> AppResult<impl IntoResponse> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, q.token.as_deref())?;
    let mut list = load_questions_for_company(&conn, &auth.company_id, false)?;
    if let Some(t) = &q.topic {
        if !t.is_empty() {
            list.retain(|x| &x.topic == t);
        }
    }
    let (mime, ext, body) = match q.format.to_lowercase().as_str() {
        "json" => (
            "application/json; charset=utf-8",
            "json",
            serde_json::to_string_pretty(&QuestionBankFile {
                topic: q.topic.clone(),
                questions: list,
            })?,
        ),
        "csv" => (
            "text/csv; charset=utf-8",
            "csv",
            export_questions_csv(&list)?,
        ),
        _ => (
            "application/x-yaml; charset=utf-8",
            "yaml",
            serde_yaml::to_string(&QuestionBankFile {
                topic: q.topic.clone(),
                questions: list,
            })?,
        ),
    };

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, mime.parse().unwrap());
    headers.insert(
        header::CONTENT_DISPOSITION,
        format!("attachment; filename=\"question-bank.{ext}\"")
            .parse()
            .unwrap(),
    );
    Ok((StatusCode::OK, headers, body))
}

async fn list_candidates(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<CandidateDto>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let company_id = auth.company_id;
    let mut stmt = conn.prepare(
        "SELECT c.id, c.display_name, c.target_role, c.years_experience, c.reference_code, c.notes,
                c.resume_text, c.skills_json, c.position_id, c.created_at,
                (SELECT COUNT(*) FROM interview_session s WHERE s.candidate_id = c.id)
         FROM candidate c WHERE c.company_id = ?1 ORDER BY c.created_at DESC",
    )?;
    let list = stmt
        .query_map(params![company_id], |r| {
            let sj: String = r.get(7)?;
            Ok(CandidateDto {
                id: r.get(0)?,
                display_name: r.get(1)?,
                target_role: r.get(2)?,
                years_experience: r.get(3)?,
                reference_code: r.get(4)?,
                notes: r.get(5)?,
                resume_text: r.get(6)?,
                skills: serde_json::from_str(&sj).unwrap_or_default(),
                position_id: r.get(8)?,
                created_at: r.get(9)?,
                session_count: r.get::<_, i64>(10)? as usize,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

async fn create_candidate(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<CreateCandidateReq>,
) -> AppResult<Json<CandidateDto>> {
    if req.display_name.trim().is_empty() {
        return Err(AppError::Validation(
            "Candidate name/alias is required".into(),
        ));
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_CANDIDATES_WRITE)?;
    let company_id = auth.company_id.clone();
    let id = new_id();
    let now = now_iso();
    let role = if req.target_role.trim().is_empty() {
        "senior".to_string()
    } else {
        req.target_role.trim().to_lowercase()
    };
    let skills_json = serde_json::to_string(&req.skills)?;
    conn.execute(
        "INSERT INTO candidate (id, company_id, display_name, target_role, years_experience, reference_code, notes, resume_text, skills_json, position_id, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            id,
            company_id,
            req.display_name.trim(),
            role,
            req.years_experience,
            req.reference_code.trim(),
            req.notes.trim(),
            req.resume_text.trim(),
            skills_json,
            req.position_id,
            now
        ],
    )?;
    Ok(Json(CandidateDto {
        id,
        display_name: req.display_name.trim().to_string(),
        target_role: role,
        years_experience: req.years_experience,
        reference_code: req.reference_code.trim().to_string(),
        notes: req.notes.trim().to_string(),
        resume_text: req.resume_text.trim().to_string(),
        skills: req.skills,
        position_id: req.position_id,
        created_at: now,
        session_count: 0,
    }))
}

async fn update_candidate(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<UpdateCandidateReq>,
) -> AppResult<Json<CandidateDto>> {
    if req.display_name.trim().is_empty() {
        return Err(AppError::Validation(
            "Candidate name/alias is required".into(),
        ));
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_CANDIDATES_WRITE)?;
    let company_id = auth.company_id.clone();
    let role = if req.target_role.trim().is_empty() {
        "senior".to_string()
    } else {
        req.target_role.trim().to_lowercase()
    };
    let skills_json = serde_json::to_string(&req.skills)?;
    let changed = conn.execute(
        "UPDATE candidate
         SET display_name = ?1, target_role = ?2, years_experience = ?3, reference_code = ?4, notes = ?5,
             resume_text = ?6, skills_json = ?7, position_id = ?8
         WHERE id = ?9 AND company_id = ?10",
        params![
            req.display_name.trim(),
            role,
            req.years_experience,
            req.reference_code.trim(),
            req.notes.trim(),
            req.resume_text.trim(),
            skills_json,
            req.position_id,
            id,
            company_id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Candidate '{id}' not found")));
    }
    let (created_at, sess_count): (String, i64) = conn.query_row(
        "SELECT created_at, (SELECT COUNT(*) FROM interview_session s WHERE s.candidate_id = candidate.id)
         FROM candidate WHERE id = ?1",
        params![id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    Ok(Json(CandidateDto {
        id,
        display_name: req.display_name.trim().to_string(),
        target_role: role,
        years_experience: req.years_experience,
        reference_code: req.reference_code.trim().to_string(),
        notes: req.notes.trim().to_string(),
        resume_text: req.resume_text.trim().to_string(),
        skills: req.skills,
        position_id: req.position_id,
        created_at,
        session_count: sess_count as usize,
    }))
}

async fn get_candidate_history(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let company_id = auth.company_id;
    let cand = conn
        .query_row(
            "SELECT id, display_name, target_role, years_experience, reference_code, notes, resume_text, skills_json, position_id, created_at
             FROM candidate WHERE id = ?1 AND company_id = ?2",
            params![id, company_id],
            |r| {
                let sj: String = r.get(7)?;
                Ok(CandidateDto {
                    id: r.get(0)?,
                    display_name: r.get(1)?,
                    target_role: r.get(2)?,
                    years_experience: r.get(3)?,
                    reference_code: r.get(4)?,
                    notes: r.get(5)?,
                    resume_text: r.get(6)?,
                    skills: serde_json::from_str(&sj).unwrap_or_default(),
                    position_id: r.get(8)?,
                    created_at: r.get(9)?,
                    session_count: 0,
                })
            },
        )
        .map_err(|_| AppError::NotFound(format!("Candidate '{id}' not found")))?;

    let mut stmt = conn.prepare(
        "SELECT s.id, s.target_role, s.status, s.feeling_score, s.final_recommendation, s.final_rationale,
                s.started_at, s.completed_at, COALESCE(i.display_name, 'Interviewer'),
                (SELECT COUNT(*) FROM session_question sq WHERE sq.session_id = s.id),
                (SELECT COUNT(*) FROM session_question sq JOIN answer_evaluation ae ON ae.session_question_id = sq.id WHERE sq.session_id = s.id)
         FROM interview_session s
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         WHERE s.candidate_id = ?1 AND s.company_id = ?2
         ORDER BY s.started_at DESC",
    )?;
    let sessions: Vec<Value> = stmt
        .query_map(params![id, company_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "target_role": r.get::<_, String>(1)?,
                "status": r.get::<_, String>(2)?,
                "feeling_score": r.get::<_, Option<i32>>(3)?,
                "final_recommendation": r.get::<_, String>(4)?,
                "final_rationale": r.get::<_, String>(5)?,
                "started_at": r.get::<_, String>(6)?,
                "completed_at": r.get::<_, Option<String>>(7)?,
                "interviewer_name": r.get::<_, String>(8)?,
                "asked_count": r.get::<_, i64>(9)?,
                "evaluated_count": r.get::<_, i64>(10)?,
            }))
        })?
        .filter_map(|r| r.ok())
        .collect();

    // Per-candidate scored questions across all sessions + per-category score aggregation
    let mut q_stmt = conn.prepare(
        "SELECT s.id, COALESCE(sq.question_id, 'ADHOC-' || sq.display_order),
                t.slug, t.name_en, t.name_ar, sq.snapshot_json,
                ae.outcome, ae.score, ae.memorization_flag, ae.notes, ae.evaluated_at,
                COALESCE(i.display_name, 'Interviewer')
         FROM interview_session s
         JOIN session_question sq ON sq.session_id = s.id
         JOIN topic t ON t.id = sq.topic_id
         JOIN answer_evaluation ae ON ae.session_question_id = sq.id
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         WHERE s.candidate_id = ?1 AND s.company_id = ?2
         ORDER BY ae.evaluated_at DESC",
    )?;

    let mut scored_questions = Vec::new();
    let mut cat_buckets: BTreeMap<String, (String, String, Vec<i32>, i32)> = BTreeMap::new();

    for row in q_stmt
        .query_map(params![id, company_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, String>(4)?,
                r.get::<_, String>(5)?,
                r.get::<_, String>(6)?,
                r.get::<_, i32>(7)?,
                r.get::<_, String>(8)?,
                r.get::<_, String>(9)?,
                r.get::<_, String>(10)?,
                r.get::<_, String>(11)?,
            ))
        })?
        .flatten()
    {
        let snap: Value = serde_json::from_str(&row.5).unwrap_or(json!({}));
        let lvl = snap["level"].as_i64().unwrap_or(2) as i32;
        let q_en = snap["en"]["question"].as_str().unwrap_or("").to_string();
        let q_ar = snap["ar"]["question"].as_str().unwrap_or("").to_string();

        if !row.6.eq_ignore_ascii_case("NO_ANSWER") {
            let entry = cat_buckets
                .entry(row.2.clone())
                .or_insert_with(|| (row.3.clone(), row.4.clone(), Vec::new(), 0));
            entry.2.push(row.7);
            if row.7 >= 4 {
                entry.3 = entry.3.max(lvl);
            }
        }

        scored_questions.push(json!({
            "session_id": row.0,
            "question_id": row.1,
            "topic_slug": row.2,
            "topic_name_en": row.3,
            "topic_name_ar": row.4,
            "level": lvl,
            "question_en": q_en,
            "question_ar": q_ar,
            "outcome": row.6,
            "score": row.7,
            "memorization_flag": row.8,
            "notes": row.9,
            "evaluated_at": row.10,
            "interviewer_name": row.11,
        }));
    }

    let category_scores: Vec<Value> = cat_buckets
        .into_iter()
        .map(|(slug, (name_en, name_ar, scores, ceiling))| {
            let sum: i32 = scores.iter().sum();
            let mean = ((sum as f64 / scores.len() as f64) * 100.0).round() / 100.0;
            json!({
                "topic_slug": slug,
                "topic_name_en": name_en,
                "topic_name_ar": name_ar,
                "count": scores.len(),
                "mean_score": mean,
                "ceiling_level": ceiling
            })
        })
        .collect();

    Ok(Json(json!({
        "candidate": cand,
        "sessions": sessions,
        "category_scores": category_scores,
        "scored_questions": scored_questions
    })))
}

async fn delete_candidate(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_CANDIDATES_DELETE)?;
    let company_id = auth.company_id.clone();
    let deleted = conn.execute(
        "DELETE FROM candidate WHERE id = ?1 AND company_id = ?2",
        params![id, company_id],
    )?;
    if deleted == 0 {
        return Err(AppError::NotFound(format!("Candidate '{id}' not found")));
    }
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "CANDIDATE_DELETED",
        "candidate",
        Some(&id),
        &format!("Deleted candidate {}", id),
    );
    Ok(Json(json!({"deleted": id})))
}

async fn list_sessions(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<Value>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let company_id = auth.company_id;
    let mut stmt = conn.prepare(
        "SELECT s.id, s.candidate_id, c.display_name, s.target_role, s.status, s.feeling_score,
                s.final_recommendation, s.started_at, s.completed_at, s.elapsed_sec,
                (SELECT COUNT(*) FROM session_question sq WHERE sq.session_id = s.id),
                (SELECT COUNT(*) FROM session_question sq JOIN answer_evaluation ae ON ae.session_question_id = sq.id WHERE sq.session_id = s.id),
                COALESCE(i.display_name, 'Interviewer'), s.interviewer_id
         FROM interview_session s
         JOIN candidate c ON c.id = s.candidate_id
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         WHERE s.company_id = ?1
         ORDER BY s.started_at DESC",
    )?;
    let list = stmt
        .query_map(params![company_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "candidate_id": r.get::<_, String>(1)?,
                "candidate_name": r.get::<_, String>(2)?,
                "target_role": r.get::<_, String>(3)?,
                "status": r.get::<_, String>(4)?,
                "feeling_score": r.get::<_, Option<i32>>(5)?,
                "final_recommendation": r.get::<_, String>(6)?,
                "started_at": r.get::<_, String>(7)?,
                "completed_at": r.get::<_, Option<String>>(8)?,
                "elapsed_sec": r.get::<_, i32>(9)?,
                "asked_count": r.get::<_, i64>(10)?,
                "evaluated_count": r.get::<_, i64>(11)?,
                "interviewer_name": r.get::<_, String>(12)?,
                "interviewer_id": r.get::<_, String>(13)?,
            }))
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(Json(list))
}

async fn start_session(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<StartSessionReq>,
) -> AppResult<Json<Value>> {
    let mut conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    let company_id = auth.company_id.clone();
    let interviewer_id = auth.user_id.clone();
    let cand_exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM candidate WHERE id = ?1 AND company_id = ?2",
        params![req.candidate_id, company_id],
        |r| r.get(0),
    )?;
    if cand_exists == 0 {
        return Err(AppError::NotFound(
            "Candidate not found in this company".into(),
        ));
    }

    // Ensure valid interviewer_id belongs to company or fallback to first company interviewer
    let resolved_interviewer: String = conn
        .query_row(
            "SELECT id FROM interviewer WHERE id = ?1",
            params![interviewer_id],
            |r| r.get(0),
        )
        .or_else(|_| {
            conn.query_row(
                "SELECT id FROM interviewer WHERE company_id = ?1 LIMIT 1",
                params![company_id],
                |r| r.get(0),
            )
        })
        .unwrap_or_else(|_| "default-interviewer".to_string());

    let role = req.target_role.to_lowercase();
    let mut template_id: Option<String> = None;
    let mut weights: BTreeMap<String, f64> = BTreeMap::new();
    let mut starts: BTreeMap<String, i32> = BTreeMap::new();

    if let Some(tpl_slug) = &req.template_slug {
        if let Ok((tid, wj, sj)) = conn.query_row(
            "SELECT id, topic_weights_json, starting_levels_json FROM interview_template WHERE slug = ?1",
            params![tpl_slug],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?)),
        ) {
            template_id = Some(tid);
            weights = serde_json::from_str(&wj).unwrap_or_default();
            starts = serde_json::from_str(&sj).unwrap_or_default();
        }
    }

    if !req.topics.is_empty() {
        weights.clear();
        starts.clear();
        for t in &req.topics {
            weights.insert(t.topic_slug.clone(), t.weight);
            starts.insert(t.topic_slug.clone(), t.start_level);
        }
    } else if weights.is_empty() {
        for slug in [
            "java-core",
            "spring",
            "databases",
            "microservices",
            "messaging",
        ] {
            weights.insert(slug.into(), 1.5);
            starts.insert(slug.into(), default_starting_level(&role, slug));
        }
    }

    let session_id = new_id();
    let now = now_iso();
    let tx = conn.transaction()?;

    let mode = match req.interview_mode.trim().to_lowercase().as_str() {
        "theory" | "coding" | "behavioral" | "combined" => req.interview_mode.trim().to_lowercase(),
        _ => "combined".to_string(),
    };
    tx.execute(
        "INSERT INTO interview_session
         (id, company_id, candidate_id, interviewer_id, template_id, target_role, status, ui_lang, time_budget_min, elapsed_sec, interview_mode, scheduled_at, meeting_link, started_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'active', ?7, ?8, 0, ?9, ?10, ?11, ?12)",
        params![
            session_id,
            company_id,
            req.candidate_id,
            resolved_interviewer,
            template_id,
            role,
            req.ui_lang,
            req.time_budget_min,
            mode,
            req.scheduled_at,
            req.meeting_link.trim(),
            now
        ],
    )?;

    // Order topics by weight DESC, then taxonomy display_order ASC so highest-priority core topics (e.g. java-core) come first
    let mut ordered_topics: Vec<(String, f64)> = weights.into_iter().collect();
    ordered_topics.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });

    for (idx, (slug, w)) in ordered_topics.iter().enumerate() {
        if let Ok((topic_id, tax_order)) = tx.query_row(
            "SELECT id, display_order FROM topic WHERE slug = ?1",
            params![slug],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, i32>(1)?)),
        ) {
            let sl = starts
                .get(slug)
                .copied()
                .unwrap_or_else(|| default_starting_level(&role, slug))
                .clamp(1, 5);
            let ord = ((100 - (*w * 10.0) as i32).max(1) * 100) + tax_order + (idx as i32);
            tx.execute(
                "INSERT INTO session_topic
                 (id, session_id, topic_id, weight, start_level, current_level, ceiling_level, consecutive_failures, status, display_order)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5, 0, 0, 'open', ?6)",
                params![new_id(), session_id, topic_id, w, sl, ord],
            )?;
        }
    }

    tx.commit()?;

    // Queue any interviewer-selected sample questions per category right away
    if !req.sample_question_ids.is_empty() {
        let all_qs = load_questions_for_company(&conn, &company_id, false)?;
        let mut ord = 1i32;
        for qid in &req.sample_question_ids {
            if let Some(q) = all_qs.iter().find(|x| &x.id == qid) {
                if let Ok((topic_id, ver_id)) = conn.query_row(
                    "SELECT topic_id, current_version_id FROM question WHERE id = ?1",
                    params![qid],
                    |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
                ) {
                    let snap = serde_json::to_string(q)?;
                    let init_steps = if q.scenario_steps.is_empty() { 0 } else { 1 };
                    conn.execute(
                        "INSERT INTO session_question
                         (id, session_id, topic_id, question_id, question_version_id, display_order, origin, snapshot_json, revealed_steps, asked_at)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'sample', ?7, ?8, ?9)",
                        params![
                            new_id(),
                            session_id,
                            topic_id,
                            qid,
                            ver_id,
                            ord,
                            snap,
                            init_steps,
                            now_iso()
                        ],
                    )?;
                    ord += 1;
                }
            }
        }
    }

    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "SESSION_STARTED",
        "interview_session",
        Some(&session_id),
        &format!(
            "Started {} interview for candidate {}",
            role, req.candidate_id
        ),
    );
    let detail = build_session_detail(&conn, &session_id)?;
    Ok(Json(detail))
}

async fn get_session_detail(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    ensure_session_tenant(&conn, &id, &auth.company_id)?;
    let detail = build_session_detail(&conn, &id)?;
    Ok(Json(detail))
}

fn compute_timer_metrics(elapsed_sec: i32, time_budget_min: i32) -> (i32, i32, i32, &'static str) {
    let elapsed = elapsed_sec.max(0);
    let budget_sec = time_budget_min.max(1) * 60;
    let remaining_sec = (budget_sec - elapsed).max(0);
    let overrun_sec = (elapsed - budget_sec).max(0);
    let warning_level = if overrun_sec > 0 {
        "overrun"
    } else if remaining_sec <= 300 || (remaining_sec * 100 <= budget_sec * 15) {
        "approaching"
    } else {
        "ok"
    };
    (budget_sec, remaining_sec, overrun_sec, warning_level)
}

fn build_session_detail(conn: &Connection, session_id: &str) -> AppResult<Value> {
    let header = conn
        .query_row(
            "SELECT s.id, s.candidate_id, c.display_name, s.target_role, s.status, s.ui_lang,
                    s.time_budget_min, s.elapsed_sec, s.feeling_score, s.final_recommendation,
                    s.final_rationale, s.started_at, s.completed_at,
                    COALESCE(i.display_name, 'Interviewer'), COALESCE(co.name, 'Acme Engineering'), s.interviewer_id,
                    s.interview_mode, s.scheduled_at, s.meeting_link,
                    COALESCE(s.timer_paused, 0), COALESCE(s.timer_updated_at, '')
             FROM interview_session s
             JOIN candidate c ON c.id = s.candidate_id
             LEFT JOIN interviewer i ON i.id = s.interviewer_id
             LEFT JOIN company co ON co.id = s.company_id
             WHERE s.id = ?1",
            params![session_id],
            |r| {
                let time_budget_min = r.get::<_, i32>(6)?;
                let elapsed_sec = r.get::<_, i32>(7)?;
                let (budget_sec, remaining_sec, overrun_sec, warning_level) =
                    compute_timer_metrics(elapsed_sec, time_budget_min);
                Ok(json!({
                    "id": r.get::<_, String>(0)?,
                    "candidate_id": r.get::<_, String>(1)?,
                    "candidate_name": r.get::<_, String>(2)?,
                    "target_role": r.get::<_, String>(3)?,
                    "status": r.get::<_, String>(4)?,
                    "ui_lang": r.get::<_, String>(5)?,
                    "time_budget_min": time_budget_min,
                    "elapsed_sec": elapsed_sec,
                    "budget_sec": budget_sec,
                    "remaining_sec": remaining_sec,
                    "overrun_sec": overrun_sec,
                    "warning_level": warning_level,
                    "timer_paused": r.get::<_, i32>(19)? != 0,
                    "timer_updated_at": r.get::<_, String>(20)?,
                    "feeling_score": r.get::<_, Option<i32>>(8)?,
                    "final_recommendation": r.get::<_, String>(9)?,
                    "final_rationale": r.get::<_, String>(10)?,
                    "started_at": r.get::<_, String>(11)?,
                    "completed_at": r.get::<_, Option<String>>(12)?,
                    "interviewer_name": r.get::<_, String>(13)?,
                    "company_name": r.get::<_, String>(14)?,
                    "interviewer_id": r.get::<_, String>(15)?,
                    "interview_mode": r.get::<_, String>(16)?,
                    "scheduled_at": r.get::<_, Option<String>>(17)?,
                    "meeting_link": r.get::<_, String>(18)?,
                }))
            },
        )
        .map_err(|_| AppError::NotFound(format!("Session '{session_id}' not found")))?;

    let target_role = header["target_role"]
        .as_str()
        .unwrap_or("senior")
        .to_string();

    // Load session topics
    let mut t_stmt = conn.prepare(
        "SELECT st.id, t.slug, t.name_en, t.name_ar, st.weight, st.start_level, st.current_level,
                st.ceiling_level, st.consecutive_failures, st.status, st.feeling_score, st.display_order
         FROM session_topic st
         JOIN topic t ON t.id = st.topic_id
         WHERE st.session_id = ?1
         ORDER BY st.display_order",
    )?;
    let mut topic_cursors = Vec::new();
    let mut topics_json = Vec::new();
    let t_rows = t_stmt.query_map(params![session_id], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, f64>(4)?,
            r.get::<_, i32>(5)?,
            r.get::<_, i32>(6)?,
            r.get::<_, i32>(7)?,
            r.get::<_, i32>(8)?,
            r.get::<_, String>(9)?,
            r.get::<_, Option<i32>>(10)?,
            r.get::<_, i32>(11)?,
        ))
    })?;
    for row in t_rows.flatten() {
        topic_cursors.push(TopicCursorState {
            topic_slug: row.1.clone(),
            weight: row.4,
            start_level: row.5,
            current_level: row.6,
            ceiling_level: row.7,
            consecutive_failures: row.8,
            status: row.9.clone(),
            display_order: row.11,
        });
        topics_json.push(json!({
            "id": row.0,
            "topic_slug": row.1,
            "name_en": row.2,
            "name_ar": row.3,
            "weight": row.4,
            "start_level": row.5,
            "current_level": row.6,
            "ceiling_level": row.7,
            "consecutive_failures": row.8,
            "status": row.9,
            "feeling_score": row.10,
            "display_order": row.11
        }));
    }

    // Load asked session questions + evaluations
    let mut sq_stmt = conn.prepare(
        "SELECT sq.id, t.slug, sq.question_id, sq.display_order, sq.origin,
                sq.adhoc_question_en, sq.adhoc_question_ar, sq.adhoc_level,
                sq.snapshot_json, sq.revealed_steps, sq.step_notes_json, sq.asked_at,
                ae.id, ae.outcome, ae.score, ae.practical_rating, ae.problem_solving_rating,
                ae.depth_rating, ae.communication_rating, ae.memorization_flag,
                ae.twist_asked, ae.twist_passed, ae.hints_used,
                MAX(COALESCE(sq.time_spent_sec, 0), COALESCE(ae.time_spent_sec, 0)), ae.notes
         FROM session_question sq
         JOIN topic t ON t.id = sq.topic_id
         LEFT JOIN answer_evaluation ae ON ae.session_question_id = sq.id
         WHERE sq.session_id = ?1
         ORDER BY sq.display_order ASC",
    )?;

    let mut asked_json = Vec::new();
    let mut history_records = Vec::new();

    type SessionQuestionRow = (
        String,
        String,
        Option<String>,
        i32,
        String,
        String,
        String,
        i32,
        String,
        i32,
        String,
        String,
        Option<String>,
        Option<String>,
        Option<i32>,
        Option<i32>,
        Option<i32>,
        Option<i32>,
        Option<i32>,
        Option<String>,
        Option<i32>,
        Option<i32>,
        Option<i32>,
        Option<i32>,
        Option<String>,
    );
    let sq_rows: Vec<SessionQuestionRow> = sq_stmt
        .query_map(params![session_id], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
                r.get(10)?,
                r.get(11)?,
                r.get(12)?,
                r.get(13)?,
                r.get(14)?,
                r.get(15)?,
                r.get(16)?,
                r.get(17)?,
                r.get(18)?,
                r.get(19)?,
                r.get(20)?,
                r.get(21)?,
                r.get(22)?,
                r.get(23)?,
                r.get(24)?,
            ))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    for row in sq_rows {
        let snap: Value = serde_json::from_str(&row.8).unwrap_or(json!({}));
        let mut kp_results = Vec::new();
        let mut missed_kps = Vec::new();

        if let Some(eval_id) = &row.12 {
            let mut k_stmt = conn.prepare(
                "SELECT kp_code, status FROM answer_knowledge_point_result WHERE answer_evaluation_id = ?1",
            )?;
            let k_rows = k_stmt.query_map(params![eval_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?;
            for (code, st) in k_rows.flatten() {
                if st == "missed" {
                    missed_kps.push(code.clone());
                }
                kp_results.push(json!({"kp_code": code, "status": st}));
            }
        }

        if let (Some(outcome), Some(score)) = (&row.13, row.14) {
            let qid = row.2.clone().unwrap_or_else(|| format!("ADHOC-{}", row.3));
            let sub = snap["subtopic"].as_str().unwrap_or("general").to_string();
            let lvl = snap["level"].as_i64().unwrap_or(row.7 as i64) as i32;
            let qtype = snap["type"].as_str().unwrap_or("scenario").to_string();
            history_records.push(AskedAnswerRecord {
                question_id: qid,
                topic_slug: row.1.clone(),
                subtopic_slug: sub,
                level: lvl,
                question_type: qtype,
                outcome: outcome.clone(),
                score,
                missed_kps,
                memorization_flag: row.19.clone().unwrap_or_else(|| "none".into()),
            });
        }

        let eval_obj = row.12.as_ref().map(|_| {
            json!({
                "outcome": row.13,
                "score": row.14,
                "practical_rating": row.15,
                "problem_solving_rating": row.16,
                "depth_rating": row.17,
                "communication_rating": row.18,
                "memorization_flag": row.19.clone().unwrap_or_else(|| "none".into()),
                "twist_asked": row.20.unwrap_or(0) != 0,
                "twist_passed": row.21.map(|x| x != 0),
                "hints_used": row.22.unwrap_or(0),
                "time_spent_sec": row.23.unwrap_or(0),
                "notes": row.24.clone().unwrap_or_default(),
                "kp_results": kp_results,
            })
        });

        let step_notes: Vec<String> = serde_json::from_str(&row.10).unwrap_or_default();

        asked_json.push(json!({
            "session_question_id": row.0,
            "topic_slug": row.1,
            "question_id": row.2,
            "display_order": row.3,
            "origin": row.4,
            "adhoc_question_en": row.5,
            "adhoc_question_ar": row.6,
            "adhoc_level": row.7,
            "question": snap,
            "revealed_steps": row.9,
            "step_notes": step_notes,
            "asked_at": row.11,
            "time_spent_sec": row.23.unwrap_or(0),
            "evaluation": eval_obj
        }));
    }

    // Determine active topic slug for adaptive engine
    let current_topic_slug = asked_json
        .last()
        .and_then(|q| q["topic_slug"].as_str().map(|s| s.to_string()))
        .filter(|slug| {
            topic_cursors
                .iter()
                .any(|t| &t.topic_slug == slug && t.status == "open")
        })
        .or_else(|| {
            topic_cursors
                .iter()
                .find(|t| t.status == "open")
                .map(|t| t.topic_slug.clone())
        })
        .unwrap_or_else(|| "java-core".into());

    let session_co: String = conn
        .query_row(
            "SELECT company_id FROM interview_session WHERE id = ?1",
            params![session_id],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "global".to_string());
    let bank = load_questions_for_company(conn, &session_co, false)?;
    let adaptive: AdaptiveRecommendation = suggest_next(
        &AdaptiveSessionState {
            target_role,
            current_topic_slug: current_topic_slug.clone(),
            topics: topic_cursors,
            history: history_records,
        },
        &bank,
    );

    let report_payload = compute_full_report(conn, session_id)?;

    Ok(json!({
        "session": header,
        "current_topic_slug": current_topic_slug,
        "topics": topics_json,
        "questions": asked_json,
        "adaptive": adaptive,
        "live_scores": report_payload.scores
    }))
}

async fn ask_session_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(req): Json<AskQuestionReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let order: i32 = conn.query_row(
        "SELECT COALESCE(MAX(display_order), 0) + 1 FROM session_question WHERE session_id = ?1",
        params![session_id],
        |r| r.get(0),
    )?;
    let sq_id = new_id();
    let now = now_iso();

    if let Some(qid) = &req.question_id {
        let all = load_questions_for_company(&conn, &auth.company_id, true)?;
        let q = all
            .into_iter()
            .find(|x| &x.id == qid)
            .ok_or_else(|| AppError::NotFound(format!("Question '{qid}' not found")))?;
        let (topic_id, ver_id): (String, String) = conn.query_row(
            "SELECT topic_id, current_version_id FROM question WHERE id = ?1",
            params![qid],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let snap = serde_json::to_string(&q)?;
        let init_steps = if q.scenario_steps.is_empty() { 0 } else { 1 };
        conn.execute(
            "INSERT INTO session_question
             (id, session_id, topic_id, question_id, question_version_id, display_order, origin, snapshot_json, revealed_steps, asked_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                sq_id,
                session_id,
                topic_id,
                qid,
                ver_id,
                order,
                req.origin,
                snap,
                init_steps,
                now
            ],
        )?;

        // Ensure topic is present in session_topic so progress tracks it
        conn.execute(
            "INSERT OR IGNORE INTO session_topic
             (id, session_id, topic_id, weight, start_level, current_level, ceiling_level, consecutive_failures, status, display_order)
             VALUES (?1, ?2, ?3, 1.0, ?4, ?4, 0, 0, 'open', 99)",
            params![new_id(), session_id, topic_id, q.level],
        )?;
    } else {
        // Ad-hoc interviewer question
        if req.adhoc_question_en.trim().is_empty() && req.adhoc_question_ar.trim().is_empty() {
            return Err(AppError::Validation(
                "Ad-hoc question requires EN or AR question text".into(),
            ));
        }
        let t_slug = req
            .topic_slug
            .clone()
            .unwrap_or_else(|| "java-core".to_string());
        let topic_id: String = conn
            .query_row(
                "SELECT id FROM topic WHERE slug = ?1",
                params![t_slug],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "topic-java-core".into());

        let en_txt = if req.adhoc_question_en.trim().is_empty() {
            req.adhoc_question_ar.trim()
        } else {
            req.adhoc_question_en.trim()
        };
        let ar_txt = if req.adhoc_question_ar.trim().is_empty() {
            req.adhoc_question_en.trim()
        } else {
            req.adhoc_question_ar.trim()
        };

        let snap = json!({
            "id": format!("ADHOC-{order}"),
            "topic": t_slug,
            "subtopic": "adhoc",
            "level": req.adhoc_level.clamp(1, 5),
            "type": "scenario",
            "en": {"question": en_txt, "scenario": "Ad-hoc interviewer question"},
            "ar": {"question": ar_txt, "scenario": "سؤال فوري مخصص من المحاور"},
            "knowledge_points": [],
            "strong_indicators": [],
            "weak_indicators": [],
            "misconceptions": [],
            "twist_probe": {"en": "", "ar": ""},
            "hints": {"en": [], "ar": []},
            "scenario_steps": []
        });

        conn.execute(
            "INSERT INTO session_question
             (id, session_id, topic_id, question_id, question_version_id, display_order, origin,
              adhoc_question_en, adhoc_question_ar, adhoc_level, snapshot_json, asked_at)
             VALUES (?1, ?2, ?3, NULL, NULL, ?4, 'adhoc', ?5, ?6, ?7, ?8, ?9)",
            params![
                sq_id,
                session_id,
                topic_id,
                order,
                en_txt,
                ar_txt,
                req.adhoc_level.clamp(1, 5),
                snap.to_string(),
                now
            ],
        )?;
    }

    let detail = build_session_detail(&conn, &session_id)?;
    Ok(Json(detail))
}

async fn evaluate_session_question(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path((session_id, sq_id)): Path<(String, String)>,
    Json(req): Json<EvaluateAnswerReq>,
) -> AppResult<Json<Value>> {
    if !(1..=6).contains(&req.score) {
        return Err(AppError::Validation("Score must be between 1 and 6".into()));
    }
    let mut conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let (topic_id, snap_str): (String, String) = conn
        .query_row(
            "SELECT topic_id, snapshot_json FROM session_question WHERE id = ?1 AND session_id = ?2",
            params![sq_id, session_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .map_err(|_| AppError::NotFound("Session question not found".into()))?;

    let snap: Value = serde_json::from_str(&snap_str).unwrap_or(json!({}));
    let q_level = snap["level"].as_i64().unwrap_or(2) as i32;

    let mut memo_flag = req.memorization_flag.clone();
    if req.outcome.eq_ignore_ascii_case("MEMORIZED") && memo_flag == "none" {
        memo_flag = "suspected".into();
    }

    let tx = conn.transaction()?;
    let now = now_iso();

    let eval_id: String = match tx.query_row(
        "SELECT id FROM answer_evaluation WHERE session_question_id = ?1",
        params![sq_id],
        |r| r.get(0),
    ) {
        Ok(existing_id) => {
            tx.execute(
                "UPDATE answer_evaluation
                 SET outcome = ?1, score = ?2, practical_rating = ?3, problem_solving_rating = ?4,
                     depth_rating = ?5, communication_rating = ?6, memorization_flag = ?7,
                     twist_asked = ?8, twist_passed = ?9, hints_used = ?10, time_spent_sec = ?11,
                     notes = ?12, evidence_quote = ?13, misconception = ?14, next_validation = ?15, evaluated_at = ?16
                 WHERE id = ?17",
                params![
                    req.outcome.to_uppercase(),
                    req.score,
                    req.practical_rating,
                    req.problem_solving_rating,
                    req.depth_rating,
                    req.communication_rating,
                    memo_flag,
                    i32::from(req.twist_asked),
                    req.twist_passed.map(i32::from),
                    req.hints_used,
                    req.time_spent_sec,
                    req.notes,
                    req.evidence_quote,
                    req.misconception,
                    req.next_validation,
                    now,
                    existing_id
                ],
            )?;
            tx.execute(
                "DELETE FROM answer_knowledge_point_result WHERE answer_evaluation_id = ?1",
                params![existing_id],
            )?;
            existing_id
        }
        Err(_) => {
            let new_eval = new_id();
            tx.execute(
                "INSERT INTO answer_evaluation
                 (id, session_question_id, outcome, score, practical_rating, problem_solving_rating,
                  depth_rating, communication_rating, memorization_flag, twist_asked, twist_passed,
                  hints_used, time_spent_sec, notes, evidence_quote, misconception, next_validation, evaluated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
                params![
                    new_eval,
                    sq_id,
                    req.outcome.to_uppercase(),
                    req.score,
                    req.practical_rating,
                    req.problem_solving_rating,
                    req.depth_rating,
                    req.communication_rating,
                    memo_flag,
                    i32::from(req.twist_asked),
                    req.twist_passed.map(i32::from),
                    req.hints_used,
                    req.time_spent_sec,
                    req.notes,
                    req.evidence_quote,
                    req.misconception,
                    req.next_validation,
                    now
                ],
            )?;
            new_eval
        }
    };

    for kp in &req.kp_results {
        tx.execute(
            "INSERT INTO answer_knowledge_point_result (id, answer_evaluation_id, kp_code, status)
             VALUES (?1, ?2, ?3, ?4)",
            params![new_id(), eval_id, kp.kp_code, kp.status],
        )?;
    }

    // Update topic cursor ceiling, current_level, and consecutive_failures
    if let Ok((cur_ceil, cur_fail)) = tx.query_row(
        "SELECT ceiling_level, consecutive_failures FROM session_topic WHERE session_id = ?1 AND topic_id = ?2",
        params![session_id, topic_id],
        |r| Ok((r.get::<_, i32>(0)?, r.get::<_, i32>(1)?)),
    ) {
        let new_ceil = if req.score >= 4 {
            cur_ceil.max(q_level)
        } else {
            cur_ceil
        };
        let is_fail = matches!(
            req.outcome.to_uppercase().as_str(),
            "INCORRECT" | "MEMORIZED" | "NO_ANSWER"
        );
        let new_fail = if is_fail { cur_fail + 1 } else { 0 };
        let next_lvl = match req.outcome.to_uppercase().as_str() {
            "EXCEPTIONAL" => if q_level < 4 { 4 } else { 5 },
            "STRONG" | "CORRECT" => (q_level + 1).min(5),
            "PARTIAL" => q_level,
            _ => (q_level - 1).max(1),
        };
        tx.execute(
            "UPDATE session_topic
             SET ceiling_level = ?1, consecutive_failures = ?2, current_level = ?3
             WHERE session_id = ?4 AND topic_id = ?5",
            params![new_ceil, new_fail, next_lvl, session_id, topic_id],
        )?;
    }

    tx.commit()?;
    let detail = build_session_detail(&conn, &session_id)?;
    Ok(Json(detail))
}

#[derive(Debug, Deserialize)]
struct AutosaveNotesReq {
    notes: String,
    #[serde(default)]
    elapsed_sec: Option<i32>,
}

async fn autosave_question_notes(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path((session_id, sq_id)): Path<(String, String)>,
    Json(req): Json<AutosaveNotesReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    if let Some(el) = req.elapsed_sec {
        conn.execute(
            "UPDATE interview_session SET elapsed_sec = ?1 WHERE id = ?2",
            params![el, session_id],
        )?;
    }
    let updated = conn.execute(
        "UPDATE answer_evaluation SET notes = ?1 WHERE session_question_id = ?2",
        params![req.notes, sq_id],
    )?;
    if updated == 0 {
        // Store in interviewer_note if evaluation has not been submitted yet
        conn.execute(
            "INSERT INTO interviewer_note (id, session_id, note_text, updated_at) VALUES (?1, ?2, ?3, ?4)",
            params![new_id(), session_id, req.notes, now_iso()],
        )?;
    }
    Ok(Json(json!({"saved": true, "updated_at": now_iso()})))
}

async fn update_incident_steps(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path((session_id, sq_id)): Path<(String, String)>,
    Json(req): Json<UpdateStepProgressReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    conn.execute(
        "UPDATE session_question SET revealed_steps = ?1, step_notes_json = ?2
         WHERE id = ?3 AND session_id = ?4",
        params![
            req.revealed_steps,
            serde_json::to_string(&req.step_notes)?,
            sq_id,
            session_id
        ],
    )?;
    let detail = build_session_detail(&conn, &session_id)?;
    Ok(Json(detail))
}

#[derive(Debug, Deserialize)]
struct UpdateSessionTopicReq {
    status: Option<String>,
    current_level: Option<i32>,
    feeling_score: Option<i32>,
}

async fn update_session_topic(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path((session_id, topic_slug)): Path<(String, String)>,
    Json(req): Json<UpdateSessionTopicReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let topic_id: String = conn
        .query_row(
            "SELECT id FROM topic WHERE slug = ?1",
            params![topic_slug],
            |r| r.get(0),
        )
        .map_err(|_| AppError::NotFound("Topic not found".into()))?;

    if let Some(st) = &req.status {
        conn.execute(
            "UPDATE session_topic SET status = ?1 WHERE session_id = ?2 AND topic_id = ?3",
            params![st, session_id, topic_id],
        )?;
    }
    if let Some(lvl) = req.current_level {
        conn.execute(
            "UPDATE session_topic SET current_level = ?1 WHERE session_id = ?2 AND topic_id = ?3",
            params![lvl.clamp(1, 5), session_id, topic_id],
        )?;
    }
    if let Some(fs) = req.feeling_score {
        conn.execute(
            "UPDATE session_topic SET feeling_score = ?1 WHERE session_id = ?2 AND topic_id = ?3",
            params![fs.clamp(1, 10), session_id, topic_id],
        )?;
    }

    let detail = build_session_detail(&conn, &session_id)?;
    Ok(Json(detail))
}

async fn get_business_assessment(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let res = conn.query_row(
        "SELECT domain_slug, project_name, main_entity, candidate_role, stage_scores_json,
                payment_checks_json, overall_score, confidence, notes, updated_at
         FROM business_assessment WHERE session_id = ?1",
        params![session_id],
        |r| {
            let st: String = r.get(4)?;
            let pc: String = r.get(5)?;
            Ok(json!({
                "exists": true,
                "domain_slug": r.get::<_, String>(0)?,
                "project_name": r.get::<_, String>(1)?,
                "main_entity": r.get::<_, String>(2)?,
                "candidate_role": r.get::<_, String>(3)?,
                "stage_scores": serde_json::from_str::<Value>(&st).unwrap_or(json!({})),
                "payment_checks": serde_json::from_str::<Value>(&pc).unwrap_or(json!({})),
                "overall_score": r.get::<_, Option<f64>>(6)?,
                "confidence": r.get::<_, String>(7)?,
                "notes": r.get::<_, String>(8)?,
                "updated_at": r.get::<_, String>(9)?,
            }))
        },
    );
    match res {
        Ok(v) => Ok(Json(v)),
        Err(_) => Ok(Json(json!({"exists": false}))),
    }
}

async fn save_business_assessment(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(req): Json<SaveBusinessAssessmentReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let mut all_scores: Vec<i32> = req
        .stage_scores
        .values()
        .copied()
        .filter(|v| (1..=6).contains(v))
        .collect();
    all_scores.extend(
        req.payment_checks
            .values()
            .copied()
            .filter(|v| (1..=6).contains(v)),
    );

    let overall = if all_scores.is_empty() {
        None
    } else {
        let sum: i32 = all_scores.iter().sum();
        Some(((sum as f64 / all_scores.len() as f64) * 100.0).round() / 100.0)
    };
    let confidence = if all_scores.len() >= 5 {
        "high"
    } else if all_scores.len() >= 3 {
        "medium"
    } else {
        "low"
    };

    let dom_id: Option<String> = conn
        .query_row(
            "SELECT id FROM domain_template WHERE slug = ?1",
            params![req.domain_slug],
            |r| r.get(0),
        )
        .ok();
    let now = now_iso();

    conn.execute(
        "INSERT INTO business_assessment
         (id, session_id, domain_template_id, domain_slug, project_name, main_entity, candidate_role,
          stage_scores_json, payment_checks_json, overall_score, confidence, notes, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
         ON CONFLICT(session_id) DO UPDATE SET
           domain_template_id = excluded.domain_template_id,
           domain_slug = excluded.domain_slug,
           project_name = excluded.project_name,
           main_entity = excluded.main_entity,
           candidate_role = excluded.candidate_role,
           stage_scores_json = excluded.stage_scores_json,
           payment_checks_json = excluded.payment_checks_json,
           overall_score = excluded.overall_score,
           confidence = excluded.confidence,
           notes = excluded.notes,
           updated_at = excluded.updated_at",
        params![
            new_id(),
            session_id,
            dom_id,
            req.domain_slug,
            req.project_name,
            req.main_entity,
            req.candidate_role,
            serde_json::to_string(&req.stage_scores)?,
            serde_json::to_string(&req.payment_checks)?,
            overall,
            confidence,
            req.notes,
            now
        ],
    )?;

    Ok(Json(json!({
        "overall_score": overall,
        "confidence": confidence,
        "updated_at": now
    })))
}

async fn get_sysdesign_assessment(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let res = conn.query_row(
        "SELECT scenario_title, rubric_scores_json, leadership_scores_json, system_design_score, leadership_score, notes, updated_at
         FROM system_design_assessment WHERE session_id = ?1",
        params![session_id],
        |r| {
            let rj: String = r.get(1)?;
            let lj: String = r.get(2)?;
            Ok(json!({
                "exists": true,
                "scenario_title": r.get::<_, String>(0)?,
                "rubric_scores": serde_json::from_str::<Value>(&rj).unwrap_or(json!({})),
                "leadership_scores": serde_json::from_str::<Value>(&lj).unwrap_or(json!({})),
                "system_design_score": r.get::<_, Option<f64>>(3)?,
                "leadership_score": r.get::<_, Option<f64>>(4)?,
                "notes": r.get::<_, String>(5)?,
                "updated_at": r.get::<_, String>(6)?,
            }))
        },
    );
    match res {
        Ok(v) => Ok(Json(v)),
        Err(_) => Ok(Json(json!({"exists": false}))),
    }
}

async fn save_sysdesign_assessment(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(req): Json<SaveSystemDesignReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let calc_mean = |m: &BTreeMap<String, i32>| -> Option<f64> {
        let vals: Vec<i32> = m
            .values()
            .copied()
            .filter(|v| (1..=6).contains(v))
            .collect();
        if vals.is_empty() {
            None
        } else {
            let s: i32 = vals.iter().sum();
            Some(((s as f64 / vals.len() as f64) * 100.0).round() / 100.0)
        }
    };
    let sd_score = calc_mean(&req.rubric_scores);
    let lead_score = calc_mean(&req.leadership_scores);
    let now = now_iso();

    conn.execute(
        "INSERT INTO system_design_assessment
         (id, session_id, scenario_title, rubric_scores_json, leadership_scores_json, system_design_score, leadership_score, notes, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
         ON CONFLICT(session_id) DO UPDATE SET
           scenario_title = excluded.scenario_title,
           rubric_scores_json = excluded.rubric_scores_json,
           leadership_scores_json = excluded.leadership_scores_json,
           system_design_score = excluded.system_design_score,
           leadership_score = excluded.leadership_score,
           notes = excluded.notes,
           updated_at = excluded.updated_at",
        params![
            new_id(),
            session_id,
            req.scenario_title,
            serde_json::to_string(&req.rubric_scores)?,
            serde_json::to_string(&req.leadership_scores)?,
            sd_score,
            lead_score,
            req.notes,
            now
        ],
    )?;

    Ok(Json(json!({
        "system_design_score": sd_score,
        "leadership_score": lead_score,
        "updated_at": now
    })))
}

async fn save_session_wrapup(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(req): Json<SaveSessionWrapupReq>,
) -> AppResult<Json<Value>> {
    if !req.final_recommendation.trim().is_empty() && req.final_rationale.trim().is_empty() {
        return Err(AppError::Validation(
            "Written rationale is mandatory when choosing a Final Recommendation".into(),
        ));
    }
    if let Some(f) = req.feeling_score {
        if !(1..=10).contains(&f) {
            return Err(AppError::Validation(
                "Interviewer Feeling Score must be between 1 and 10".into(),
            ));
        }
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let status = req.status.unwrap_or_else(|| {
        if req.final_recommendation.trim().is_empty() {
            "active".into()
        } else {
            "completed".into()
        }
    });
    let completed_at = if status == "completed" {
        Some(now_iso())
    } else {
        None
    };

    conn.execute(
        "UPDATE interview_session
         SET feeling_score = COALESCE(?1, feeling_score),
             final_recommendation = ?2,
             final_rationale = ?3,
             elapsed_sec = COALESCE(?4, elapsed_sec),
             status = ?5,
             completed_at = COALESCE(?6, completed_at)
         WHERE id = ?7",
        params![
            req.feeling_score,
            req.final_recommendation.trim(),
            req.final_rationale.trim(),
            req.elapsed_sec,
            status,
            completed_at,
            session_id
        ],
    )?;

    let report = compute_full_report(&conn, &session_id)?;
    conn.execute(
        "UPDATE interview_session SET recommended_role_level = ?1 WHERE id = ?2",
        params![report.scores.recommended_role_level, session_id],
    )?;

    // Save immutable score_snapshot
    conn.execute(
        "INSERT INTO score_snapshot
         (id, session_id, technical_score, business_score, system_design_score, leadership_score,
          problem_solving_score, communication_score, payload_json, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            new_id(),
            session_id,
            report.scores.technical_overall,
            report.scores.business_understanding,
            report.scores.system_design,
            report.scores.leadership,
            report.scores.problem_solving,
            report.scores.communication_separate,
            serde_json::to_string(&report.scores)?,
            now_iso()
        ],
    )?;

    Ok(Json(json!(report)))
}

async fn update_session_timer(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Json(req): Json<UpdateSessionTimerReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;

    let elapsed_sec = req.elapsed_sec.max(0);
    let paused_int = if req.timer_paused { 1 } else { 0 };
    let now = now_iso();

    if let Some(budget_min) = req.time_budget_min {
        let clamped_budget = budget_min.clamp(5, 240);
        conn.execute(
            "UPDATE interview_session
             SET elapsed_sec = ?1, timer_paused = ?2, timer_updated_at = ?3, time_budget_min = ?4
             WHERE id = ?5",
            params![elapsed_sec, paused_int, now, clamped_budget, session_id],
        )?;
    } else {
        conn.execute(
            "UPDATE interview_session
             SET elapsed_sec = ?1, timer_paused = ?2, timer_updated_at = ?3
             WHERE id = ?4",
            params![elapsed_sec, paused_int, now, session_id],
        )?;
    }

    let mut active_sq_time_spent_sec: Option<i32> = None;
    if let (Some(sq_id), Some(sq_sec)) = (req.active_sq_id.as_deref(), req.active_sq_time_spent_sec)
    {
        let clamped_sq = sq_sec.max(0);
        conn.execute(
            "UPDATE session_question SET time_spent_sec = ?1 WHERE id = ?2 AND session_id = ?3",
            params![clamped_sq, sq_id, session_id],
        )?;
        active_sq_time_spent_sec = Some(clamped_sq);
    }

    // Never auto-submit or change session status when time expires — interviewer retains full control!
    let (time_budget_min, status): (i32, String) = conn.query_row(
        "SELECT time_budget_min, status FROM interview_session WHERE id = ?1",
        params![session_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let (budget_sec, remaining_sec, overrun_sec, warning_level) =
        compute_timer_metrics(elapsed_sec, time_budget_min);

    Ok(Json(json!({
        "session_id": session_id,
        "status": status,
        "elapsed_sec": elapsed_sec,
        "time_budget_min": time_budget_min,
        "budget_sec": budget_sec,
        "remaining_sec": remaining_sec,
        "overrun_sec": overrun_sec,
        "warning_level": warning_level,
        "timer_paused": req.timer_paused,
        "timer_updated_at": now,
        "active_sq_time_spent_sec": active_sq_time_spent_sec
    })))
}

async fn get_session_report(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
) -> AppResult<Json<FullReportPayload>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let payload = compute_full_report(&conn, &session_id)?;
    Ok(Json(payload))
}

#[derive(Debug, Deserialize)]
struct ReportExportQuery {
    #[serde(default = "default_md")]
    format: String, // md | html | json | csv
    #[serde(default = "default_en")]
    lang: String, // en | ar
    token: Option<String>,
}
fn default_md() -> String {
    "md".into()
}
fn default_en() -> String {
    "en".into()
}

async fn export_session_report(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(session_id): Path<String>,
    Query(q): Query<ReportExportQuery>,
) -> AppResult<impl IntoResponse> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, q.token.as_deref())?;
    ensure_session_tenant(&conn, &session_id, &auth.company_id)?;
    let payload = compute_full_report(&conn, &session_id)?;

    let (mime, ext, content) = match q.format.to_lowercase().as_str() {
        "html" => (
            "text/html; charset=utf-8",
            "html",
            render_html_report(&payload, &q.lang),
        ),
        "json" => (
            "application/json; charset=utf-8",
            "json",
            serde_json::to_string_pretty(&payload)?,
        ),
        "csv" => (
            "text/csv; charset=utf-8",
            "csv",
            render_csv_report(&payload)?,
        ),
        _ => (
            "text/markdown; charset=utf-8",
            "md",
            render_markdown_report(&payload, &q.lang),
        ),
    };

    conn.execute(
        "INSERT INTO report_export (id, session_id, format, lang, content, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![new_id(), session_id, ext, q.lang, content, now_iso()],
    )?;

    let mut headers = HeaderMap::new();
    headers.insert(header::CONTENT_TYPE, mime.parse().unwrap());
    if ext != "html" {
        headers.insert(
            header::CONTENT_DISPOSITION,
            format!(
                "attachment; filename=\"interview-report-{}-{}.{ext}\"",
                &payload.session_id[..8.min(payload.session_id.len())],
                q.lang
            )
            .parse()
            .unwrap(),
        );
    }
    Ok((StatusCode::OK, headers, content))
}

fn compute_full_report(conn: &Connection, session_id: &str) -> AppResult<FullReportPayload> {
    type ReportHeaderRow = (
        String,
        String,
        String,
        Option<String>,
        i32,
        Option<i32>,
        String,
        String,
        String,
        String,
    );
    let (
        cand_name,
        target_role,
        started_at,
        completed_at,
        elapsed_sec,
        feeling,
        rec,
        rat,
        interviewer_name,
        company_name,
    ): ReportHeaderRow = conn
        .query_row(
            "SELECT c.display_name, s.target_role, s.started_at, s.completed_at, s.elapsed_sec,
                    s.feeling_score, s.final_recommendation, s.final_rationale,
                    COALESCE(i.display_name, 'Interviewer'), COALESCE(co.name, 'Acme Engineering')
             FROM interview_session s
             JOIN candidate c ON c.id = s.candidate_id
             LEFT JOIN interviewer i ON i.id = s.interviewer_id
             LEFT JOIN company co ON co.id = s.company_id
             WHERE s.id = ?1",
            params![session_id],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                    r.get(6)?,
                    r.get(7)?,
                    r.get(8)?,
                    r.get(9)?,
                ))
            },
        )
        .map_err(|_| AppError::NotFound(format!("Session '{session_id}' not found")))?;

    let session_co: String = conn
        .query_row(
            "SELECT company_id FROM interview_session WHERE id = ?1",
            params![session_id],
            |r| r.get(0),
        )
        .unwrap_or_else(|_| "default-company".to_string());
    let settings_map = load_settings_map(conn, &session_co)?;
    let thresholds = ScoringThresholds::from_map(&settings_map);

    let mut topic_weights: BTreeMap<String, (String, String, f64)> = BTreeMap::new();
    let mut t_stmt = conn.prepare(
        "SELECT t.slug, t.name_en, t.name_ar, st.weight
         FROM session_topic st JOIN topic t ON t.id = st.topic_id
         WHERE st.session_id = ?1 ORDER BY st.display_order",
    )?;
    for row in t_stmt
        .query_map(params![session_id], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, f64>(3)?,
            ))
        })?
        .flatten()
    {
        topic_weights.insert(row.0, (row.1, row.2, row.3));
    }

    let mut a_stmt = conn.prepare(
        "SELECT ae.id, COALESCE(sq.question_id, 'ADHOC-' || sq.display_order),
                t.slug, t.name_en, t.name_ar, sq.snapshot_json,
                ae.outcome, ae.score, ae.practical_rating, ae.problem_solving_rating,
                ae.depth_rating, ae.communication_rating, ae.memorization_flag,
                ae.twist_asked, ae.twist_passed, ae.notes,
                ae.evidence_quote, ae.misconception, ae.next_validation
         FROM session_question sq
         JOIN topic t ON t.id = sq.topic_id
         JOIN answer_evaluation ae ON ae.session_question_id = sq.id
         WHERE sq.session_id = ?1
         ORDER BY sq.display_order ASC",
    )?;

    struct RawAnswerRow {
        eval_id: String,
        question_id: String,
        topic_slug: String,
        topic_name_en: String,
        topic_name_ar: String,
        snap_json: String,
        outcome: String,
        score: i32,
        practical_rating: Option<i32>,
        problem_solving_rating: Option<i32>,
        depth_rating: Option<i32>,
        communication_rating: Option<i32>,
        memorization_flag: String,
        twist_asked: bool,
        twist_passed: Option<bool>,
        notes: String,
        evidence_quote: String,
        misconception: String,
        next_validation: String,
    }

    let raw_answers: Vec<RawAnswerRow> = a_stmt
        .query_map(params![session_id], |r| {
            Ok(RawAnswerRow {
                eval_id: r.get(0)?,
                question_id: r.get(1)?,
                topic_slug: r.get(2)?,
                topic_name_en: r.get(3)?,
                topic_name_ar: r.get(4)?,
                snap_json: r.get(5)?,
                outcome: r.get(6)?,
                score: r.get(7)?,
                practical_rating: r.get(8)?,
                problem_solving_rating: r.get(9)?,
                depth_rating: r.get(10)?,
                communication_rating: r.get(11)?,
                memorization_flag: r.get(12)?,
                twist_asked: r.get::<_, i32>(13)? != 0,
                twist_passed: r.get::<_, Option<i32>>(14)?.map(|x| x != 0),
                notes: r.get(15)?,
                evidence_quote: r.get(16)?,
                misconception: r.get(17)?,
                next_validation: r.get(18)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut answers = Vec::with_capacity(raw_answers.len());
    for row in raw_answers {
        let snap: Value = serde_json::from_str(&row.snap_json).unwrap_or(json!({}));
        let mut k_stmt = conn.prepare(
            "SELECT kp_code, status FROM answer_knowledge_point_result
             WHERE answer_evaluation_id = ?1",
        )?;
        let mut hit_kps = Vec::new();
        let mut missed = Vec::new();
        for pair in k_stmt
            .query_map(params![row.eval_id], |r| {
                Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
            })?
            .flatten()
        {
            if pair.1 == "hit" {
                hit_kps.push(pair.0);
            } else if pair.1 == "missed" {
                missed.push(pair.0);
            }
        }

        answers.push(ScoredAnswerInput {
            question_id: row.question_id,
            question_en: snap["en"]["question"].as_str().unwrap_or("").to_string(),
            question_ar: snap["ar"]["question"].as_str().unwrap_or("").to_string(),
            topic_slug: row.topic_slug,
            topic_name_en: row.topic_name_en,
            topic_name_ar: row.topic_name_ar,
            subtopic_slug: snap["subtopic"].as_str().unwrap_or("general").to_string(),
            level: snap["level"].as_i64().unwrap_or(2) as i32,
            outcome: row.outcome,
            score: row.score,
            practical_rating: row.practical_rating,
            problem_solving_rating: row.problem_solving_rating,
            depth_rating: row.depth_rating,
            communication_rating: row.communication_rating,
            memorization_flag: row.memorization_flag,
            twist_asked: row.twist_asked,
            twist_passed: row.twist_passed,
            hit_kps,
            missed_kps: missed,
            notes: row.notes,
            evidence_quote: row.evidence_quote,
            misconception: row.misconception,
            next_validation: row.next_validation,
        });
    }

    let (biz_mod, business_notes) = match conn.query_row(
        "SELECT overall_score, confidence, notes FROM business_assessment WHERE session_id = ?1",
        params![session_id],
        |r| {
            Ok((
                r.get::<_, Option<f64>>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    ) {
        Ok((Some(s), c, n)) => (Some((s, c)), n),
        Ok((None, _, n)) => (None, n),
        Err(_) => (None, String::new()),
    };

    let (sd_mod, lead_mod, sysdesign_notes) = match conn.query_row(
        "SELECT system_design_score, leadership_score, notes FROM system_design_assessment WHERE session_id = ?1",
        params![session_id],
        |r| {
            Ok((
                r.get::<_, Option<f64>>(0)?,
                r.get::<_, Option<f64>>(1)?,
                r.get::<_, String>(2)?,
            ))
        },
    ) {
        Ok((sd, ld, n)) => (sd, ld, n),
        Err(_) => (None, None, String::new()),
    };

    let scores = compute_session_scores(
        &answers,
        &topic_weights,
        biz_mod,
        sd_mod,
        lead_mod,
        feeling,
        &rec,
        &thresholds,
    );

    Ok(FullReportPayload {
        session_id: session_id.to_string(),
        company_name,
        interviewer_name,
        candidate_name: cand_name,
        target_role,
        started_at,
        completed_at,
        elapsed_sec,
        final_recommendation: rec,
        final_rationale: rat,
        scores,
        answers,
        business_notes,
        sysdesign_notes,
    })
}

async fn get_settings(State(pool): State<DbPool>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let settings = load_settings_map(&conn, &auth.company_id)?;
    Ok(Json(json!({
        "settings": settings,
        "formulas": {
            "topic_score": "Plain unweighted mean of demonstrated answer scores in topic: sum(score_i)/n, displayed alongside Ceiling (max level with score >= 4).",
            "technical_overall": "Role-weighted mean of technical topic scores: sum(weight_t * mean_t) / sum(weight_t). Communication and Feeling Score are NEVER included.",
            "confidence_high": "n >= confidence_high_min_answers across >= confidence_high_min_levels distinct levels, 0 memorization flags, and max(score)-min(score) <= confidence_high_max_spread.",
            "confidence_low": "n <= confidence_low_max_answers OR any unresolved memorization flag.",
            "divergence_notice": "Triggered neutrally when (Feeling >= divergence_high_feeling AND Technical < divergence_low_tech) OR (Feeling <= divergence_low_feeling AND Technical > divergence_high_tech)."
        }
    })))
}

async fn update_settings(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(map): Json<BTreeMap<String, String>>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_SETTINGS_MANAGE)?;
    let now = now_iso();
    for (k, v) in &map {
        conn.execute(
            "INSERT INTO company_setting (company_id, setting_key, setting_value, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(company_id, setting_key) DO UPDATE SET setting_value = excluded.setting_value, updated_at = excluded.updated_at",
            params![auth.company_id, k, v, now],
        )?;
    }
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "SETTINGS_UPDATED",
        "settings",
        Some(&auth.company_id),
        &format!("Updated {} tenant threshold settings", map.len()),
    );
    Ok(Json(json!({"updated": map.len()})))
}

fn load_settings_map(conn: &Connection, company_id: &str) -> AppResult<BTreeMap<String, String>> {
    let mut map = BTreeMap::new();
    let mut stmt = conn.prepare("SELECT setting_key, setting_value FROM app_setting")?;
    for r in stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .flatten()
    {
        map.insert(r.0, r.1);
    }
    let mut cstmt = conn
        .prepare("SELECT setting_key, setting_value FROM company_setting WHERE company_id = ?1")?;
    for r in cstmt
        .query_map(params![company_id], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })?
        .flatten()
    {
        map.insert(r.0, r.1);
    }
    Ok(map)
}

fn sanitize_slug(s: &str) -> String {
    s.trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|x| !x.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

#[allow(dead_code)]
#[derive(Serialize)]
struct DummyKeep;

/* ==========================================================================
PHASE 1 P0-A: JOB DESCRIPTION -> INTERVIEW BLUEPRINT + GAP DETECTOR
========================================================================== */

async fn list_blueprints(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<Value>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT id, title, target_role, raw_jd_text, competencies_json, suggested_plan_json, gaps_json,
                analysis_mode, ai_powered, ai_provider, ai_model, prompt_version, ai_insights_json,
                created_at, updated_at
         FROM jd_blueprint
         WHERE company_id = ?1
         ORDER BY created_at DESC LIMIT 30",
    )?;
    let list: Vec<Value> = stmt
        .query_map(params![auth.company_id], |r| {
            let comps: Value = serde_json::from_str(&r.get::<_, String>(4)?).unwrap_or(json!([]));
            let plan: Value = serde_json::from_str(&r.get::<_, String>(5)?).unwrap_or(json!({}));
            let gaps: Value = serde_json::from_str(&r.get::<_, String>(6)?).unwrap_or(json!([]));
            let insights: Value =
                serde_json::from_str(&r.get::<_, String>(12)?).unwrap_or(json!({}));
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "title": r.get::<_, String>(1)?,
                "target_role": r.get::<_, String>(2)?,
                "raw_jd_text": r.get::<_, String>(3)?,
                "competencies": comps,
                "suggested_plan": plan,
                "gaps": gaps,
                "analysis_mode": r.get::<_, String>(7)?,
                "ai_powered": r.get::<_, i64>(8)? != 0,
                "ai_provider": r.get::<_, String>(9)?,
                "ai_model": r.get::<_, String>(10)?,
                "prompt_version": r.get::<_, String>(11)?,
                "ai_insights": insights,
                "created_at": r.get::<_, String>(13)?,
                "updated_at": r.get::<_, Option<String>>(14)?,
            }))
        })?
        .flatten()
        .collect();
    Ok(Json(list))
}

async fn analyze_jd_blueprint(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<AnalyzeJdReq>,
) -> AppResult<Json<Value>> {
    if req.raw_jd_text.trim().is_empty() {
        return Err(AppError::Validation(
            "Job description text is required".into(),
        ));
    }
    let (auth, bank, ai_cfg) = {
        let conn = pool.conn.lock().unwrap();
        let auth = crate::iam::authenticate(&conn, &headers, None)?;
        crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
        let bank = load_questions_for_company(&conn, &auth.company_id, false)?;
        let ai_cfg = crate::ai::load_company_ai_config(&conn, &auth.company_id)?;
        (auth, bank, ai_cfg)
    };

    // Always run deterministic Question Bank coverage validation as fallback ground truth
    let det_analysis =
        crate::blueprint::analyze_job_description(&req.raw_jd_text, Some(&req.target_role), &bank);

    let prompt_version = crate::blueprint::JD_BLUEPRINT_PROMPT_VERSION;
    let mut final_analysis = det_analysis;
    let mut ai_powered = false;
    let mut analysis_mode = "deterministic_fallback".to_string();
    let mut ai_notice = String::new();
    let mut ai_insights: Option<Value> = None;

    if ai_cfg.is_enabled() {
        let sys = "You are a Principal Engineering Hiring Architect. Analyze the Job Description to produce a structured technical interview blueprint. \
                   NEVER invent question IDs. Return ONLY strict JSON with keys: \
                   {\"estimated_seniority\": \"junior\"|\"backend\"|\"senior\"|\"lead\"|\"architect\", \
                    \"technologies\": [string], \"domain_requirements\": [string], \
                    \"key_responsibilities\": [string], \"preferred_competencies\": [string], \
                    \"required_competencies\": [{\"name\": string, \"topic_slug\": string, \"depth_level_1_to_5\": number, \"weight\": number, \"why_included\": string, \"practical_expectation\": string}]}";
        let usr = format!(
            "Requested Target Role: {}\nJob Description:\n{}",
            req.target_role,
            req.raw_jd_text.trim()
        );
        match crate::ai::invoke_json_completion(&ai_cfg, sys, &usr).await {
            Ok(mut parsed) => {
                // Strip any AI-invented question ID fields so hallucinated IDs are never echoed or persisted
                if let Some(obj) = parsed.as_object_mut() {
                    obj.remove("question_ids");
                    obj.remove("sample_question_ids");
                    obj.remove("sample_question_id");
                    if let Some(arr) = obj
                        .get_mut("required_competencies")
                        .and_then(|v| v.as_array_mut())
                    {
                        for item in arr {
                            if let Some(iobj) = item.as_object_mut() {
                                iobj.remove("question_ids");
                                iobj.remove("sample_question_ids");
                                iobj.remove("sample_question_id");
                            }
                        }
                    }
                }
                match crate::blueprint::normalize_and_merge_ai_blueprint(
                    &parsed,
                    Some(&req.target_role),
                    &bank,
                ) {
                    Ok(validated_ai_bp) => {
                        final_analysis = validated_ai_bp;
                        ai_powered = true;
                        analysis_mode = "ai_plus_deterministic_validation".to_string();
                        ai_insights = Some(parsed);
                    }
                    Err(schema_err) => {
                        ai_notice = format!(
                            "AI response failed schema validation ({schema_err}). Showing deterministic Question Bank coverage validation."
                        );
                    }
                }
            }
            Err(e) => {
                ai_notice = format!(
                    "AI provider ({}) unavailable: {}. Showing deterministic Question Bank coverage validation only.",
                    ai_cfg.provider, e
                );
            }
        }
    } else {
        ai_notice = "AI provider is disabled. Showing deterministic Question Bank coverage validation only. Configure Ollama / OpenAI / Gemini in Settings -> AI Provider for AI JD interpretation.".into();
    }

    let title = if req.title.trim().is_empty() {
        format!("{} Blueprint", final_analysis.detected_role.to_uppercase())
    } else {
        req.title.trim().to_string()
    };

    let mut saved_id: Option<String> = None;
    let now = now_iso();
    if req.save {
        let id = new_id();
        let conn = pool.conn.lock().unwrap();
        let insights_str = serde_json::to_string(&ai_insights.clone().unwrap_or(json!({})))?;
        conn.execute(
            "INSERT INTO jd_blueprint
             (id, company_id, created_by, title, target_role, raw_jd_text, competencies_json, suggested_plan_json, gaps_json,
              analysis_mode, ai_powered, ai_provider, ai_model, prompt_version, ai_insights_json, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?16)",
            params![
                id,
                auth.company_id,
                auth.user_id,
                title,
                final_analysis.detected_role,
                req.raw_jd_text.trim(),
                serde_json::to_string(&final_analysis.competencies)?,
                serde_json::to_string(&final_analysis.suggested_plan)?,
                serde_json::to_string(&final_analysis.gaps)?,
                analysis_mode,
                if ai_powered { 1 } else { 0 },
                if ai_powered { ai_cfg.provider.as_str() } else { "" },
                if ai_powered { ai_cfg.model.as_str() } else { "" },
                prompt_version,
                insights_str,
                now
            ],
        )?;
        crate::iam::record_audit(
            &conn,
            &auth.company_id,
            Some(&auth.user_id),
            &auth.name,
            &auth.role,
            "BLUEPRINT_CREATED",
            "jd_blueprint",
            Some(&id),
            &format!(
                "Generated JD blueprint '{}' (mode={}, prompt={}, {}% bank coverage, {} gap(s))",
                title,
                analysis_mode,
                prompt_version,
                final_analysis.coverage_score_pct,
                final_analysis.gaps.len()
            ),
        );
        saved_id = Some(id);
    }

    Ok(Json(json!({
        "id": saved_id,
        "title": title,
        "detected_role": final_analysis.detected_role,
        "coverage_score_pct": final_analysis.coverage_score_pct,
        "ai_powered": ai_powered,
        "analysis_mode": analysis_mode,
        "ai_provider": if ai_powered { ai_cfg.provider } else { String::new() },
        "ai_model": if ai_powered { ai_cfg.model } else { String::new() },
        "prompt_version": prompt_version,
        "ai_notice": ai_notice,
        "ai_insights": ai_insights,
        "competencies": final_analysis.competencies,
        "gaps": final_analysis.gaps,
        "suggested_plan": final_analysis.suggested_plan,
        "created_at": now
    })))
}

async fn update_blueprint(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(mut req): Json<UpdateBlueprintReq>,
) -> AppResult<Json<Value>> {
    if req.title.trim().is_empty() {
        return Err(AppError::Validation("Blueprint title is required".into()));
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;

    let exists: i64 = conn.query_row(
        "SELECT COUNT(*) FROM jd_blueprint WHERE id = ?1 AND company_id = ?2",
        params![id, auth.company_id],
        |r| r.get(0),
    )?;
    if exists == 0 {
        return Err(AppError::NotFound(format!("Blueprint '{id}' not found")));
    }

    // Validate all referenced sample question IDs against active questions visible to this company
    let active_bank = load_questions_for_company(&conn, &auth.company_id, false)?;
    let valid_qids: std::collections::HashSet<&str> =
        active_bank.iter().map(|q| q.id.as_str()).collect();

    for t in &mut req.suggested_plan.topics {
        t.start_level = t.start_level.clamp(1, 5);
        t.weight = t.weight.clamp(0.2, 5.0);
        if let Some(ref qid) = t.sample_question_id {
            if !qid.trim().is_empty() && !valid_qids.contains(qid.as_str()) {
                return Err(AppError::Validation(format!(
                    "Invalid or unavailable sample question ID '{qid}'"
                )));
            }
        }
    }
    for qid in &req.suggested_plan.sample_question_ids {
        if !valid_qids.contains(qid.as_str()) {
            return Err(AppError::Validation(format!(
                "Invalid or unavailable sample question ID '{qid}'"
            )));
        }
    }

    let now = now_iso();
    let plan_json = serde_json::to_string(&req.suggested_plan)?;
    if let Some(ref gaps) = req.gaps {
        conn.execute(
            "UPDATE jd_blueprint
             SET title = ?1, target_role = ?2, suggested_plan_json = ?3, gaps_json = ?4, updated_at = ?5
             WHERE id = ?6 AND company_id = ?7",
            params![
                req.title.trim(),
                req.target_role.trim().to_lowercase(),
                plan_json,
                serde_json::to_string(gaps)?,
                now,
                id,
                auth.company_id
            ],
        )?;
    } else {
        conn.execute(
            "UPDATE jd_blueprint
             SET title = ?1, target_role = ?2, suggested_plan_json = ?3, updated_at = ?4
             WHERE id = ?5 AND company_id = ?6",
            params![
                req.title.trim(),
                req.target_role.trim().to_lowercase(),
                plan_json,
                now,
                id,
                auth.company_id
            ],
        )?;
    }
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "BLUEPRINT_UPDATED",
        "jd_blueprint",
        Some(&id),
        &format!(
            "Interviewer reviewed and updated blueprint '{}'",
            req.title.trim()
        ),
    );
    Ok(Json(json!({
        "id": id,
        "title": req.title.trim(),
        "target_role": req.target_role.trim().to_lowercase(),
        "suggested_plan": req.suggested_plan,
        "updated_at": now
    })))
}

async fn delete_blueprint(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
    let deleted = conn.execute(
        "DELETE FROM jd_blueprint WHERE id = ?1 AND company_id = ?2",
        params![id, auth.company_id],
    )?;
    if deleted == 0 {
        return Err(AppError::NotFound(format!("Blueprint '{id}' not found")));
    }
    Ok(Json(json!({ "deleted": id })))
}

/* ==========================================================================
PHASE 1 P0-C: INTERVIEWER CALIBRATION ANALYTICS
========================================================================== */

async fn get_calibration_analytics(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Query(q): Query<AnalyticsQuery>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let allowed_ids: Vec<String> = auth
        .allowed_companies
        .iter()
        .map(|c| c.company_id.clone())
        .collect();

    let target_ids: Vec<String> = match q.company_id.as_deref().map(|s| s.trim()) {
        Some(s) if s.eq_ignore_ascii_case("all") => allowed_ids.clone(),
        Some(cid) if !cid.is_empty() => {
            if !allowed_ids.iter().any(|x| x == cid) {
                return Err(AppError::Forbidden(
                    "You do not have access to this company".into(),
                ));
            }
            vec![cid.to_string()]
        }
        _ => vec![auth.company_id.clone()],
    };

    let placeholders = (0..target_ids.len())
        .map(|i| format!("?{}", i + 1))
        .collect::<Vec<_>>()
        .join(", ");
    let params_ref: Vec<&dyn rusqlite::ToSql> = target_ids
        .iter()
        .map(|s| s as &dyn rusqlite::ToSql)
        .collect();

    let mut stmt = conn.prepare(&format!(
        "SELECT s.interviewer_id, COALESCE(i.display_name, 'Interviewer'),
                COALESCE(c.name, 'Company'), t.slug, t.name_en,
                ae.score, ae.memorization_flag, s.id
         FROM answer_evaluation ae
         JOIN session_question sq ON sq.id = ae.session_question_id
         JOIN interview_session s ON s.id = sq.session_id
         JOIN topic t ON t.id = sq.topic_id
         LEFT JOIN interviewer i ON i.id = s.interviewer_id
         LEFT JOIN company c ON c.id = s.company_id
         WHERE s.company_id IN ({placeholders}) AND UPPER(ae.outcome) != 'NO_ANSWER'"
    ))?;

    struct EvalSample {
        iv_id: String,
        iv_name: String,
        co_name: String,
        topic_slug: String,
        topic_name: String,
        score: f64,
        memo_flagged: bool,
        session_id: String,
    }

    let samples: Vec<EvalSample> = stmt
        .query_map(params_ref.as_slice(), |r| {
            let memo: String = r.get(6)?;
            Ok(EvalSample {
                iv_id: r.get(0)?,
                iv_name: r.get(1)?,
                co_name: r.get(2)?,
                topic_slug: r.get(3)?,
                topic_name: r.get(4)?,
                score: r.get::<_, i32>(5)? as f64,
                memo_flagged: memo != "none" && !memo.is_empty(),
                session_id: r.get(7)?,
            })
        })?
        .flatten()
        .collect();

    let overall_mean = if samples.is_empty() {
        0.0
    } else {
        samples.iter().map(|s| s.score).sum::<f64>() / samples.len() as f64
    };

    // Group by interviewer
    type InterviewerCalAcc = (
        String,
        String,
        Vec<f64>,
        std::collections::HashSet<String>,
        usize,
    );
    let mut by_iv: BTreeMap<String, InterviewerCalAcc> = BTreeMap::new();
    // Group by topic -> interviewer -> scores
    let mut by_topic: BTreeMap<String, (String, BTreeMap<String, Vec<f64>>)> = BTreeMap::new();

    for s in &samples {
        let entry = by_iv.entry(s.iv_id.clone()).or_insert_with(|| {
            (
                s.iv_name.clone(),
                s.co_name.clone(),
                Vec::new(),
                std::collections::HashSet::new(),
                0,
            )
        });
        entry.2.push(s.score);
        entry.3.insert(s.session_id.clone());
        if s.memo_flagged {
            entry.4 += 1;
        }

        let t_entry = by_topic
            .entry(s.topic_slug.clone())
            .or_insert_with(|| (s.topic_name.clone(), BTreeMap::new()));
        t_entry
            .1
            .entry(s.iv_name.clone())
            .or_default()
            .push(s.score);
    }

    let mut interviewers = Vec::new();
    for (iv_id, (name, co_name, scores, sessions, memo_cnt)) in by_iv {
        let n = scores.len() as f64;
        let mean = scores.iter().sum::<f64>() / n;
        let var = scores.iter().map(|x| (x - mean).powi(2)).sum::<f64>() / n;
        let std_dev = var.sqrt();
        let delta = mean - overall_mean;
        let tendency = if scores.len() < 2 {
            "Insufficient Data"
        } else if delta <= -0.45 {
            "Strict"
        } else if delta >= 0.45 {
            "Lenient"
        } else {
            "Balanced"
        };
        interviewers.push(json!({
            "interviewer_id": iv_id,
            "interviewer_name": name,
            "company_name": co_name,
            "sessions_count": sessions.len(),
            "evaluated_count": scores.len(),
            "mean_score": (mean * 100.0).round() / 100.0,
            "std_dev": (std_dev * 100.0).round() / 100.0,
            "delta_from_mean": (delta * 100.0).round() / 100.0,
            "tendency": tendency,
            "memorization_catches": memo_cnt
        }));
    }

    let mut topic_consistency = Vec::new();
    for (slug, (tname, iv_map)) in by_topic {
        let means: Vec<(String, f64)> = iv_map
            .into_iter()
            .map(|(iv, sc)| {
                let m = sc.iter().sum::<f64>() / sc.len() as f64;
                (iv, (m * 100.0).round() / 100.0)
            })
            .collect();
        let min_m = means.iter().map(|x| x.1).fold(f64::INFINITY, f64::min);
        let max_m = means.iter().map(|x| x.1).fold(f64::NEG_INFINITY, f64::max);
        let spread = if means.len() >= 2 {
            ((max_m - min_m) * 100.0).round() / 100.0
        } else {
            0.0
        };
        topic_consistency.push(json!({
            "topic_slug": slug,
            "topic_name": tname,
            "interviewer_count": means.len(),
            "spread": spread,
            "needs_calibration": spread >= 1.0,
            "breakdown": means.into_iter().map(|(iv, m)| json!({"interviewer": iv, "mean": m})).collect::<Vec<_>>()
        }));
    }

    Ok(Json(json!({
        "company_mean": (overall_mean * 100.0).round() / 100.0,
        "total_evaluated_answers": samples.len(),
        "interviewers": interviewers,
        "topic_consistency": topic_consistency,
        "guidance": "Calibration metrics are designed for rubric alignment and coaching—never to penalize interviewers. Differences may reflect candidate cohorts as well as scoring strictness."
    })))
}

/* ==========================================================================
PHASE 1 P0-D: MULTI-INTERVIEWER PANEL & BLIND HIRING DEBRIEF
========================================================================== */

async fn list_panels(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<Value>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT p.id, p.candidate_id, c.display_name, p.title, p.target_role, p.status,
                p.final_decision, p.created_at,
                (SELECT COUNT(*) FROM panel_assignment pa WHERE pa.panel_id = p.id),
                (SELECT COUNT(*) FROM panel_assignment pa WHERE pa.panel_id = p.id AND pa.status = 'submitted')
         FROM panel_interview p
         JOIN candidate c ON c.id = p.candidate_id
         WHERE p.company_id = ?1
         ORDER BY p.created_at DESC",
    )?;
    let list: Vec<Value> = stmt
        .query_map(params![auth.company_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "candidate_id": r.get::<_, String>(1)?,
                "candidate_name": r.get::<_, String>(2)?,
                "title": r.get::<_, String>(3)?,
                "target_role": r.get::<_, String>(4)?,
                "status": r.get::<_, String>(5)?,
                "final_decision": r.get::<_, String>(6)?,
                "created_at": r.get::<_, String>(7)?,
                "panelist_count": r.get::<_, i64>(8)?,
                "submitted_count": r.get::<_, i64>(9)?,
            }))
        })?
        .flatten()
        .collect();
    Ok(Json(list))
}

async fn create_panel(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<CreatePanelReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;

    if req.title.trim().is_empty() || req.assignments.is_empty() {
        return Err(AppError::Validation(
            "Panel title and at least one assigned interviewer are required".into(),
        ));
    }
    let cand_ok: i64 = conn.query_row(
        "SELECT COUNT(*) FROM candidate WHERE id = ?1 AND company_id = ?2",
        params![req.candidate_id, auth.company_id],
        |r| r.get(0),
    )?;
    if cand_ok == 0 {
        return Err(AppError::NotFound(
            "Candidate not found in this company".into(),
        ));
    }

    let panel_id = new_id();
    let now = now_iso();
    conn.execute(
        "INSERT INTO panel_interview (id, company_id, candidate_id, title, target_role, status, created_by, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 'open', ?6, ?7)",
        params![
            panel_id,
            auth.company_id,
            req.candidate_id,
            req.title.trim(),
            req.target_role.trim().to_lowercase(),
            auth.user_id,
            now
        ],
    )?;

    for a in &req.assignments {
        conn.execute(
            "INSERT OR IGNORE INTO panel_assignment (id, panel_id, interviewer_id, focus_area, topic_slugs_json, status)
             VALUES (?1, ?2, ?3, ?4, ?5, 'pending')",
            params![
                new_id(),
                panel_id,
                a.interviewer_id,
                a.focus_area.trim(),
                serde_json::to_string(&a.topic_slugs)?
            ],
        )?;
    }

    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "PANEL_CREATED",
        "panel_interview",
        Some(&panel_id),
        &format!(
            "Created panel '{}' with {} interviewer(s)",
            req.title.trim(),
            req.assignments.len()
        ),
    );

    build_panel_detail_json(&conn, &panel_id, &auth)
}

async fn get_panel_detail(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(panel_id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    build_panel_detail_json(&conn, &panel_id, &auth)
}

fn build_panel_detail_json(
    conn: &Connection,
    panel_id: &str,
    auth: &crate::iam::AuthUser,
) -> AppResult<Json<Value>> {
    let panel = conn
        .query_row(
            "SELECT p.id, p.candidate_id, c.display_name, p.title, p.target_role, p.status,
                    p.final_decision, p.final_summary, p.created_at, p.closed_at
             FROM panel_interview p
             JOIN candidate c ON c.id = p.candidate_id
             WHERE p.id = ?1 AND p.company_id = ?2",
            params![panel_id, auth.company_id],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                    r.get::<_, String>(8)?,
                    r.get::<_, Option<String>>(9)?,
                ))
            },
        )
        .map_err(|_| AppError::NotFound(format!("Panel '{panel_id}' not found")))?;

    let mut stmt = conn.prepare(
        "SELECT pa.id, pa.interviewer_id, COALESCE(i.display_name, 'Interviewer'),
                pa.focus_area, pa.topic_slugs_json, pa.session_id, pa.status,
                pa.score_summary, pa.recommendation, pa.rationale, pa.submitted_at
         FROM panel_assignment pa
         LEFT JOIN interviewer i ON i.id = pa.interviewer_id
         WHERE pa.panel_id = ?1
         ORDER BY pa.id ASC",
    )?;

    struct AssignRow {
        id: String,
        interviewer_id: String,
        interviewer_name: String,
        focus_area: String,
        topic_slugs: Vec<String>,
        session_id: Option<String>,
        status: String,
        score_summary: Option<f64>,
        recommendation: String,
        rationale: String,
        submitted_at: Option<String>,
    }

    let rows: Vec<AssignRow> = stmt
        .query_map(params![panel_id], |r| {
            let tj: String = r.get(4)?;
            Ok(AssignRow {
                id: r.get(0)?,
                interviewer_id: r.get(1)?,
                interviewer_name: r.get(2)?,
                focus_area: r.get(3)?,
                topic_slugs: serde_json::from_str(&tj).unwrap_or_default(),
                session_id: r.get(5)?,
                status: r.get(6)?,
                score_summary: r.get(7)?,
                recommendation: r.get(8)?,
                rationale: r.get(9)?,
                submitted_at: r.get(10)?,
            })
        })?
        .flatten()
        .collect();

    // Server-side Blindness Rule:
    // If the signed-in user is assigned to this panel and has NOT submitted yet, mask other panelists' evaluations!
    let my_assignment = rows.iter().find(|r| r.interviewer_id == auth.user_id);
    let viewer_must_be_blind = panel.5 == "open"
        && my_assignment
            .map(|m| m.status != "submitted")
            .unwrap_or(false);

    let mut submitted_scores = Vec::new();
    let assignments_json: Vec<Value> = rows
        .iter()
        .map(|r| {
            let is_mine = r.interviewer_id == auth.user_id;
            let masked = viewer_must_be_blind && !is_mine && r.status == "submitted";
            if !masked {
                if let Some(sc) = r.score_summary {
                    submitted_scores.push(sc);
                }
            }
            json!({
                "id": r.id,
                "interviewer_id": r.interviewer_id,
                "interviewer_name": r.interviewer_name,
                "focus_area": r.focus_area,
                "topic_slugs": r.topic_slugs,
                "session_id": r.session_id,
                "status": r.status,
                "is_mine": is_mine,
                "masked": masked,
                "score_summary": if masked { None } else { r.score_summary },
                "recommendation": if masked { "HIDDEN_UNTIL_YOU_SUBMIT".to_string() } else { r.recommendation.clone() },
                "rationale": if masked { "Blind evaluation active: submit your independent assessment to reveal peer feedback.".to_string() } else { r.rationale.clone() },
                "submitted_at": r.submitted_at,
            })
        })
        .collect();

    let consensus_avg = if submitted_scores.is_empty() || viewer_must_be_blind {
        None
    } else {
        Some(
            ((submitted_scores.iter().sum::<f64>() / submitted_scores.len() as f64) * 100.0)
                .round()
                / 100.0,
        )
    };

    Ok(Json(json!({
        "panel": {
            "id": panel.0,
            "candidate_id": panel.1,
            "candidate_name": panel.2,
            "title": panel.3,
            "target_role": panel.4,
            "status": panel.5,
            "final_decision": panel.6,
            "final_summary": panel.7,
            "created_at": panel.8,
            "closed_at": panel.9,
        },
        "blind_active": viewer_must_be_blind,
        "consensus_avg_score": consensus_avg,
        "assignments": assignments_json
    })))
}

async fn submit_panel_evaluation(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(panel_id): Path<String>,
    Json(req): Json<SubmitPanelEvalReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;

    if !(1.0..=6.0).contains(&req.score_summary) {
        return Err(AppError::Validation(
            "Panel score summary must be between 1.0 and 6.0".into(),
        ));
    }
    if req.recommendation.trim().is_empty() || req.rationale.trim().is_empty() {
        return Err(AppError::Validation(
            "Recommendation and written rationale are required".into(),
        ));
    }

    let now = now_iso();
    let changed = conn.execute(
        "UPDATE panel_assignment
         SET status = 'submitted', score_summary = ?1, recommendation = ?2, rationale = ?3,
             session_id = COALESCE(?4, session_id), submitted_at = ?5
         WHERE panel_id = ?6 AND interviewer_id = ?7
           AND panel_id IN (SELECT id FROM panel_interview WHERE company_id = ?8)",
        params![
            req.score_summary,
            req.recommendation.trim().to_uppercase(),
            req.rationale.trim(),
            req.session_id,
            now,
            panel_id,
            auth.user_id,
            auth.company_id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::Forbidden(
            "You are not assigned to this interview panel".into(),
        ));
    }

    // If all panelists have submitted, advance panel to 'debrief'
    let pending: i64 = conn.query_row(
        "SELECT COUNT(*) FROM panel_assignment WHERE panel_id = ?1 AND status != 'submitted'",
        params![panel_id],
        |r| r.get(0),
    )?;
    if pending == 0 {
        conn.execute(
            "UPDATE panel_interview SET status = 'debrief' WHERE id = ?1 AND status = 'open'",
            params![panel_id],
        )?;
    }

    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "PANEL_SUBMITTED",
        "panel_interview",
        Some(&panel_id),
        &format!(
            "Submitted independent scorecard ({:.2}/6, {})",
            req.score_summary,
            req.recommendation.trim().to_uppercase()
        ),
    );

    build_panel_detail_json(&conn, &panel_id, &auth)
}

async fn close_panel(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(panel_id): Path<String>,
    Json(req): Json<ClosePanelReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;

    if req.final_decision.trim().is_empty() || req.final_summary.trim().is_empty() {
        return Err(AppError::Validation(
            "Final decision and hiring debrief summary are required".into(),
        ));
    }
    let now = now_iso();
    let changed = conn.execute(
        "UPDATE panel_interview
         SET status = 'closed', final_decision = ?1, final_summary = ?2, closed_at = ?3
         WHERE id = ?4 AND company_id = ?5",
        params![
            req.final_decision.trim().to_uppercase(),
            req.final_summary.trim(),
            now,
            panel_id,
            auth.company_id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Panel '{panel_id}' not found")));
    }
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "PANEL_CLOSED",
        "panel_interview",
        Some(&panel_id),
        &format!(
            "Final Hiring Debrief decision: {}",
            req.final_decision.trim().to_uppercase()
        ),
    );
    build_panel_detail_json(&conn, &panel_id, &auth)
}

/* ==========================================================================
V6: CONFIGURABLE MULTI-PROVIDER AI ENGINE (HUMAN-IN-THE-LOOP)
========================================================================== */

async fn get_ai_config(State(pool): State<DbPool>, headers: HeaderMap) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let cfg = crate::ai::load_company_ai_config(&conn, &auth.company_id)?;
    Ok(Json(cfg.masked_for_ui()))
}

async fn update_ai_config(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(cfg): Json<crate::ai::AiProviderConfig>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_SETTINGS_MANAGE)?;
    crate::ai::save_company_ai_config(&conn, &auth.company_id, &cfg, &now_iso())?;
    let saved = crate::ai::load_company_ai_config(&conn, &auth.company_id)?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "AI_CONFIG_UPDATED",
        "company_ai_config",
        Some(&auth.company_id),
        &format!(
            "Configured AI provider '{}' (model={})",
            saved.provider, saved.model
        ),
    );
    Ok(Json(saved.masked_for_ui()))
}

async fn test_ai_connection(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Value>> {
    let cfg = {
        let conn = pool.conn.lock().unwrap();
        let auth = crate::iam::authenticate(&conn, &headers, None)?;
        crate::iam::require_permission(&auth, crate::iam::PERM_SETTINGS_MANAGE)?;
        crate::ai::load_company_ai_config(&conn, &auth.company_id)?
    };
    let res = crate::ai::invoke_json_completion(
        &cfg,
        "Return strict JSON: {\"ok\": true, \"status\": \"connected\"}",
        "Health check ping.",
    )
    .await?;
    Ok(Json(json!({
        "ok": true,
        "provider": cfg.provider,
        "model": cfg.model,
        "response": res
    })))
}

async fn ai_generate_followup(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<AiFollowupReq>,
) -> AppResult<Json<Value>> {
    if req.question_en.trim().is_empty() {
        return Err(AppError::Validation("Question text is required".into()));
    }
    let cfg = {
        let conn = pool.conn.lock().unwrap();
        let auth = crate::iam::authenticate(&conn, &headers, None)?;
        crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
        crate::ai::load_company_ai_config(&conn, &auth.company_id)?
    };

    let sys = "You are a Staff Java & Distributed Systems technical interviewer assistant. \
               Generate targeted follow-up probes that distinguish real causal production understanding from memorized textbook definitions. \
               Return ONLY strict JSON with keys: \
               {\"followup_en\": string, \"followup_ar\": string, \"what_to_listen_for\": [string], \"memorization_signal\": string}";
    let usr = format!(
        "Topic: {} (Level L{})\nQuestion (EN): {}\nQuestion (AR): {}\nCandidate Answer / Notes: {}",
        req.topic,
        req.level,
        req.question_en.trim(),
        req.question_ar.trim(),
        if req.candidate_answer.trim().is_empty() {
            "Candidate gave a brief high-level answer; probe deeper into failure modes."
        } else {
            req.candidate_answer.trim()
        }
    );

    let ai_json = crate::ai::invoke_json_completion(&cfg, sys, &usr).await?;
    Ok(Json(json!({
        "ai_powered": true,
        "provider": cfg.provider,
        "model": cfg.model,
        "human_review_required": true,
        "result": ai_json
    })))
}

async fn ai_evaluate_answer_draft(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<AiEvalDraftReq>,
) -> AppResult<Json<Value>> {
    if req.candidate_answer.trim().is_empty() {
        return Err(AppError::Validation(
            "Candidate answer notes are required for AI draft analysis".into(),
        ));
    }
    let cfg = {
        let conn = pool.conn.lock().unwrap();
        let auth = crate::iam::authenticate(&conn, &headers, None)?;
        crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
        crate::ai::load_company_ai_config(&conn, &auth.company_id)?
    };

    let sys = "You are an objective technical evaluation assistant. NEVER make a final hiring decision. \
               Analyze the candidate's answer strictly against the expected concepts and separate factual technical accuracy from communication clarity. \
               Return ONLY strict JSON with keys: \
               {\"suggested_score_1_to_6\": number, \"dimensions\": {\"accuracy\": number, \"depth\": number, \"clarity\": number, \"completeness\": number}, \
                \"memorization_risk\": \"low\"|\"medium\"|\"high\", \"evidence_summary\": string, \"misconception\": string, \
                \"next_validation_probe\": string, \"study_recommendations\": [string]}";
    let usr = format!(
        "Question: {}\nExpected Key Answer: {}\nKey Points: {}\nCandidate Answer: {}",
        req.question_en.trim(),
        req.expected_answer_en.trim(),
        req.knowledge_points.join("; "),
        req.candidate_answer.trim()
    );

    let ai_json = crate::ai::invoke_json_completion(&cfg, sys, &usr).await?;
    Ok(Json(json!({
        "ai_powered": true,
        "provider": cfg.provider,
        "model": cfg.model,
        "deterministic_score_unchanged": true,
        "human_review_required": true,
        "draft": ai_json
    })))
}

async fn ai_analyze_resume_jd(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<AiResumeJdReq>,
) -> AppResult<Json<Value>> {
    if req.resume_text.trim().is_empty() || req.jd_text.trim().is_empty() {
        return Err(AppError::Validation(
            "Both resume text and job description text are required".into(),
        ));
    }
    let cfg = {
        let conn = pool.conn.lock().unwrap();
        let auth = crate::iam::authenticate(&conn, &headers, None)?;
        crate::iam::require_permission(&auth, crate::iam::PERM_INTERVIEWS_CONDUCT)?;
        crate::ai::load_company_ai_config(&conn, &auth.company_id)?
    };

    let sys = "You are a Senior Engineering Hiring Advisor. Cross-analyze a candidate's resume against a Job Description to prepare a fair, evidence-based technical interview plan. \
               Ignore personal/demographic details. Return ONLY strict JSON with keys: \
               {\"fit_summary\": string, \"claims_to_verify\": [string], \"skill_gaps\": [string], \
                \"tailored_questions\": [{\"topic\": string, \"question_en\": string, \"question_ar\": string, \"why_ask\": string}]}";
    let usr = format!(
        "Target Role: {}\n--- JOB DESCRIPTION ---\n{}\n--- CANDIDATE RESUME ---\n{}",
        req.target_role,
        req.jd_text.trim(),
        req.resume_text.trim()
    );

    let ai_json = crate::ai::invoke_json_completion(&cfg, sys, &usr).await?;
    Ok(Json(json!({
        "ai_powered": true,
        "provider": cfg.provider,
        "model": cfg.model,
        "human_review_required": true,
        "analysis": ai_json
    })))
}

/* ==========================================================================
V6: JOB POSITIONS & SIDE-BY-SIDE CANDIDATE COMPARISON
========================================================================== */

async fn list_positions(
    State(pool): State<DbPool>,
    headers: HeaderMap,
) -> AppResult<Json<Vec<Value>>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    let mut stmt = conn.prepare(
        "SELECT p.id, p.title, p.department, p.target_role, p.status, p.jd_text, p.blueprint_id, p.created_at,
                (SELECT COUNT(*) FROM candidate c WHERE c.position_id = p.id)
         FROM job_position p
         WHERE p.company_id = ?1
         ORDER BY p.created_at DESC",
    )?;
    let list: Vec<Value> = stmt
        .query_map(params![auth.company_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "title": r.get::<_, String>(1)?,
                "department": r.get::<_, String>(2)?,
                "target_role": r.get::<_, String>(3)?,
                "status": r.get::<_, String>(4)?,
                "jd_text": r.get::<_, String>(5)?,
                "blueprint_id": r.get::<_, Option<String>>(6)?,
                "created_at": r.get::<_, String>(7)?,
                "candidate_count": r.get::<_, i64>(8)?,
            }))
        })?
        .flatten()
        .collect();
    Ok(Json(list))
}

async fn create_position(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Json(req): Json<JobPositionReq>,
) -> AppResult<Json<Value>> {
    if req.title.trim().is_empty() {
        return Err(AppError::Validation("Position title is required".into()));
    }
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_CANDIDATES_WRITE)?;

    let id = new_id();
    let now = now_iso();
    conn.execute(
        "INSERT INTO job_position (id, company_id, title, department, target_role, status, jd_text, blueprint_id, created_by, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            auth.company_id,
            req.title.trim(),
            req.department.trim(),
            req.target_role.trim().to_lowercase(),
            req.status.trim().to_lowercase(),
            req.jd_text.trim(),
            req.blueprint_id,
            auth.user_id,
            now
        ],
    )?;
    crate::iam::record_audit(
        &conn,
        &auth.company_id,
        Some(&auth.user_id),
        &auth.name,
        &auth.role,
        "POSITION_CREATED",
        "job_position",
        Some(&id),
        &format!(
            "Created open position '{}' ({})",
            req.title.trim(),
            req.target_role
        ),
    );
    Ok(Json(json!({
        "id": id,
        "title": req.title.trim(),
        "department": req.department.trim(),
        "target_role": req.target_role.trim().to_lowercase(),
        "status": req.status.trim().to_lowercase(),
        "jd_text": req.jd_text.trim(),
        "blueprint_id": req.blueprint_id,
        "created_at": now,
        "candidate_count": 0
    })))
}

async fn update_position(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
    Json(req): Json<JobPositionReq>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_CANDIDATES_WRITE)?;
    let changed = conn.execute(
        "UPDATE job_position
         SET title = ?1, department = ?2, target_role = ?3, status = ?4, jd_text = ?5, blueprint_id = ?6
         WHERE id = ?7 AND company_id = ?8",
        params![
            req.title.trim(),
            req.department.trim(),
            req.target_role.trim().to_lowercase(),
            req.status.trim().to_lowercase(),
            req.jd_text.trim(),
            req.blueprint_id,
            id,
            auth.company_id
        ],
    )?;
    if changed == 0 {
        return Err(AppError::NotFound(format!("Position '{id}' not found")));
    }
    Ok(Json(json!({ "id": id, "status": req.status })))
}

async fn delete_position(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;
    crate::iam::require_permission(&auth, crate::iam::PERM_CANDIDATES_DELETE)?;
    let deleted = conn.execute(
        "DELETE FROM job_position WHERE id = ?1 AND company_id = ?2",
        params![id, auth.company_id],
    )?;
    if deleted == 0 {
        return Err(AppError::NotFound(format!("Position '{id}' not found")));
    }
    Ok(Json(json!({ "deleted": id })))
}

#[derive(Debug, Default, Deserialize)]
struct CompareQuery {
    ids: Option<String>,
    position_id: Option<String>,
    target_role: Option<String>,
}

async fn compare_candidates(
    State(pool): State<DbPool>,
    headers: HeaderMap,
    Query(q): Query<CompareQuery>,
) -> AppResult<Json<Value>> {
    let conn = pool.conn.lock().unwrap();
    let auth = crate::iam::authenticate(&conn, &headers, None)?;

    let ids: Vec<String> = q
        .ids
        .unwrap_or_default()
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .take(5)
        .collect();

    let pos_filter = q
        .position_id
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_string);
    let role_filter = q
        .target_role
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
        .map(str::to_string);

    let target_ids: Vec<String> = if !ids.is_empty() {
        ids
    } else if let Some(ref pid) = pos_filter {
        let mut stmt = conn.prepare(
            "SELECT id FROM candidate WHERE company_id = ?1 AND position_id = ?2 ORDER BY created_at DESC LIMIT 5",
        )?;
        let rows: Vec<String> = stmt
            .query_map(params![auth.company_id, pid], |r| r.get(0))?
            .flatten()
            .collect();
        rows
    } else if let Some(ref rf) = role_filter {
        let mut stmt = conn.prepare(
            "SELECT id FROM candidate WHERE company_id = ?1 AND LOWER(target_role) = LOWER(?2) ORDER BY created_at DESC LIMIT 5",
        )?;
        let rows: Vec<String> = stmt
            .query_map(params![auth.company_id, rf], |r| r.get(0))?
            .flatten()
            .collect();
        rows
    } else {
        let mut stmt = conn.prepare(
            "SELECT id FROM candidate WHERE company_id = ?1 ORDER BY created_at DESC LIMIT 4",
        )?;
        let rows: Vec<String> = stmt
            .query_map(params![auth.company_id], |r| r.get(0))?
            .flatten()
            .collect();
        rows
    };

    // Load company positions for the filter dropdown
    let mut pos_stmt = conn.prepare(
        "SELECT id, title, target_role, COALESCE(blueprint_id, '') FROM job_position WHERE company_id = ?1 ORDER BY created_at DESC",
    )?;
    let positions: Vec<Value> = pos_stmt
        .query_map(params![auth.company_id], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "title": r.get::<_, String>(1)?,
                "target_role": r.get::<_, String>(2)?,
                "blueprint_id": r.get::<_, String>(3)?
            }))
        })?
        .flatten()
        .collect();

    let mut compared: Vec<Value> = Vec::new();
    let mut all_topics: BTreeMap<String, String> = BTreeMap::new();
    let mut seen_roles: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut seen_positions: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut seen_templates: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut seen_modes: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut seen_blueprints: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut insufficient_names: Vec<String> = Vec::new();

    for cid in target_ids {
        type CompareCandidateRow = (String, String, Option<i32>, String, String, Option<String>);
        let row: Option<CompareCandidateRow> = conn
            .query_row(
                "SELECT display_name, target_role, years_experience, skills_json, resume_text, position_id
                 FROM candidate WHERE id = ?1 AND company_id = ?2",
                params![cid, auth.company_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .ok();
        let Some((name, role, yoe, skills_j, resume, cand_position_id)) = row else {
            continue;
        };
        let skills: Vec<String> = serde_json::from_str(&skills_j).unwrap_or_default();

        let (position_title, blueprint_id, blueprint_prompt_version): (
            Option<String>,
            Option<String>,
            Option<String>,
        ) = if let Some(ref pid) = cand_position_id {
            conn.query_row(
                "SELECT jp.title, jp.blueprint_id, COALESCE(bp.prompt_version, '')
                     FROM job_position jp
                     LEFT JOIN jd_blueprint bp ON bp.id = jp.blueprint_id
                     WHERE jp.id = ?1 AND jp.company_id = ?2",
                params![pid, auth.company_id],
                |r| {
                    let pv: String = r.get(2)?;
                    Ok((
                        Some(r.get::<_, String>(0)?),
                        r.get::<_, Option<String>>(1)?,
                        if pv.is_empty() { None } else { Some(pv) },
                    ))
                },
            )
            .unwrap_or((None, None, None))
        } else {
            (None, None, None)
        };

        // Latest session metadata for rubric/template/mode compatibility
        let latest_session: Option<(String, String, Option<String>, String, String, String)> = conn
            .query_row(
                "SELECT s.id, s.target_role, s.template_id, COALESCE(s.interview_mode, 'combined'),
                        COALESCE(s.final_recommendation, ''), COALESCE(s.final_rationale, '')
                 FROM interview_session s
                 WHERE s.candidate_id = ?1 AND s.company_id = ?2
                 ORDER BY COALESCE(s.completed_at, s.started_at) DESC LIMIT 1",
                params![cid, auth.company_id],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                    ))
                },
            )
            .ok();

        let latest_report = latest_session
            .as_ref()
            .and_then(|(sid, _, _, _, _, _)| compute_full_report(&conn, sid).ok());

        let mut cat_stmt = conn.prepare(
            "SELECT t.slug, t.name_en, ROUND(AVG(ae.score), 2), COUNT(ae.id)
             FROM interview_session s
             JOIN session_question sq ON sq.session_id = s.id
             JOIN answer_evaluation ae ON ae.session_question_id = sq.id
             JOIN topic t ON t.id = sq.topic_id
             WHERE s.candidate_id = ?1 AND s.company_id = ?2 AND UPPER(ae.outcome) != 'NO_ANSWER'
             GROUP BY t.id",
        )?;
        let mut cat_map: BTreeMap<String, Value> = BTreeMap::new();
        let mut all_scores = Vec::new();
        for pair in cat_stmt
            .query_map(params![cid, auth.company_id], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, f64>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })?
            .flatten()
        {
            all_topics.insert(pair.0.clone(), pair.1.clone());
            all_scores.push(pair.2);
            let (ceiling, conf) = latest_report
                .as_ref()
                .and_then(|rep| {
                    rep.scores
                        .topic_summaries
                        .iter()
                        .find(|ts| ts.topic_slug == pair.0)
                })
                .map(|ts| (ts.ceiling_level, ts.confidence.clone()))
                .unwrap_or((0, "low".to_string()));
            cat_map.insert(
                pair.0,
                json!({
                    "mean": pair.2,
                    "count": pair.3,
                    "ceiling_level": ceiling,
                    "confidence": conf
                }),
            );
        }

        let overall_avg = if all_scores.is_empty() {
            None
        } else {
            Some(
                ((all_scores.iter().sum::<f64>() / all_scores.len() as f64) * 100.0).round()
                    / 100.0,
            )
        };

        let latest_rec: String = conn
            .query_row(
                "SELECT final_recommendation FROM interview_session
                 WHERE candidate_id = ?1 AND company_id = ?2 AND TRIM(final_recommendation) != ''
                 ORDER BY completed_at DESC LIMIT 1",
                params![cid, auth.company_id],
                |r| r.get(0),
            )
            .unwrap_or_else(|_| "PENDING".into());

        // Human evaluation notes from latest session
        let mut human_notes: Vec<String> = Vec::new();
        let mut strong_areas: Vec<String> = Vec::new();
        let mut weak_areas: Vec<String> = Vec::new();
        let mut missing_competencies: Vec<String> = Vec::new();

        if let Some(ref rep) = latest_report {
            for ts in &rep.scores.topic_summaries {
                all_topics
                    .entry(ts.topic_slug.clone())
                    .or_insert_with(|| ts.topic_name_en.clone());
                if ts.weight > 0.0 && ts.answer_count == 0 {
                    missing_competencies.push(ts.topic_name_en.clone());
                }
            }
            for s in rep.scores.strong_areas.iter().take(3) {
                strong_areas.push(format!(
                    "[{}] L{} ({}/6) — {}",
                    s.topic_slug, s.level, s.score, s.summary_en
                ));
            }
            for w in rep.scores.weak_areas.iter().take(3) {
                weak_areas.push(format!(
                    "[{}] L{} ({}/6) — {}",
                    w.topic_slug, w.level, w.score, w.summary_en
                ));
            }
            for a in rep
                .answers
                .iter()
                .filter(|a| !a.notes.trim().is_empty())
                .take(4)
            {
                human_notes.push(format!("[{}] {}", a.topic_slug, a.notes.trim()));
            }
            if rep.scores.assessment_readiness.status == "Insufficient Evidence" {
                insufficient_names.push(name.clone());
            }
        } else {
            insufficient_names.push(name.clone());
        }

        let (sess_id, sess_role, sess_tpl, sess_mode, sess_rationale) = match &latest_session {
            Some((sid, srole, stpl, smode, _, srat)) => (
                Some(sid.clone()),
                srole.clone(),
                stpl.clone().unwrap_or_else(|| "custom".into()),
                smode.clone(),
                srat.clone(),
            ),
            None => (
                None,
                role.clone(),
                "none".into(),
                "none".into(),
                String::new(),
            ),
        };

        seen_roles.insert(sess_role.to_lowercase());
        seen_positions.insert(
            cand_position_id
                .clone()
                .unwrap_or_else(|| "unassigned".into()),
        );
        if sess_id.is_some() {
            seen_templates.insert(sess_tpl.clone());
            seen_modes.insert(sess_mode.clone());
        }
        if let Some(ref bp) = blueprint_id {
            seen_blueprints.insert(bp.clone());
        }

        let rubric_signature = format!(
            "role:{}|template:{}|mode:{}|blueprint:{}",
            sess_role.to_lowercase(),
            sess_tpl,
            sess_mode,
            blueprint_id.as_deref().unwrap_or("none")
        );

        let readiness_json = latest_report
            .as_ref()
            .map(|rep| json!(rep.scores.assessment_readiness))
            .unwrap_or_else(|| {
                json!({
                    "status": "Insufficient Evidence",
                    "status_ar": "أدلة غير كافية (Insufficient Evidence)",
                    "required_competencies_count": 0,
                    "assessed_competencies_count": 0,
                    "coverage_pct": null,
                    "evidence_completeness_pct": null,
                    "overall_confidence": "low",
                    "unresolved_critical_gaps": ["No interview session recorded yet."],
                    "reasons_en": ["No interview session has been conducted for this candidate yet."],
                    "reasons_ar": ["لم تُجرَ أي مقابلة لهذا المرشح بعد."]
                })
            });

        let resume_excerpt: String = resume.trim().chars().take(180).collect();

        compared.push(json!({
            "candidate_id": cid,
            "display_name": name,
            "target_role": role,
            "years_experience": yoe,
            "skills": skills,
            "has_resume": !resume.trim().is_empty(),
            "overall_avg": overall_avg,
            "latest_recommendation": latest_rec,
            "categories": cat_map,
            // WP-05 structured provenance & compatibility
            "position_id": cand_position_id,
            "position_title": position_title,
            "blueprint_id": blueprint_id,
            "blueprint_prompt_version": blueprint_prompt_version,
            "latest_session_id": sess_id,
            "rubric_signature": rubric_signature,
            // Strict 4-way separation (no opaque single-score ranking!)
            "resume_claims": {
                "skills": skills,
                "years_experience": yoe,
                "has_resume": !resume.trim().is_empty(),
                "resume_excerpt": resume_excerpt
            },
            "ai_and_system_guidance": {
                "recommended_role_level": latest_report.as_ref().map(|r| r.scores.recommended_role_level.clone()).unwrap_or_else(|| "Insufficient Evidence".into()),
                "recommended_role_evidence_en": latest_report.as_ref().map(|r| r.scores.recommended_role_evidence_en.clone()).unwrap_or_default(),
                "assessment_readiness": readiness_json
            },
            "demonstrated_evidence": {
                "evidence_coverage_pct": latest_report.as_ref().and_then(|r| r.scores.assessment_readiness.coverage_pct),
                "overall_confidence": latest_report.as_ref().map(|r| r.scores.assessment_readiness.overall_confidence.clone()).unwrap_or_else(|| "low".into()),
                "strong_areas": strong_areas,
                "weak_areas": weak_areas,
                "missing_competencies": missing_competencies
            },
            "human_decisions": {
                "latest_recommendation": latest_rec,
                "final_rationale": sess_rationale,
                "interviewer_name": latest_report.as_ref().map(|r| r.interviewer_name.clone()).unwrap_or_default(),
                "interviewer_notes": human_notes
            }
        }));
    }

    // Build rubric & blueprint compatibility warnings
    let mut compat_warnings: Vec<String> = Vec::new();
    if compared.len() >= 2 {
        if seen_positions.len() > 1 {
            compat_warnings.push(
                "Candidates belong to different job positions — filter by a single position for apples-to-apples comparison.".into(),
            );
        }
        if seen_roles.len() > 1 {
            compat_warnings.push(format!(
                "Incompatible target role rubrics detected ({}) — depth expectations differ across levels.",
                seen_roles.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        if seen_templates.len() > 1 {
            compat_warnings.push(
                "Candidates were evaluated using different interview templates/rubrics — topic weights and question sets are not identical.".into(),
            );
        }
        if seen_modes.len() > 1 {
            compat_warnings.push(format!(
                "Candidates were evaluated in different interview modes ({}).",
                seen_modes.into_iter().collect::<Vec<_>>().join(", ")
            ));
        }
        if seen_blueprints.len() > 1 {
            compat_warnings
                .push("Candidates are linked to different JD blueprint versions.".into());
        }
    }
    if !insufficient_names.is_empty() {
        compat_warnings.push(format!(
            "Insufficient interview evidence recorded for: {}. Do not compare on unverified resume claims alone.",
            insufficient_names.join(", ")
        ));
    }

    let compatible = compat_warnings.is_empty();

    Ok(Json(json!({
        "position_filter": pos_filter,
        "positions": positions,
        "ranking_policy": "evidence_based_no_single_score_rank",
        "compatibility": {
            "compatible": compatible,
            "warnings": compat_warnings
        },
        "topics": all_topics.into_iter().map(|(slug, name)| json!({"slug": slug, "name": name})).collect::<Vec<_>>(),
        "candidates": compared
    })))
}
