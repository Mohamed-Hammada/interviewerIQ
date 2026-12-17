use crate::db::{new_id, now_iso};
use crate::error::{AppError, AppResult};
use axum::http::HeaderMap;
use chrono::{Duration, Utc};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

const HASH_ITERATIONS: usize = 50_000;
const SESSION_TTL_HOURS: i64 = 72;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthUser {
    pub user_id: String,
    pub company_id: String,
    pub company_name: String,
    pub company_plan: String,
    pub name: String,
    pub email: String,
    pub role: String,
    pub permissions: Vec<String>,
}

pub const ROLE_ADMIN: &str = "admin";
pub const ROLE_INTERVIEWER: &str = "interviewer";
pub const ROLE_VIEWER: &str = "viewer";

pub const PERM_INTERVIEWS_READ: &str = "interviews:read";
pub const PERM_INTERVIEWS_CONDUCT: &str = "interviews:conduct";
pub const PERM_CANDIDATES_WRITE: &str = "candidates:write";
pub const PERM_CANDIDATES_DELETE: &str = "candidates:delete";
pub const PERM_QUESTIONS_WRITE: &str = "questions:write";
pub const PERM_QUESTIONS_DELETE: &str = "questions:delete";
pub const PERM_SETTINGS_MANAGE: &str = "settings:manage";
pub const PERM_IAM_MANAGE: &str = "iam:manage";

pub fn is_valid_role(role: &str) -> bool {
    matches!(role, ROLE_ADMIN | ROLE_INTERVIEWER | ROLE_VIEWER)
}

pub fn permissions_for_role(role: &str) -> Vec<String> {
    let perms: &[&str] = match role {
        ROLE_ADMIN => &[
            PERM_INTERVIEWS_READ,
            PERM_INTERVIEWS_CONDUCT,
            PERM_CANDIDATES_WRITE,
            PERM_CANDIDATES_DELETE,
            PERM_QUESTIONS_WRITE,
            PERM_QUESTIONS_DELETE,
            PERM_SETTINGS_MANAGE,
            PERM_IAM_MANAGE,
        ],
        ROLE_INTERVIEWER => &[
            PERM_INTERVIEWS_READ,
            PERM_INTERVIEWS_CONDUCT,
            PERM_CANDIDATES_WRITE,
            PERM_QUESTIONS_WRITE,
        ],
        ROLE_VIEWER => &[PERM_INTERVIEWS_READ],
        _ => &[],
    };
    perms.iter().map(|s| s.to_string()).collect()
}

pub fn has_permission(role: &str, perm: &str) -> bool {
    permissions_for_role(role).iter().any(|p| p == perm)
}

pub fn require_permission(user: &AuthUser, perm: &str) -> AppResult<()> {
    if has_permission(&user.role, perm) {
        Ok(())
    } else {
        Err(AppError::Forbidden(format!(
            "Role '{}' does not have '{}' permission",
            user.role, perm
        )))
    }
}

pub fn hash_password(password: &str) -> String {
    let salt = uuid::Uuid::new_v4().simple().to_string();
    let digest = stretch_hash(&salt, password);
    format!("sha256${}${}${}", HASH_ITERATIONS, salt, digest)
}

pub fn verify_password(password: &str, stored: &str) -> bool {
    let parts: Vec<&str> = stored.split('$').collect();
    if parts.len() != 4 || parts[0] != "sha256" {
        return false;
    }
    let iterations: usize = match parts[1].parse() {
        Ok(n) if n > 0 && n <= 200_000 => n,
        _ => return false,
    };
    let salt = parts[2];
    let expected = parts[3];
    let computed = stretch_hash_n(salt, password, iterations);
    constant_time_eq(computed.as_bytes(), expected.as_bytes())
}

fn stretch_hash(salt: &str, password: &str) -> String {
    stretch_hash_n(salt, password, HASH_ITERATIONS)
}

