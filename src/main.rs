mod auth;
mod db;
mod mqtt;
mod webauthn;

use auth::{
    default_label_from_ua, now_iso, passkey_provider_name, AuthManager, PasskeyStoreError,
    SetupError, StoredPasskey, WebAuthnChallenge,
};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use futures_util::stream::Stream;
use mqtt::MqttHub;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Executor, PgPool};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::compression::CompressionLayer;
use tracing::{error, info};
use uuid::Uuid;
use webauthn::{verify_assertion_response, verify_registration_response};

const INDEX_HTML: &str = include_str!("../static/index.html");
const LOGIN_HTML: &str = include_str!("../static/login.html");
const SETUP_HTML: &str = include_str!("../static/setup.html");
const APP_CSS: &str = include_str!("../static/app.css");
const APP_JS: &str = include_str!("../static/app.js");
const MANIFEST_JSON: &str = include_str!("../static/manifest.json");
const DUCKHOSTS_LOGO: &[u8] = include_bytes!("../static/duckhosts-logo.png");
const CHART_JS: &[u8] = include_bytes!("../static/vendor/chart.umd.min.js");
const LEAFLET_JS: &[u8] = include_bytes!("../static/vendor/leaflet.min.js");
const LEAFLET_CSS: &[u8] = include_bytes!("../static/vendor/leaflet.min.css");

#[derive(Clone)]
struct AppState {
    pool: PgPool,
    mqtt: MqttHub,
    auth: AuthManager,
    ha_api_token: Option<String>,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "teslamate_panel=info".into()),
        )
        .init();

    let host = std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3100);

    let db_host = std::env::var("DATABASE_HOST").unwrap_or_else(|_| "database".into());
    let db_port: u16 = std::env::var("DATABASE_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(5432);
    let db_user = std::env::var("DATABASE_USER").unwrap_or_else(|_| "teslamate".into());
    let db_pass = std::env::var("DATABASE_PASS").unwrap_or_default();
    let db_name = std::env::var("DATABASE_NAME").unwrap_or_else(|_| "teslamate".into());

    let mqtt_host = std::env::var("MQTT_HOST").unwrap_or_else(|_| "mosquitto".into());
    let mqtt_port: u16 = std::env::var("MQTT_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1883);
    let mqtt_namespace = std::env::var("MQTT_NAMESPACE").unwrap_or_default();

    let panel_user = std::env::var("PANEL_USER").ok().filter(|s| !s.trim().is_empty());
    let panel_pass = std::env::var("PANEL_PASS").ok().filter(|s| !s.is_empty());
    let ha_api_token = std::env::var("HA_API_TOKEN").ok().filter(|s| s.len() >= 16);
    let data_dir = std::env::var("DATA_DIR").unwrap_or_else(|_| "/data".into());

    let pg_opts = PgConnectOptions::new()
        .host(&db_host)
        .port(db_port)
        .username(&db_user)
        .password(&db_pass)
        .database(&db_name);

    info!("Connecting read-only to PostgreSQL {db_host}:{db_port}/{db_name}...");
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .min_connections(1)
        .acquire_timeout(Duration::from_secs(10))
        .idle_timeout(Duration::from_secs(300))
        .after_connect(|conn, _meta| {
            Box::pin(async move {
                conn.execute("SET SESSION CHARACTERISTICS AS TRANSACTION READ ONLY;")
                    .await?;
                Ok(())
            })
        })
        .connect_lazy_with(pg_opts);

    let mqtt = MqttHub::new();
    mqtt.clone().spawn(mqtt_host, mqtt_port, mqtt_namespace);

    let auth = AuthManager::new(panel_user, panel_pass, &data_dir);
    if auth.needs_setup().await {
        info!("First-run setup active: visit /setup to create your initial admin account.");
    }

    let state = Arc::new(AppState {
        pool,
        mqtt,
        auth,
        ha_api_token,
    });

    let app = Router::new()
        .route("/health", get(health_handler))
        .route("/api/ha/summary", get(api_ha_summary))
        .route("/setup", get(setup_page))
        .route("/login", get(login_page))
        .route("/api/auth/status", get(api_auth_status))
        .route("/api/setup", post(api_setup))
        .route("/api/login", post(api_login))
        .route("/api/logout", post(api_logout))
        .route("/api/me", get(api_me))
        .route("/api/passkeys", get(api_passkeys_list))
        .route("/api/passkeys/:id", delete(api_passkey_delete))
        .route("/api/passkeys/register/options", post(api_passkey_register_options))
        .route("/api/passkeys/register/verify", post(api_passkey_register_verify))
        .route("/api/passkeys/login/options", post(api_passkey_login_options))
        .route("/api/passkeys/login/verify", post(api_passkey_login_verify))
        .route("/api/bootstrap", get(api_bootstrap))
        .route("/api/overview", get(api_overview))
        .route("/api/drives", get(api_drives))
        .route("/api/drives/:id", get(api_drive_detail))
        .route("/api/charges", get(api_charges))
        .route("/api/charges/:id", get(api_charge_detail))
        .route("/api/battery", get(api_battery))
        .route("/api/stats", get(api_stats))
        .route("/api/insights", get(api_insights))
        .route("/api/trips", get(api_trips))
        .route("/api/stream", get(api_stream))
        .route("/static/app.css", get(serve_css))
        .route("/static/app.js", get(serve_js))
        .route("/static/manifest.json", get(serve_manifest))
        .route("/static/duckhosts-logo.png", get(serve_logo))
        .route("/static/vendor/chart.umd.min.js", get(serve_chart_js))
        .route("/static/vendor/leaflet.min.js", get(serve_leaflet_js))
        .route("/static/vendor/leaflet.min.css", get(serve_leaflet_css))
        .route("/", get(index_page))
        .with_state(state)
        .layer(CompressionLayer::new());

    let addr: SocketAddr = format!("{host}:{port}").parse().expect("valid listen addr");
    info!("TeslaMate Panel listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, app).await.expect("serve");
}

fn require_auth(state: &AppState, headers: &HeaderMap) -> Result<String, Response> {
    state.auth.user_from_headers(headers).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "unauthorized" })),
        )
            .into_response()
    })
}

