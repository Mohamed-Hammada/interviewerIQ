use crate::error::{AppError, AppResult};
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::time::Duration;

fn master_key_bytes() -> [u8; 32] {
    let raw_secret = if let Ok(v) = std::env::var("INTERVIEWIQ_MASTER_KEY") {
        if !v.trim().is_empty() {
            v
        } else {
            load_or_create_local_master_key()
        }
    } else {
        load_or_create_local_master_key()
    };
    let mut h = Sha256::new();
    h.update(b"interviewiq-aes256gcm-v1:");
    h.update(raw_secret.as_bytes());
    let digest = h.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

fn load_or_create_local_master_key() -> String {
    let data_dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "data".to_string());
    let path = PathBuf::from(&data_dir).join(".master.key");
    if let Ok(existing) = std::fs::read_to_string(&path) {
        let trimmed = existing.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    let generated = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let _ = std::fs::create_dir_all(&data_dir);
    let _ = std::fs::write(&path, &generated);
    generated
}

fn hex_encode_bytes(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{:02x}", b)).collect()
}

fn hex_decode_bytes(s: &str) -> Option<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
        return None;
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

pub fn encrypt_secret(plaintext: &str) -> AppResult<String> {
    if plaintext.trim().is_empty() {
        return Ok(String::new());
    }
    let key = master_key_bytes();
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Validation(format!("Cipher init failed: {e}")))?;
    let nonce_uuid = uuid::Uuid::new_v4();
    let nonce_bytes = &nonce_uuid.as_bytes()[..12];
    let nonce = Nonce::from_slice(nonce_bytes);
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_bytes())
        .map_err(|e| AppError::Validation(format!("Encryption failed: {e}")))?;
    Ok(format!(
        "enc:v1:{}:{}",
        hex_encode_bytes(nonce_bytes),
        hex_encode_bytes(&ciphertext)
    ))
}

