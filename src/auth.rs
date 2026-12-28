use axum::http::{header, HeaderMap};
use chrono::{DateTime, Duration, SecondsFormat, Utc};
use hmac::{Hmac, Mac};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::Sha256;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration as StdDuration, Instant};
use tokio::sync::RwLock;
use url::Url;

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE: &str = "tm_panel_session";
const MAX_ATTEMPTS: u32 = 5;
const BAN_MINUTES: i64 = 15;
const SESSION_DAYS: i64 = 30;
const HASH_ROUNDS: u32 = 60_000;
const CHALLENGE_TTL_SECS: u64 = 300;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct StoredAuth {
    username: String,
    salt_hex: String,
    hash_hex: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoredPasskey {
    pub id: String,
    pub credential_id: String,
    pub public_key_x: String,
    pub public_key_y: String,
    pub sign_count: i64,
    pub label: String,
    pub username: String,
    #[serde(default)]
    pub transports: Vec<String>,
    pub aaguid: Option<String>,
    #[serde(default)]
    pub user_agent: String,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Clone, Debug)]
pub struct WebAuthnChallenge {
    pub challenge_b64: String,
    pub kind: &'static str,
    pub rp_id: String,
    pub expected_origin: String,
    pub username: Option<String>,
    pub created_at: Instant,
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
    passkeys_file: PathBuf,
    passkeys: Arc<RwLock<Vec<StoredPasskey>>>,
    challenges: Arc<RwLock<HashMap<String, WebAuthnChallenge>>>,
    public_base_url: Option<String>,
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

#[derive(Debug)]
pub enum PasskeyStoreError {
    AlreadyRegistered,
    NotFound,
    Io(String),
}

impl AuthManager {
    pub fn new(env_user: Option<String>, env_pass: Option<String>, data_dir: &str) -> Self {
        let dir = Path::new(data_dir);
        let key_path = dir.join("session.key");
        let auth_file = dir.join("auth.json");
        let passkeys_file = dir.join("passkeys.json");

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

        let loaded_passkeys: Vec<StoredPasskey> = std::fs::read_to_string(&passkeys_file)
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();

        let public_base_url = std::env::var("PUBLIC_BASE_URL")
            .ok()
            .map(|s| s.trim().trim_end_matches('/').to_string())
            .filter(|s| !s.is_empty());

        Self {
            creds: Arc::new(RwLock::new(initial)),
            auth_file,
            passkeys_file,
            passkeys: Arc::new(RwLock::new(loaded_passkeys)),
            challenges: Arc::new(RwLock::new(HashMap::new())),
            public_base_url,
            secret,
            attempts: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn needs_setup(&self) -> bool {
        matches!(*self.creds.read().await, CredentialSource::Unconfigured)
    }

    pub async fn default_username(&self) -> String {
        match &*self.creds.read().await {
            CredentialSource::Env { username, .. } => username.clone(),
            CredentialSource::File(stored) => stored.username.clone(),
            CredentialSource::Unconfigured => "admin".to_string(),
        }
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

    fn persist_passkeys_locked(&self, list: &[StoredPasskey]) -> Result<(), String> {
        if let Some(parent) = self.passkeys_file.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
        let tmp = self.passkeys_file.with_extension("json.tmp");
        std::fs::write(&tmp, json).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
        }
        std::fs::rename(&tmp, &self.passkeys_file).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub async fn passkey_count(&self) -> usize {
        self.passkeys.read().await.len()
    }

    pub async fn list_passkeys(&self) -> Vec<StoredPasskey> {
        let mut items = self.passkeys.read().await.clone();
        items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        items
    }

    pub async fn add_passkey(&self, pk: StoredPasskey) -> Result<StoredPasskey, PasskeyStoreError> {
        let mut guard = self.passkeys.write().await;
        if guard.iter().any(|x| x.credential_id == pk.credential_id) {
            return Err(PasskeyStoreError::AlreadyRegistered);
        }
        guard.push(pk.clone());
        if let Err(e) = self.persist_passkeys_locked(&guard) {
            guard.pop();
            return Err(PasskeyStoreError::Io(e));
        }
        Ok(pk)
    }

    pub async fn delete_passkey(&self, id: &str) -> Result<(), PasskeyStoreError> {
        let mut guard = self.passkeys.write().await;
        let before = guard.len();
        guard.retain(|x| x.id != id);
        if guard.len() == before {
            return Err(PasskeyStoreError::NotFound);
        }
        self.persist_passkeys_locked(&guard)
            .map_err(PasskeyStoreError::Io)
    }

    pub async fn find_passkey_by_credential_id(&self, cred_id: &str) -> Option<StoredPasskey> {
        let clean = cred_id.trim().trim_end_matches('=');
        self.passkeys
            .read()
            .await
            .iter()
            .find(|x| x.credential_id == clean)
            .cloned()
    }

    pub async fn touch_passkey_usage(&self, id: &str, new_sign_count: i64) {
        let mut guard = self.passkeys.write().await;
        if let Some(pk) = guard.iter_mut().find(|x| x.id == id) {
            pk.sign_count = pk.sign_count.max(new_sign_count);
            pk.last_used_at = Some(now_iso());
            let _ = self.persist_passkeys_locked(&guard);
        }
    }

    pub async fn store_challenge(&self, id: String, challenge: WebAuthnChallenge) {
        let mut guard = self.challenges.write().await;
        guard.retain(|_, v| v.created_at.elapsed() <= StdDuration::from_secs(CHALLENGE_TTL_SECS));
        guard.insert(id, challenge);
    }

    pub async fn take_challenge(&self, id: &str, expected_kind: &str) -> Option<WebAuthnChallenge> {
        let mut guard = self.challenges.write().await;
        let stored = guard.remove(id)?;
        if stored.kind != expected_kind
            || stored.created_at.elapsed() > StdDuration::from_secs(CHALLENGE_TTL_SECS)
        {
            return None;
        }
        Some(stored)
    }

    pub fn is_https(headers: &HeaderMap) -> bool {
        if headers
            .get("x-forwarded-proto")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.split(',').next().unwrap_or("").trim().eq_ignore_ascii_case("https"))
        {
            return true;
        }
        if headers
            .get("cf-visitor")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|v| v.contains("\"https\""))
        {
            return true;
        }
        false
    }

    pub fn resolve_webauthn_rp(&self, headers: &HeaderMap) -> Result<(String, String), String> {
        // 1. If PUBLIC_BASE_URL is explicitly configured, pin to it (while still allowing localhost tests)
        if let Some(ref base) = self.public_base_url {
            if let Some(origin_hdr) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
                if let Ok(parsed) = Url::parse(origin_hdr.trim()) {
                    if matches!(parsed.host_str(), Some("localhost" | "127.0.0.1")) {
                        return Ok((
                            parsed.host_str().unwrap().to_string(),
                            parsed.origin().ascii_serialization(),
                        ));
                    }
                }
            }
            if let Ok(u) = Url::parse(base) {
                if let Some(host) = u.host_str() {
                    return Ok((host.to_string(), u.origin().ascii_serialization()));
                }
            }
        }

        // 2. Derive cleanly from request Host / X-Forwarded-Host + HTTPS detection
        let raw_host = headers
            .get("x-forwarded-host")
            .or_else(|| headers.get(header::HOST))
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.split(',').next())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Missing Host header".to_string())?;