async fn health_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let db_ok = sqlx::query("SELECT 1").execute(&state.pool).await.is_ok();
    let status = if db_ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        Json(serde_json::json!({
            "ok": db_ok,
            "db": if db_ok { "ok" } else { "error" }
        })),
    )
}

fn ct_eq_str(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[derive(Deserialize)]
struct HaSummaryQuery {
    car_id: Option<i64>,
}

async fn api_ha_summary(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<HaSummaryQuery>,
) -> Response {
    let Some(expected) = state.ha_api_token.as_deref() else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "disabled" })),
        )
            .into_response();
    };
    let provided = headers
        .get("x-ha-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if !ct_eq_str(provided, expected) {
        return (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({ "error": "unauthorized" })),
        )
            .into_response();
    }

    let bootstrap = match db::get_bootstrap(&state.pool, &state.mqtt).await {
        Ok(b) => b,
        Err(e) => {
            error!("ha summary bootstrap error: {e}");
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response();
        }
    };
    let Some(car) = q
        .car_id
        .and_then(|id| bootstrap.cars.iter().find(|c| c.id == id))
        .or_else(|| bootstrap.cars.first())
    else {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "no_cars" })),
        )
            .into_response();
    };

    match db::get_overview(&state.pool, &state.mqtt, car.id).await {
        Ok(ov) => {
            let lv = ov.live;
            let state_tr = match lv.state.as_str() {
                "driving" => "Sürüşte",
                "charging" => "Şarj Oluyor",
                "online" => "Çevrimiçi",
                "asleep" => "Uykuda",
                "suspended" => "Uykuya Geçiyor",
                "offline" => "Çevrimdışı",
                "updating" => "Güncelleniyor",
                _ => "Bilinmiyor",
            };
            let loc = lv
                .location_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .map(|s| s.to_string())
                .unwrap_or_else(|| match (lv.latitude, lv.longitude) {
                    (Some(la), Some(lo)) => format!("{la:.4}, {lo:.4}"),
                    _ => "Bilinmiyor".to_string(),
                });
            let doors_open = lv.doors_open.unwrap_or(false)
                || lv.trunk_open.unwrap_or(false)
                || lv.frunk_open.unwrap_or(false);
            let is_charging = lv.state == "charging"
                || lv
                    .charging_state
                    .as_deref()
                    .is_some_and(|s| s.eq_ignore_ascii_case("charging"));
            let time_to_full_min = if is_charging {
                lv.time_to_full_charge
                    .filter(|h| *h >= 0.0)
                    .map(|h| (h * 60.0).round() as i64)
            } else {
                None
            };
            Json(serde_json::json!({
                "car_id": car.id,
                "car_name": car.name,
                "state": lv.state,
                "state_tr": state_tr,
                "is_charging": is_charging,
                "charging_state": lv.charging_state,
                "battery_level": lv.battery_level,
                "usable_battery_level": lv.usable_battery_level,
                "charge_limit_soc": lv.charge_limit_soc,
                "range_km": lv.range_km.map(|v| v.round() as i64),
                "odometer_km": lv.odometer_km.map(|v| v.round() as i64),
                "outside_temp": lv.outside_temp.map(|v| (v * 10.0).round() / 10.0),
                "inside_temp": lv.inside_temp.map(|v| (v * 10.0).round() / 10.0),
                "locked": lv.locked.unwrap_or(true),
                "sentry_mode": lv.sentry_mode.unwrap_or(false),
                "is_climate_on": lv.is_climate_on.unwrap_or(false),
                "plugged_in": lv.plugged_in.unwrap_or(false),
                "doors_open": doors_open,
                "speed_kmh": lv.speed_kmh.unwrap_or(0),
                "charger_power_kw": if is_charging { lv.charger_power_kw.unwrap_or(0) } else { 0 },
                "charge_type": if is_charging { lv.charge_type } else { None },
                "charger_phases": lv.charger_phases,
                "charger_voltage": lv.charger_voltage,
                "charger_current": lv.charger_current,
                "time_to_full_charge_hours": if is_charging { lv.time_to_full_charge } else { None },
                "time_to_full_charge_min": time_to_full_min,
                "charge_energy_added_kwh": lv.charge_energy_added.map(|v| (v * 100.0).round() / 100.0),
                "location_name": loc,
                "firmware": lv.firmware,
                "battery_health_pct": ov.kpis.battery_health_pct.map(|v| (v * 10.0).round() / 10.0),
                "tpms_fl": lv.tpms_fl,
                "tpms_fr": lv.tpms_fr,
                "tpms_rl": lv.tpms_rl,
                "tpms_rr": lv.tpms_rr,
            }))
            .into_response()
        }
        Err(e) => {
            error!("ha summary overview error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

async fn index_page(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if state.auth.needs_setup().await {
        return Redirect::to("/setup").into_response();
    }
    if state.auth.user_from_headers(&headers).is_none() {
        return Redirect::to("/login").into_response();
    }
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        INDEX_HTML,
    )
        .into_response()
}

async fn setup_page(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if !state.auth.needs_setup().await {
        if state.auth.user_from_headers(&headers).is_some() {
            return Redirect::to("/").into_response();
        }
        return Redirect::to("/login").into_response();
    }
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        SETUP_HTML,
    )
        .into_response()
}

async fn login_page(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if state.auth.needs_setup().await {
        return Redirect::to("/setup").into_response();
    }
    if state.auth.user_from_headers(&headers).is_some() {
        return Redirect::to("/").into_response();
    }
    (
        [(header::CONTENT_TYPE, "text/html; charset=utf-8")],
        LOGIN_HTML,
    )
        .into_response()
}

async fn api_auth_status(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    let needs_setup = state.auth.needs_setup().await;
    let username = if needs_setup {
        None
    } else {
        state.auth.user_from_headers(&headers)
    };
    let authenticated = username.is_some();
    let passkey_count = state.auth.passkey_count().await;
    Json(serde_json::json!({
        "needs_setup": needs_setup,
        "authenticated": authenticated,
        "username": username,
        "has_passkeys": passkey_count > 0,
        "passkey_count": passkey_count
    }))
    .into_response()
}

#[derive(Deserialize)]
struct SetupReq {
    username: String,
    password: String,
}

async fn api_setup(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<SetupReq>,
) -> Response {
    let is_https = AuthManager::is_https(&headers);
    match state.auth.complete_setup(&req.username, &req.password).await {
        Ok(token) => {
            info!("First-run setup completed for user '{}'.", req.username.trim());
            let mut resp = (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response();
            if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_session_cookie(&token, is_https)) {
                resp.headers_mut().insert(header::SET_COOKIE, hv);
            }
            resp
        }
        Err(SetupError::AlreadyConfigured) => (
            StatusCode::FORBIDDEN,
            Json(serde_json::json!({ "ok": false, "code": "already_configured" })),
        )
            .into_response(),
        Err(SetupError::InvalidInput(code)) => (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({ "ok": false, "code": code })),
        )
            .into_response(),
        Err(SetupError::Io(e)) => {
            error!("setup io error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "ok": false, "code": "io_error" })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct LoginReq {
    username: String,
    password: String,
}

async fn api_login(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<LoginReq>,
) -> Response {
    if state.auth.needs_setup().await {
        return (
            StatusCode::PRECONDITION_REQUIRED,
            Json(serde_json::json!({ "ok": false, "code": "needs_setup" })),
        )
            .into_response();
    }
    let ip = AuthManager::client_ip(&headers);
    let is_https = AuthManager::is_https(&headers);
    match state
        .auth
        .verify_credentials(&ip, req.username.trim(), &req.password)
        .await
    {
        Ok(token) => {
            let mut resp = (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response();
            if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_session_cookie(&token, is_https)) {
                resp.headers_mut().insert(header::SET_COOKIE, hv);
            }
            resp
        }
        Err((remaining, Some(secs))) => (
            StatusCode::TOO_MANY_REQUESTS,
            Json(serde_json::json!({
                "ok": false,
                "code": "rate_limited",
                "retry_minutes": (secs + 59) / 60,
                "remaining": remaining
            })),
        )
            .into_response(),
        Err((remaining, None)) => (
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({
                "ok": false,
                "code": "invalid_credentials",
                "remaining": remaining
            })),
        )
            .into_response(),
    }
}

async fn api_logout(headers: HeaderMap) -> Response {
    let is_https = AuthManager::is_https(&headers);
    let mut resp = (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response();
    if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_clear_cookie(is_https)) {
        resp.headers_mut().insert(header::SET_COOKIE, hv);
    }
    resp
}

// =========================================================================
// WEBAUTHN PASSKEY (APPLE KEYCHAIN / TOUCH ID / FACE ID) AUTH
// =========================================================================

fn format_passkey_json(p: &StoredPasskey) -> Value {
    json!({
        "id": p.id,
        "label": if p.label.trim().is_empty() { "Registered Device" } else { p.label.as_str() },
        "username": if p.username.trim().is_empty() { None } else { Some(p.username.as_str()) },
        "provider": passkey_provider_name(p.aaguid.as_deref()),
        "aaguid": p.aaguid,
        "transports": p.transports,
        "created_at": p.created_at,
        "last_used_at": p.last_used_at
    })
}

async fn api_passkeys_list(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    let items: Vec<Value> = state
        .auth
        .list_passkeys()
        .await
        .iter()
        .map(format_passkey_json)
        .collect();
    Json(json!({ "ok": true, "passkeys": items })).into_response()
}

async fn api_passkey_register_options(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Response {
    let active_user = match require_auth(&state, &headers) {
        Ok(u) => u,
        Err(r) => return r,
    };
    let (rp_id, expected_origin) = match state.auth.resolve_webauthn_rp(&headers) {
        Ok(pair) => pair,
        Err(msg) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "code": "invalid_origin", "message": msg })),
            )
                .into_response();
        }
    };

    let mut ch_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut ch_bytes);
    let challenge_b64 = URL_SAFE_NO_PAD.encode(ch_bytes);
    let challenge_id = Uuid::new_v4().to_string();

    state
        .auth
        .store_challenge(
            challenge_id.clone(),
            WebAuthnChallenge {
                challenge_b64: challenge_b64.clone(),
                kind: "register",
                rp_id: rp_id.clone(),
                expected_origin,
                username: Some(active_user.clone()),
                created_at: Instant::now(),
            },
        )
        .await;

    let exclude_credentials: Vec<Value> = state
        .auth
        .list_passkeys()
        .await
        .into_iter()
        .map(|p| {
            if p.transports.is_empty() {
                json!({ "type": "public-key", "id": p.credential_id })
            } else {
                json!({ "type": "public-key", "id": p.credential_id, "transports": p.transports })
            }
        })
        .collect();

    let user_handle =
        URL_SAFE_NO_PAD.encode(format!("teslamate-panel:{active_user}").as_bytes());

    Json(json!({
        "ok": true,
        "challengeId": challenge_id,
        "publicKey": {
            "challenge": challenge_b64,
            "rp": {
                "name": "Panel for TeslaMate",
                "id": rp_id
            },
            "user": {
                "id": user_handle,
                "name": active_user,
                "displayName": format!("Panel for TeslaMate ({active_user})")
            },
            "pubKeyCredParams": [
                { "type": "public-key", "alg": -7 }
            ],
            "authenticatorSelection": {
                "residentKey": "required",
                "requireResidentKey": true,
                "userVerification": "required"
            },
            "timeout": 120000,
            "attestation": "none",
            "excludeCredentials": exclude_credentials
        }
    }))
    .into_response()
}