fn stretch_hash_n(salt: &str, password: &str, iterations: usize) -> String {
    let mut state = {
        let mut h = Sha256::new();
        h.update(salt.as_bytes());
        h.update(b":");
        h.update(password.as_bytes());
        h.finalize()
    };
    for _ in 1..iterations {
        let mut h = Sha256::new();
        h.update(state);
        h.update(salt.as_bytes());
        state = h.finalize();
    }
    hex_encode(&state)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff: u8 = 0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn sha256_hex(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    hex_encode(&h.finalize())
}

fn hex_encode(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

pub fn issue_session_token(
    conn: &Connection,
    user_id: &str,
    company_id: &str,
) -> AppResult<(String, String)> {
    let raw_token = format!(
        "iiq_{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let token_hash = sha256_hex(&raw_token);
    let now = Utc::now();
    let created_at = now.to_rfc3339();
    let expires_at = (now + Duration::hours(SESSION_TTL_HOURS)).to_rfc3339();
    conn.execute(
        "INSERT INTO auth_session (token_hash, user_id, company_id, created_at, expires_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![token_hash, user_id, company_id, created_at, expires_at],
    )?;
    conn.execute(
        "UPDATE interviewer SET last_login_at = ?2 WHERE id = ?1",
        params![user_id, created_at],
    )?;
    Ok((raw_token, expires_at))
}

pub fn extract_bearer_token(headers: &HeaderMap, query_token: Option<&str>) -> Option<String> {
    if let Some(auth) = headers.get("authorization").and_then(|v| v.to_str().ok()) {
        let trimmed = auth.trim();
        if let Some(rest) = trimmed.strip_prefix("Bearer ").or_else(|| trimmed.strip_prefix("bearer ")) {
            let tok = rest.trim();
            if !tok.is_empty() {
                return Some(tok.to_string());
            }
        }
    }
    query_token
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn authenticate(
    conn: &Connection,
    headers: &HeaderMap,
    query_token: Option<&str>,
) -> AppResult<AuthUser> {
    let raw_token = extract_bearer_token(headers, query_token)
        .ok_or_else(|| AppError::Unauthorized("Missing Bearer token. Please sign in.".into()))?;
    let token_hash = sha256_hex(&raw_token);
    let now = now_iso();

    let row: Option<(String, String, String, String, String, String, String, i64, Option<String>, String)> = conn
        .query_row(
            "SELECT u.id, u.company_id, c.name, c.plan, u.display_name, u.email, u.role, u.is_active, s.revoked_at, s.expires_at
             FROM auth_session s
             JOIN interviewer u ON u.id = s.user_id
             JOIN company c ON c.id = u.company_id
             WHERE s.token_hash = ?1",
            params![token_hash],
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
        .optional()?;

    let (user_id, company_id, company_name, company_plan, name, email, role, is_active, revoked_at, expires_at) =
        row.ok_or_else(|| AppError::Unauthorized("Invalid or expired session token.".into()))?;

    if revoked_at.is_some() {
        return Err(AppError::Unauthorized("Session has been signed out.".into()));
    }
    if expires_at < now {
        return Err(AppError::Unauthorized("Session expired. Please sign in again.".into()));
    }
    if is_active == 0 {
        return Err(AppError::Forbidden("Account is disabled by your administrator.".into()));
    }

    let permissions = permissions_for_role(&role);
    Ok(AuthUser {
        user_id,
        company_id,
        company_name,
        company_plan,
        name,
        email,
        role,
        permissions,
    })
}

pub fn record_audit(
    conn: &Connection,
    company_id: &str,
    actor_user_id: Option<&str>,
    actor_name: &str,
    actor_role: &str,
    action: &str,
    target_type: &str,
    target_id: Option<&str>,
    details: &str,
) {
    let _ = conn.execute(
        "INSERT INTO audit_log (id, company_id, actor_user_id, actor_name, actor_role, action, target_type, target_id, details, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            new_id(),
            company_id,
            actor_user_id,
            actor_name,
            actor_role,
            action,
            target_type,
            target_id,
            details,
            now_iso()
        ],
    );
}

/// Ensures default demo IAM accounts exist for Acme Engineering on first boot.
pub fn seed_default_iam(conn: &Connection) -> AppResult<()> {
    let now = now_iso();

    // 1. Upgrade default-interviewer to admin@acme.dev if password_hash is empty
    let default_hash: Option<String> = conn
        .query_row(
            "SELECT password_hash FROM interviewer WHERE id = 'default-interviewer'",
            [],
            |r| r.get(0),
        )
        .optional()?;
    if let Some(h) = default_hash {
        if h.is_empty() {
            let pw = hash_password("Admin123!");
            conn.execute(
                "UPDATE interviewer
                 SET email = CASE WHEN email = '' THEN 'admin@acme.dev' ELSE email END,
                     role = 'admin',
                     password_hash = ?1,
                     is_active = 1
                 WHERE id = 'default-interviewer'",
                params![pw],
            )?;
        }
    } else {
        let pw = hash_password("Admin123!");
        conn.execute(
            "INSERT OR IGNORE INTO interviewer (id, company_id, display_name, email, role, preferred_lang, password_hash, is_active, created_at)
             VALUES ('default-interviewer', 'default-company', 'Lead Technical Interviewer', 'admin@acme.dev', 'admin', 'both', ?1, 1, ?2)",
            params![pw, now],
        )?;
    }

    // 2. Seed Acme Interviewer demo account if not present
    let has_interviewer: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interviewer WHERE lower(email) = 'interviewer@acme.dev'",
        [],
        |r| r.get(0),
    )?;
    if has_interviewer == 0 {
        let pw = hash_password("Interviewer123!");
        conn.execute(
            "INSERT INTO interviewer (id, company_id, display_name, email, role, preferred_lang, password_hash, is_active, created_at)
             VALUES ('acme-interviewer', 'default-company', 'Eng. Karim Hassan', 'interviewer@acme.dev', 'interviewer', 'both', ?1, 1, ?2)",
            params![pw, now],
        )?;
    }

    // 3. Seed Acme Viewer (Hiring Manager) demo account if not present
    let has_viewer: i64 = conn.query_row(
        "SELECT COUNT(*) FROM interviewer WHERE lower(email) = 'viewer@acme.dev'",
        [],
        |r| r.get(0),
    )?;
    if has_viewer == 0 {
        let pw = hash_password("Viewer123!");
        conn.execute(
            "INSERT INTO interviewer (id, company_id, display_name, email, role, preferred_lang, password_hash, is_active, created_at)
             VALUES ('acme-viewer', 'default-company', 'Nadia Tarek (Hiring Manager)', 'viewer@acme.dev', 'viewer', 'both', ?1, 1, ?2)",
            params![pw, now],
        )?;
    }

    Ok(())
}