        let scheme = if Self::is_https(headers) {
            "https"
        } else if let Some(origin_hdr) = headers.get(header::ORIGIN).and_then(|v| v.to_str().ok()) {
            if origin_hdr.trim().starts_with("https://") {
                "https"
            } else {
                "http"
            }
        } else {
            "http"
        };

        let parsed = Url::parse(&format!("{scheme}://{raw_host}"))
            .map_err(|_| "Invalid Host header".to_string())?;
        let rp_id = parsed
            .host_str()
            .ok_or_else(|| "Invalid Host header".to_string())?
            .to_string();

        // WebAuthn requires HTTPS except on localhost / 127.0.0.1
        if scheme != "https" && rp_id != "localhost" && rp_id != "127.0.0.1" {
            return Err("HTTPS is required for WebAuthn passkeys (except localhost).".to_string());
        }

        Ok((rp_id, parsed.origin().ascii_serialization()))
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

    pub async fn record_failed_attempt(&self, ip: &str) -> (u32, Option<i64>) {
        let mut map = self.attempts.write().await;
        let rec = map.entry(ip.to_string()).or_insert(AttemptRecord {
            count: 0,
            banned_until: None,
        });
        rec.count += 1;
        if rec.count >= MAX_ATTEMPTS {
            let until = Utc::now() + Duration::minutes(BAN_MINUTES);
            rec.banned_until = Some(until);
            (0, Some(BAN_MINUTES * 60))
        } else {
            (MAX_ATTEMPTS - rec.count, None)
        }
    }