async fn api_passkey_register_verify(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(raw): Json<Value>,
) -> Response {
    let active_user = match require_auth(&state, &headers) {
        Ok(u) => u,
        Err(r) => return r,
    };

    let challenge_id = raw
        .get("challengeId")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let Some(stored) = state.auth.take_challenge(challenge_id, "register").await else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "code": "challenge_expired" })),
        )
            .into_response();
    };

    let Some(cred) = raw.get("credential") else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "ok": false, "code": "missing_credential" })),
        )
            .into_response();
    };
    let raw_id = cred
        .get("rawId")
        .and_then(|v| v.as_str())
        .or_else(|| cred.get("id").and_then(|v| v.as_str()))
        .unwrap_or("");
    let Some(resp) = cred.get("response") else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "ok": false, "code": "missing_response" })),
        )
            .into_response();
    };
    let client_data_b64 = resp
        .get("clientDataJSON")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let attestation_b64 = resp
        .get("attestationObject")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let verified = match verify_registration_response(
        client_data_b64,
        attestation_b64,
        raw_id,
        &stored.challenge_b64,
        &stored.expected_origin,
        &stored.rp_id,
    ) {
        Ok(v) => v,
        Err(msg) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "code": "verification_failed", "message": msg })),
            )
                .into_response();
        }
    };

    let ua: String = headers
        .get(header::USER_AGENT)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .chars()
        .take(200)
        .collect();

    let requested_label = raw
        .get("label")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    if requested_label.chars().count() > 80 {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "ok": false, "code": "label_too_long" })),
        )
            .into_response();
    }
    let final_label = if requested_label.is_empty() {
        default_label_from_ua(&ua)
    } else {
        requested_label.to_string()
    };

    let allowed_transports = ["internal", "hybrid", "usb", "nfc", "ble"];
    let transports: Vec<String> = resp
        .get("transports")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str())
                .filter(|t| allowed_transports.contains(t))
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();

    let owner = stored.username.unwrap_or(active_user);
    let pk = StoredPasskey {
        id: Uuid::new_v4().to_string(),
        credential_id: verified.credential_id_b64,
        public_key_x: verified.public_key_x_b64,
        public_key_y: verified.public_key_y_b64,
        sign_count: verified.sign_count,
        label: final_label,
        username: owner,
        transports,
        aaguid: verified.aaguid,
        user_agent: ua,
        created_at: now_iso(),
        last_used_at: None,
    };

    match state.auth.add_passkey(pk).await {
        Ok(created) => {
            info!("Registered new passkey '{}' ({})", created.label, created.id);
            (
                StatusCode::CREATED,
                Json(json!({ "ok": true, "passkey": format_passkey_json(&created) })),
            )
                .into_response()
        }
        Err(PasskeyStoreError::AlreadyRegistered) => (
            StatusCode::CONFLICT,
            Json(json!({ "ok": false, "code": "already_registered" })),
        )
            .into_response(),
        Err(PasskeyStoreError::Io(e)) => {
            error!("passkey persist error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "ok": false, "code": "io_error" })),
            )
                .into_response()
        }
        Err(PasskeyStoreError::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "code": "not_found" })),
        )
            .into_response(),
    }
}

