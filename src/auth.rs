use axum::http::HeaderMap;
use chrono::{DateTime, Duration, Utc};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE: &str = "tm_panel_session";
const MAX_ATTEMPTS: u32 = 5;
const BAN_MINUTES: i64 = 15;
const SESSION_DAYS: i64 = 30;
const HASH_ROUNDS: u32 = 60_000;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredAuth {
    username: String,
    salt_hex: String,
    hash_hex: String,
}

#[derive(Clone)]
enum CredentialSource {
    /// Explicitly supplied via environment variables (e.g. HA add-on options or Docker env)
    Env { username: String, password: String },
    /// Created via first-run web setup screen and saved hashed in {DATA_DIR}/auth.json
    File(StoredAuth),
    /// Fresh install — requires first-run setup at /setup
    Unconfigured,
}

#[derive(Clone)]
pub struct AuthManager {
    creds: Arc<RwLock<CredentialSource>>,
    auth_file: PathBuf,
    secret: Vec<u8>,
    attempts: Arc<RwLock<HashMap<String, AttemptRecord>>>,
}

#[derive(Clone, Debug)]
struct AttemptRecord {
    count: u32,
    banned_until: Option<DateTime<Utc>>,
}

#[derive(Debug)]
pub enum SetupError {
    AlreadyConfigured,
    InvalidInput(&'static str),
    Io(String),
}

impl AuthManager {
    pub fn new(env_user: Option<String>, env_pass: Option<String>, data_dir: &str) -> Self {
        let dir = Path::new(data_dir);
        let key_path = dir.join("session.key");
        let auth_file = dir.join("auth.json");

        let secret = if let Ok(bytes) = std::fs::read(&key_path) {
            if bytes.len() >= 32 {
                bytes
            } else {
                Self::generate_and_save_key(&key_path)
            }
        } else {
            Self::generate_and_save_key(&key_path)
        };

        let initial = match (env_user, env_pass) {
            (Some(u), Some(p)) if !u.trim().is_empty() && !p.is_empty() => {
                CredentialSource::Env {
                    username: u.trim().to_string(),
                    password: p,
                }
            }
            _ => {
                if let Ok(raw) = std::fs::read_to_string(&auth_file) {
                    if let Ok(stored) = serde_json::from_str::<StoredAuth>(&raw) {
                        if !stored.username.is_empty()
                            && !stored.salt_hex.is_empty()
                            && !stored.hash_hex.is_empty()
                        {
                            CredentialSource::File(stored)
                        } else {
                            CredentialSource::Unconfigured
                        }
                    } else {
                        CredentialSource::Unconfigured
                    }
                } else {
                    CredentialSource::Unconfigured
                }
            }
        };

        Self {
            creds: Arc::new(RwLock::new(initial)),
            auth_file,
            secret,
            attempts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn needs_setup(&self) -> bool {
        matches!(*self.creds.read().await, CredentialSource::Unconfigured)
    }

    pub async fn complete_setup(
        &self,
        username: &str,
        password: &str,
    ) -> Result<String, SetupError> {
        let user = username.trim();
        if user.len() < 3 || user.len() > 32 || user.chars().any(|c| c.is_whitespace()) {
            return Err(SetupError::InvalidInput("invalid_username"));
        }
        if password.len() < 6 || password.len() > 128 {
            return Err(SetupError::InvalidInput("invalid_password"));
        }

        let mut guard = self.creds.write().await;
        if !matches!(*guard, CredentialSource::Unconfigured) {
            return Err(SetupError::AlreadyConfigured);
        }

        let mut salt = [0u8; 16];
        rand::thread_rng().fill_bytes(&mut salt);
        let salt_hex = hex::encode(salt);
        let hash_hex = hash_password(password, &salt);

        let stored = StoredAuth {
            username: user.to_string(),
            salt_hex,
            hash_hex,
        };

        if let Some(parent) = self.auth_file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| SetupError::Io(e.to_string()))?;
        }
        let json =
            serde_json::to_string_pretty(&stored).map_err(|e| SetupError::Io(e.to_string()))?;
        std::fs::write(&self.auth_file, json).map_err(|e| SetupError::Io(e.to_string()))?;

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&self.auth_file, std::fs::Permissions::from_mode(0o600));
        }