    pub async fn clear_attempts(&self, ip: &str) {
        self.attempts.write().await.remove(ip);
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
            self.clear_attempts(ip).await;
            Ok(self.issue_token(&resolved_user))
        } else {
            Err(self.record_failed_attempt(ip).await)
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

    pub fn build_session_cookie(token: &str, is_https: bool) -> String {
        let max_age = SESSION_DAYS * 86400;
        let secure = if is_https { "; Secure" } else { "" };
        format!("{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure}")
    }

    pub fn build_clear_cookie(is_https: bool) -> String {
        let secure = if is_https { "; Secure" } else { "" };
        format!("{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure}")
    }

    fn sign(&self, msg: &[u8]) -> String {
        let mut mac = HmacSha256::new_from_slice(&self.secret).expect("HMAC key");
        mac.update(msg);
        hex::encode(mac.finalize().into_bytes())
    }
}

pub fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

pub fn passkey_provider_name(aaguid: Option<&str>) -> Option<&'static str> {
    match aaguid?.to_ascii_lowercase().as_str() {
        "fbfc3007-154e-4ecc-8c0b-6e020557d7bd" => Some("iCloud Keychain"),
        "ea9b8d66-4d01-1d21-3ce4-b6b48cb575d4" => Some("Google Password Manager"),
        "bada5566-a7aa-401f-bd96-45619a55120d" => Some("1Password"),
        "d548826e-79b4-db40-a3d8-11116f7e8349" => Some("Bitwarden"),
        "adce0002-35bc-c60a-648b-0b25f1f05503" => Some("Chrome Touch ID"),
        "08987058-cadc-4b81-b6e1-30de50dcbe96" | "9ddd1817-af5a-4672-a2b9-3e3dd95000a9" => {
            Some("Windows Hello")
        }
        _ => None,
    }
}

pub fn default_label_from_ua(ua: &str) -> String {
    let u = ua.to_ascii_lowercase();
    let device = if u.contains("iphone") {
        "iPhone"
    } else if u.contains("ipad") {
        "iPad"
    } else if u.contains("macintosh") || u.contains("mac os") {
        "Mac"
    } else if u.contains("windows") {
        "Windows"
    } else if u.contains("android") {
        "Android"
    } else {
        "Device"
    };
    let browser = if u.contains("edg/") {
        "Edge"
    } else if u.contains("chrome") && !u.contains("chromium") {
        "Chrome"
    } else if u.contains("firefox") {
        "Firefox"
    } else if u.contains("safari") {
        "Safari"
    } else {
        "Browser"
    };
    format!("{device} · {browser}")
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

    #[tokio::test]
    async fn passkey_persistence_and_challenge_lifecycle() {
        let dir = format!("/tmp/tm-pk-test-{}", rand::random::<u64>());
        let auth = AuthManager::new(Some("admin".into()), Some("secret123".into()), &dir);
        assert_eq!(auth.passkey_count().await, 0);

        let pk = StoredPasskey {
            id: "pk-1".into(),
            credential_id: "cred-abc".into(),
            public_key_x: "x1".into(),
            public_key_y: "y1".into(),
            sign_count: 0,
            label: "iPhone · Safari".into(),
            username: "admin".into(),
            transports: vec!["internal".into(), "hybrid".into()],
            aaguid: Some("fbfc3007-154e-4ecc-8c0b-6e020557d7bd".into()),
            user_agent: "Safari".into(),
            created_at: now_iso(),
            last_used_at: None,
        };
        auth.add_passkey(pk.clone()).await.unwrap();
        assert!(matches!(
            auth.add_passkey(pk).await,
            Err(PasskeyStoreError::AlreadyRegistered)
        ));

        // Reload from disk verifies persistence
        let auth2 = AuthManager::new(Some("admin".into()), Some("secret123".into()), &dir);
        assert_eq!(auth2.passkey_count().await, 1);
        assert!(auth2.find_passkey_by_credential_id("cred-abc==").await.is_some());

        // Single-use challenge
        auth2
            .store_challenge(
                "ch-1".into(),
                WebAuthnChallenge {
                    challenge_b64: "abc".into(),
                    kind: "login",
                    rp_id: "panel.example.com".into(),
                    expected_origin: "https://panel.example.com".into(),
                    username: None,
                    created_at: Instant::now(),
                },
            )
            .await;
        assert!(auth2.take_challenge("ch-1", "register").await.is_none());
        // Already removed on mismatch/consume!
        auth2.delete_passkey("pk-1").await.unwrap();
        assert_eq!(auth2.passkey_count().await, 0);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn resolves_rp_for_reverse_proxy_https() {
        let dir = format!("/tmp/tm-rp-test-{}", rand::random::<u64>());
        let auth = AuthManager::new(Some("admin".into()), Some("secret123".into()), &dir);
        let mut h = HeaderMap::new();
        h.insert(header::HOST, "panel.example.com".parse().unwrap());
        h.insert("x-forwarded-proto", "https".parse().unwrap());
        let (rp, origin) = auth.resolve_webauthn_rp(&h).unwrap();
        assert_eq!(rp, "panel.example.com");
        assert_eq!(origin, "https://panel.example.com");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