async fn api_passkey_delete(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(passkey_id): Path<String>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match state.auth.delete_passkey(&passkey_id).await {
        Ok(()) => {
            info!("Deleted passkey {}", passkey_id);
            Json(json!({ "ok": true, "id": passkey_id })).into_response()
        }
        Err(PasskeyStoreError::NotFound) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "code": "not_found" })),
        )
            .into_response(),
        Err(PasskeyStoreError::Io(e)) => {
            error!("passkey delete io error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "ok": false, "code": "io_error" })),
            )
                .into_response()
        }
        Err(PasskeyStoreError::AlreadyRegistered) => (
            StatusCode::CONFLICT,
            Json(json!({ "ok": false, "code": "conflict" })),
        )
            .into_response(),
    }
}

async fn api_passkey_login_options(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    raw_body: Option<Json<Value>>,
) -> Response {
    if state.auth.needs_setup().await {
        return (
            StatusCode::PRECONDITION_REQUIRED,
            Json(json!({ "ok": false, "code": "needs_setup" })),
        )
            .into_response();
    }
    let ip = AuthManager::client_ip(&headers);
    if let Some(secs) = state.auth.check_ban(&ip).await {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "ok": false,
                "code": "rate_limited",
                "retry_minutes": (secs + 59) / 60,
                "remaining": 0
            })),
        )
            .into_response();
    }

    let passkeys = state.auth.list_passkeys().await;
    if passkeys.is_empty() {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({ "ok": false, "code": "no_passkeys" })),
        )
            .into_response();
    }

    let (rp_id, expected_origin) = match state.auth.resolve_webauthn_rp(&headers) {
        Ok(pair) => pair,
        Err(msg) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({ "ok": false, "code": "invalid_origin", "message": msg })),
            )
                .into_response();
        }
    };

    let conditional = raw_body
        .as_ref()
        .and_then(|j| j.get("conditional"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);

    let mut ch_bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut ch_bytes);
    let challenge_b64 = URL_SAFE_NO_PAD.encode(ch_bytes);
    let challenge_id = Uuid::new_v4().to_string();

    state
        .auth
        .store_challenge(
            challenge_id.clone(),
            WebAuthnChallenge {
                challenge_b64: challenge_b64.clone(),
                kind: "login",
                rp_id: rp_id.clone(),
                expected_origin,
                username: None,
                created_at: Instant::now(),
            },
        )
        .await;

    let allow_credentials: Vec<Value> = if conditional {
        vec![]
    } else {
        passkeys
            .into_iter()
            .map(|p| {
                if p.transports.is_empty() {
                    json!({ "type": "public-key", "id": p.credential_id })
                } else {
                    json!({ "type": "public-key", "id": p.credential_id, "transports": p.transports })
                }
            })
            .collect()
    };

    Json(json!({
        "ok": true,
        "challengeId": challenge_id,
        "publicKey": {
            "challenge": challenge_b64,
            "rpId": rp_id,
            "timeout": 120000,
            "userVerification": "required",
            "allowCredentials": allow_credentials
        }
    }))
    .into_response()
}