pub fn decrypt_secret(stored: &str) -> AppResult<String> {
    let trimmed = stored.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    let Some(rest) = trimmed.strip_prefix("enc:v1:") else {
        // Backward compatibility for any legacy plaintext value
        return Ok(trimmed.to_string());
    };
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() != 2 {
        return Err(AppError::Validation(
            "Corrupted encrypted secret format".into(),
        ));
    }
    let nonce_bytes = hex_decode_bytes(parts[0])
        .filter(|b| b.len() == 12)
        .ok_or_else(|| AppError::Validation("Invalid encryption nonce".into()))?;
    let ct_bytes = hex_decode_bytes(parts[1])
        .ok_or_else(|| AppError::Validation("Invalid ciphertext hex".into()))?;
    let key = master_key_bytes();
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| AppError::Validation(format!("Cipher init failed: {e}")))?;
    let pt = cipher
        .decrypt(Nonce::from_slice(&nonce_bytes), ct_bytes.as_ref())
        .map_err(|_| {
            AppError::Validation("Failed to decrypt API key with current master key".into())
        })?;
    String::from_utf8(pt)
        .map_err(|_| AppError::Validation("Decrypted secret is not valid UTF-8".into()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProviderConfig {
    pub provider: String, // disabled | ollama | openai | gemini
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub api_key: String,
    #[serde(default = "default_temp")]
    pub temperature: f64,
    #[serde(default = "default_timeout")]
    pub timeout_sec: u64,
}

fn default_temp() -> f64 {
    0.2
}

fn default_timeout() -> u64 {
    25
}

impl Default for AiProviderConfig {
    fn default() -> Self {
        Self {
            provider: std::env::var("INTERVIEWIQ_AI_PROVIDER")
                .unwrap_or_else(|_| "disabled".into()),
            base_url: std::env::var("INTERVIEWIQ_AI_BASE_URL")
                .unwrap_or_else(|_| "http://127.0.0.1:11434".into()),
            model: std::env::var("INTERVIEWIQ_AI_MODEL").unwrap_or_else(|_| "llama3.1".into()),
            api_key: std::env::var("INTERVIEWIQ_AI_API_KEY").unwrap_or_default(),
            temperature: 0.2,
            timeout_sec: 25,
        }
    }
}

impl AiProviderConfig {
    pub fn is_enabled(&self) -> bool {
        !self.provider.trim().is_empty() && !self.provider.eq_ignore_ascii_case("disabled")
    }

    pub fn masked_for_ui(&self) -> Value {
        let key_set = !self.api_key.trim().is_empty();
        let masked_key = if self.api_key.len() > 8 {
            format!(
                "{}...{}",
                &self.api_key[..4],
                &self.api_key[self.api_key.len() - 4..]
            )
        } else if key_set {
            "••••••••".to_string()
        } else {
            String::new()
        };
        json!({
            "provider": self.provider,
            "base_url": self.base_url,
            "model": self.model,
            "api_key_set": key_set,
            "api_key_masked": masked_key,
            "temperature": self.temperature,
            "timeout_sec": self.timeout_sec,
            "enabled": self.is_enabled(),
        })
    }
}

pub fn load_company_ai_config(conn: &Connection, company_id: &str) -> AppResult<AiProviderConfig> {
    let row: Option<(String, String, String, String, f64, i64)> = conn
        .query_row(
            "SELECT provider, base_url, model, api_key, temperature, timeout_sec
             FROM company_ai_config WHERE company_id = ?1",
            params![company_id],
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
        .optional()?;

    if let Some((provider, base_url, model, stored_key, temperature, timeout_sec)) = row {
        let api_key = decrypt_secret(&stored_key).unwrap_or_default();
        Ok(AiProviderConfig {
            provider,
            base_url,
            model,
            api_key,
            temperature,
            timeout_sec: timeout_sec.clamp(5, 120) as u64,
        })
    } else {
        Ok(AiProviderConfig::default())
    }
}

pub fn save_company_ai_config(
    conn: &Connection,
    company_id: &str,
    cfg: &AiProviderConfig,
    updated_at: &str,
) -> AppResult<()> {
    let provider = cfg.provider.trim().to_lowercase();
    if !matches!(
        provider.as_str(),
        "disabled" | "ollama" | "openai" | "gemini"
    ) {
        return Err(AppError::Validation(
            "AI provider must be disabled, ollama, openai, or gemini".into(),
        ));
    }
    let existing = load_company_ai_config(conn, company_id)?;
    let final_key = if cfg.api_key.trim().is_empty() && cfg.api_key != "__CLEAR__" {
        existing.api_key
    } else if cfg.api_key == "__CLEAR__" {
        String::new()
    } else {
        cfg.api_key.trim().to_string()
    };

    let encrypted_key = encrypt_secret(&final_key)?;
    conn.execute(
        "INSERT INTO company_ai_config (company_id, provider, base_url, model, api_key, temperature, timeout_sec, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
         ON CONFLICT(company_id) DO UPDATE SET
           provider = excluded.provider,
           base_url = excluded.base_url,
           model = excluded.model,
           api_key = excluded.api_key,
           temperature = excluded.temperature,
           timeout_sec = excluded.timeout_sec,
           updated_at = excluded.updated_at",
        params![
            company_id,
            provider,
            cfg.base_url.trim(),
            cfg.model.trim(),
            encrypted_key,
            cfg.temperature.clamp(0.0, 1.0),
            cfg.timeout_sec.clamp(5, 120) as i64,
            updated_at
        ],
    )?;
    Ok(())
}

/// Calls the configured LLM provider and parses a strict JSON object response.
/// Never fakes AI responses with deterministic heuristics when unconfigured or unreachable.
pub async fn invoke_json_completion(
    cfg: &AiProviderConfig,
    system_prompt: &str,
    user_prompt: &str,
) -> AppResult<Value> {
    if !cfg.is_enabled() {
        return Err(AppError::Validation(
            "AI provider is currently disabled. Configure a local Ollama or Cloud (OpenAI-compatible / Gemini) provider in Settings -> AI Provider.".into(),
        ));
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(cfg.timeout_sec.clamp(5, 120)))
        .build()
        .map_err(|e| AppError::Validation(format!("Failed to initialize HTTP client: {e}")))?;

    let base = cfg.base_url.trim_end_matches('/');
    let raw_text = match cfg.provider.to_lowercase().as_str() {
        "ollama" => {
            let url = format!("{base}/api/chat");
            let resp = client
                .post(&url)
                .json(&json!({
                    "model": cfg.model,
                    "stream": false,
                    "format": "json",
                    "options": { "temperature": cfg.temperature },
                    "messages": [
                        { "role": "system", "content": system_prompt },
                        { "role": "user", "content": user_prompt }
                    ]
                }))
                .send()
                .await
                .map_err(|e| AppError::Validation(format!("Ollama request failed ({url}): {e}")))?;

            if !resp.status().is_success() {
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                return Err(AppError::Validation(format!("Ollama returned {st}: {txt}")));
            }
            let body: Value = resp
                .json()
                .await
                .map_err(|e| AppError::Validation(format!("Invalid Ollama JSON: {e}")))?;
            body["message"]["content"]
                .as_str()
                .unwrap_or("{}")
                .to_string()
        }
        "openai" => {
            let url = if base.ends_with("/v1") || base.contains("/v1/") {
                format!("{base}/chat/completions")
            } else {
                format!("{base}/v1/chat/completions")
            };
            let mut req = client.post(&url).json(&json!({
                "model": cfg.model,
                "temperature": cfg.temperature,
                "response_format": { "type": "json_object" },
                "messages": [
                    { "role": "system", "content": system_prompt },
                    { "role": "user", "content": user_prompt }
                ]
            }));
            if !cfg.api_key.trim().is_empty() {
                req = req.bearer_auth(cfg.api_key.trim());
            }
            let resp = req.send().await.map_err(|e| {
                AppError::Validation(format!("OpenAI-compatible request failed ({url}): {e}"))
            })?;
            if !resp.status().is_success() {
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                return Err(AppError::Validation(format!(
                    "AI endpoint returned {st}: {txt}"
                )));
            }
            let body: Value = resp.json().await.map_err(|e| {
                AppError::Validation(format!("Invalid OpenAI-compatible JSON: {e}"))
            })?;
            body["choices"][0]["message"]["content"]
                .as_str()
                .unwrap_or("{}")
                .to_string()
        }
        "gemini" => {
            let api_base = if base.is_empty() || base.contains("11434") {
                "https://generativelanguage.googleapis.com"
            } else {
                base
            };
            let url = format!(
                "{api_base}/v1beta/models/{}:generateContent?key={}",
                cfg.model.trim(),
                cfg.api_key.trim()
            );
            let resp = client
                .post(&url)
                .json(&json!({
                    "systemInstruction": { "parts": [{ "text": system_prompt }] },
                    "contents": [{ "role": "user", "parts": [{ "text": user_prompt }] }],
                    "generationConfig": {
                        "temperature": cfg.temperature,
                        "responseMimeType": "application/json"
                    }
                }))
                .send()
                .await
                .map_err(|e| AppError::Validation(format!("Gemini request failed: {e}")))?;
            if !resp.status().is_success() {
                let st = resp.status();
                let txt = resp.text().await.unwrap_or_default();
                return Err(AppError::Validation(format!("Gemini returned {st}: {txt}")));
            }
            let body: Value = resp
                .json()
                .await
                .map_err(|e| AppError::Validation(format!("Invalid Gemini JSON: {e}")))?;
            body["candidates"][0]["content"]["parts"][0]["text"]
                .as_str()
                .unwrap_or("{}")
                .to_string()
        }
        other => {
            return Err(AppError::Validation(format!(
                "Unsupported AI provider '{other}'"
            )))
        }
    };

    parse_json_from_llm_text(&raw_text)
}

fn parse_json_from_llm_text(raw: &str) -> AppResult<Value> {
    let trimmed = raw.trim();
    if let Ok(v) = serde_json::from_str::<Value>(trimmed) {
        return Ok(v);
    }
    // Strip markdown ```json ... ``` fence if model wrapped JSON
    let stripped = trimmed
        .strip_prefix("```json")
        .or_else(|| trimmed.strip_prefix("```"))
        .unwrap_or(trimmed)
        .trim();
    let stripped = stripped.strip_suffix("```").unwrap_or(stripped).trim();
    if let Ok(v) = serde_json::from_str::<Value>(stripped) {
        return Ok(v);
    }
    if let (Some(start), Some(end)) = (stripped.find('{'), stripped.rfind('}')) {
        if end > start {
            if let Ok(v) = serde_json::from_str::<Value>(&stripped[start..=end]) {
                return Ok(v);
            }
        }
    }
    Err(AppError::Validation(
        "AI provider returned non-JSON output; please retry or use a JSON-capable model.".into(),
    ))
}