        *guard = CredentialSource::File(stored);
        Ok(self.issue_token(user))
    }

    fn generate_and_save_key(path: &Path) -> Vec<u8> {
        let mut key = vec![0u8; 32];
        rand::thread_rng().fill_bytes(&mut key);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, &key);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
        }
        key
    }

    pub fn client_ip(headers: &HeaderMap) -> String {
        for h in ["cf-connecting-ip", "x-forwarded-for", "x-real-ip"] {
            if let Some(v) = headers.get(h).and_then(|x| x.to_str().ok()) {
                if let Some(first) = v.split(',').next() {
                    let trimmed = first.trim();
                    if !trimmed.is_empty() {
                        return trimmed.to_string();
                    }
                }
            }
        }
        "local".to_string()
    }

    pub async fn check_ban(&self, ip: &str) -> Option<i64> {
        let mut map = self.attempts.write().await;
        if let Some(rec) = map.get(ip) {
            if let Some(until) = rec.banned_until {
                let now = Utc::now();
                if until > now {
                    return Some((until - now).num_seconds().max(1));
                } else {
                    map.remove(ip);
                }
            }
        }
        None
    }

    pub async fn verify_credentials(
        &self,
        ip: &str,
        user: &str,
        pass: &str,
    ) -> Result<String, (u32, Option<i64>)> {
        if let Some(secs) = self.check_ban(ip).await {
            return Err((0, Some(secs)));
        }

        let creds = self.creds.read().await.clone();
        let (ok, resolved_user) = match creds {
            CredentialSource::Env { username, password } => {
                let matched = constant_time_eq(user.as_bytes(), username.as_bytes())
                    && constant_time_eq(pass.as_bytes(), password.as_bytes());
                (matched, username)
            }
            CredentialSource::File(stored) => {
                let salt = hex::decode(&stored.salt_hex).unwrap_or_default();
                let computed = hash_password(pass, &salt);
                let matched = constant_time_eq(user.as_bytes(), stored.username.as_bytes())
                    && constant_time_eq(computed.as_bytes(), stored.hash_hex.as_bytes());
                (matched, stored.username)
            }
            CredentialSource::Unconfigured => (false, String::new()),
        };

        if ok {
            self.attempts.write().await.remove(ip);
            Ok(self.issue_token(&resolved_user))
        } else {
            let mut map = self.attempts.write().await;
            let rec = map.entry(ip.to_string()).or_insert(AttemptRecord {
                count: 0,
                banned_until: None,
            });
            rec.count += 1;
            if rec.count >= MAX_ATTEMPTS {
                let until = Utc::now() + Duration::minutes(BAN_MINUTES);
                rec.banned_until = Some(until);
                Err((0, Some(BAN_MINUTES * 60)))
            } else {
                Err((MAX_ATTEMPTS - rec.count, None))
            }
        }
    }

    pub fn issue_token(&self, user: &str) -> String {
        let exp = (Utc::now() + Duration::days(SESSION_DAYS)).timestamp();
        let payload = format!("{user}|{exp}");
        let sig = self.sign(payload.as_bytes());
        format!("{payload}|{sig}")
    }

    pub fn verify_token(&self, token: &str) -> Option<String> {
        let parts: Vec<&str> = token.split('|').collect();
        if parts.len() != 3 {
            return None;
        }
        let user = parts[0];
        let exp: i64 = parts[1].parse().ok()?;
        let sig = parts[2];
        if Utc::now().timestamp() > exp {
            return None;
        }
        let payload = format!("{user}|{exp}");
        let expected = self.sign(payload.as_bytes());
        if constant_time_eq(sig.as_bytes(), expected.as_bytes()) {
            Some(user.to_string())
        } else {
            None
        }
    }

    pub fn user_from_headers(&self, headers: &HeaderMap) -> Option<String> {
        let cookie_hdr = headers.get("cookie")?.to_str().ok()?;
        for part in cookie_hdr.split(';') {
            let trimmed = part.trim();
            if let Some(val) = trimmed.strip_prefix(&format!("{SESSION_COOKIE}=")) {
                if let Some(u) = self.verify_token(val) {
                    return Some(u);
                }
            }
        }
        None
    }

    pub fn build_session_cookie(token: &str) -> String {
        let max_age = SESSION_DAYS * 86400;
        format!("{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}")
    }

    pub fn build_clear_cookie() -> String {
        format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0")
    }

    fn sign(&self, msg: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("HMAC key");
        mac.update(msg);
        hex::encode(mac.finalize().into_bytes())
    }
}

fn hash_password(password: &str, salt: &[u8]) -> String {
    let mut state = Vec::with_capacity(salt.len() + 32);
    let mut mac = HmacSha256::new_from_slice(password.as_bytes()).expect("HMAC");
    mac.update(salt);
    mac.update(&[0, 0, 0, 1]);
    let mut block = mac.finalize().into_bytes();
    let mut acc = block;
    for _ in 1..HASH_ROUNDS {
        let mut m = HmacSha256::new_from_slice(password.as_bytes()).expect("HMAC");
        m.update(&block);
        block = m.finalize().into_bytes();
        for (a, b) in acc.iter_mut().zip(block.iter()) {
            *a ^= *b;
        }
    }
    state.extend_from_slice(&acc);
    hex::encode(state)
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn first_run_setup_creates_hashed_credentials_and_blocks_second_setup() {
        let dir = format!("/tmp/tm-auth-test-{}", rand::random::<u64>());
        let auth = AuthManager::new(None, None, &dir);
        assert!(auth.needs_setup().await);

        let token = auth.complete_setup("duckadmin", "SuperSecret123").await.unwrap();
        assert!(!auth.needs_setup().await);
        assert_eq!(auth.verify_token(&token).as_deref(), Some("duckadmin"));

        // Second setup must be rejected
        assert!(matches!(
            auth.complete_setup("attacker", "hacked123").await,
            Err(SetupError::AlreadyConfigured)
        ));

        // Reload from disk must stay configured & verify password
        let auth2 = AuthManager::new(None, None, &dir);
        assert!(!auth2.needs_setup().await);
        assert!(auth2.verify_credentials("1.2.3.4", "duckadmin", "SuperSecret123").await.is_ok());
        assert!(auth2.verify_credentials("1.2.3.4", "duckadmin", "wrong").await.is_err());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