async fn api_passkey_login_verify(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(raw): Json<Value>,
) -> Response {
    if state.auth.needs_setup().await {
        return (
            StatusCode::PRECONDITION_REQUIRED,
            Json(json!({ "ok": false, "code": "needs_setup" })),
        )
            .into_response();
    }
    let ip = AuthManager::client_ip(&headers);
    if let Some(secs) = state.auth.check_ban(&ip).await {
        return (
            StatusCode::TOO_MANY_REQUESTS,
            Json(json!({
                "ok": false,
                "code": "rate_limited",
                "retry_minutes": (secs + 59) / 60,
                "remaining": 0
            })),
        )
            .into_response();
    }

    let challenge_id = raw
        .get("challengeId")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let Some(stored) = state.auth.take_challenge(challenge_id, "login").await else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({ "ok": false, "code": "challenge_expired" })),
        )
            .into_response();
    };

    let Some(cred) = raw.get("credential") else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "ok": false, "code": "missing_credential" })),
        )
            .into_response();
    };
    let cred_id = cred
        .get("rawId")
        .and_then(|v| v.as_str())
        .or_else(|| cred.get("id").and_then(|v| v.as_str()))
        .map(|s| s.trim().trim_end_matches('='))
        .unwrap_or("");
    let Some(resp) = cred.get("response") else {
        return (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "ok": false, "code": "missing_response" })),
        )
            .into_response();
    };
    let client_data_b64 = resp
        .get("clientDataJSON")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let auth_data_b64 = resp
        .get("authenticatorData")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let sig_b64 = resp
        .get("signature")
        .and_then(|v| v.as_str())
        .unwrap_or("");

    let Some(passkey_row) = state.auth.find_passkey_by_credential_id(cred_id).await else {
        let (remaining, ban_secs) = state.auth.record_failed_attempt(&ip).await;
        if let Some(secs) = ban_secs {
            return (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "ok": false,
                    "code": "rate_limited",
                    "retry_minutes": (secs + 59) / 60,
                    "remaining": 0
                })),
            )
                .into_response();
        }
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "ok": false, "code": "invalid_passkey", "remaining": remaining })),
        )
            .into_response();
    };

    let verified = match verify_assertion_response(
        client_data_b64,
        auth_data_b64,
        sig_b64,
        &passkey_row.public_key_x,
        &passkey_row.public_key_y,
        passkey_row.sign_count,
        &stored.challenge_b64,
        &stored.expected_origin,
        &stored.rp_id,
    ) {
        Ok(v) => v,
        Err(_) => {
            let (remaining, ban_secs) = state.auth.record_failed_attempt(&ip).await;
            if let Some(secs) = ban_secs {
                return (
                    StatusCode::TOO_MANY_REQUESTS,
                    Json(json!({
                        "ok": false,
                        "code": "rate_limited",
                        "retry_minutes": (secs + 59) / 60,
                        "remaining": 0
                    })),
                )
                    .into_response();
            }
            return (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "ok": false, "code": "verification_failed", "remaining": remaining })),
            )
                .into_response();
        }
    };

    state.auth.clear_attempts(&ip).await;
    state
        .auth
        .touch_passkey_usage(&passkey_row.id, verified.new_sign_count)
        .await;

    let owner = if passkey_row.username.trim().is_empty() {
        state.auth.default_username().await
    } else {
        passkey_row.username.clone()
    };
    let token = state.auth.issue_token(&owner);
    let is_https = AuthManager::is_https(&headers);

    let mut http_resp = (
        StatusCode::OK,
        Json(json!({
            "ok": true,
            "username": owner,
            "passkeyLabel": passkey_row.label
        })),
    )
        .into_response();
    if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_session_cookie(&token, is_https)) {
        http_resp.headers_mut().insert(header::SET_COOKIE, hv);
    }
    http_resp
}

async fn api_me(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    match require_auth(&state, &headers) {
        Ok(user) => Json(serde_json::json!({ "ok": true, "username": user })).into_response(),
        Err(r) => r,
    }
}

async fn api_bootstrap(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match db::get_bootstrap(&state.pool, &state.mqtt).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("bootstrap error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct CarQuery {
    car_id: i64,
}

async fn api_overview(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<CarQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match db::get_overview(&state.pool, &state.mqtt, q.car_id).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("overview error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct DrivesQuery {
    car_id: i64,
    days: Option<i64>,
    limit: Option<i64>,
    offset: Option<i64>,
    q: Option<String>,
}

async fn api_drives(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<DrivesQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    let days = q.days.filter(|&d| d > 0);
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let offset = q.offset.unwrap_or(0).max(0);
    match db::get_drives(&state.pool, q.car_id, days, limit, offset, q.q.as_deref()).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("drives error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

async fn api_drive_detail(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match db::get_drive_detail(&state.pool, id).await {
        Ok(Some(data)) => Json(data).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "not_found" })),
        )
            .into_response(),
        Err(e) => {
            error!("drive detail error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct ChargesQuery {
    car_id: i64,
    days: Option<i64>,
    #[serde(rename = "type")]
    charge_type: Option<String>,
    limit: Option<i64>,
    offset: Option<i64>,
}

async fn api_charges(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<ChargesQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    let days = q.days.filter(|&d| d > 0);
    let ct = q.charge_type.unwrap_or_else(|| "all".into());
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let offset = q.offset.unwrap_or(0).max(0);
    match db::get_charges(&state.pool, q.car_id, days, &ct, limit, offset).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("charges error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

async fn api_charge_detail(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match db::get_charge_detail(&state.pool, id).await {
        Ok(Some(data)) => Json(data).into_response(),
        Ok(None) => (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({ "error": "not_found" })),
        )
            .into_response(),
        Err(e) => {
            error!("charge detail error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

async fn api_battery(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<CarQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match db::get_battery_health(&state.pool, q.car_id).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("battery error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

#[derive(Deserialize)]
struct StatsQuery {
    car_id: i64,
    days: Option<i64>,
}

async fn api_stats(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<StatsQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    let days = q.days.filter(|&d| d > 0);
    match db::get_stats(&state.pool, q.car_id, days).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("stats error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

async fn api_insights(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<StatsQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    let days = q.days.filter(|&d| d > 0);
    match db::get_insights(&state.pool, q.car_id, days).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("insights error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

async fn api_trips(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<StatsQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    let days = q.days.filter(|&d| d > 0);
    match db::get_trips_and_map(&state.pool, q.car_id, days).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("trips error: {e}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": "database_error" })),
            )
                .into_response()
        }
    }
}

#[derive(Serialize)]
struct SseInitPayload {
    ready: bool,
}

async fn api_stream(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, Response> {
    require_auth(&state, &headers)?;
    let rx = state.mqtt.subscribe();
    let init = serde_json::to_string(&SseInitPayload { ready: true }).unwrap_or_default();

    let init_stream = tokio_stream::once(Ok(Event::default().event("init").data(init)));
    let live_stream = BroadcastStream::new(rx).filter_map(|item| match item {
        Ok(upd) => serde_json::to_string(&upd)
            .ok()
            .map(|data| Ok(Event::default().event("telemetry").data(data))),
        Err(_) => None,
    });

    Ok(Sse::new(init_stream.chain(live_stream))
        .keep_alive(KeepAlive::new().interval(Duration::from_secs(20)).text("ping")))
}

async fn serve_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        APP_CSS,
    )
}
async fn serve_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        APP_JS,
    )
}
async fn serve_manifest() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/manifest+json; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=3600"),
        ],
        MANIFEST_JSON,
    )
}
async fn serve_logo() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        DUCKHOSTS_LOGO,
    )
}
async fn serve_chart_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        CHART_JS,
    )
}
async fn serve_leaflet_js() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "application/javascript; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LEAFLET_JS,
    )
}
async fn serve_leaflet_css() -> impl IntoResponse {
    (
        [
            (header::CONTENT_TYPE, "text/css; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=86400"),
        ],
        LEAFLET_CSS,
    )
}
