mod auth;
mod db;
mod mqtt;

use auth::{AuthManager, SetupError};
use axum::extract::{Path, Query, State};
use axum::http::{header, HeaderMap, HeaderValue, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use futures_util::stream::Stream;
use mqtt::MqttHub;
use serde::{Deserialize, Serialize};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{Executor, PgPool};
use std::convert::Infallible;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::compression::CompressionLayer;
use tracing::{error, info};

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
        .route("/api/live", get(api_live))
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
    let authenticated = !needs_setup && state.auth.user_from_headers(&headers).is_some();
    Json(serde_json::json!({
        "needs_setup": needs_setup,
        "authenticated": authenticated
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
    Json(req): Json<SetupReq>,
) -> Response {
    match state.auth.complete_setup(&req.username, &req.password).await {
        Ok(token) => {
            info!("First-run setup completed for user '{}'.", req.username.trim());
            let mut resp = (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response();
            if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_session_cookie(&token)) {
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
    match state
        .auth
        .verify_credentials(&ip, req.username.trim(), &req.password)
        .await
    {
        Ok(token) => {
            let mut resp = (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response();
            if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_session_cookie(&token)) {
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

async fn api_logout() -> Response {
    let mut resp = (StatusCode::OK, Json(serde_json::json!({ "ok": true }))).into_response();
    if let Ok(hv) = HeaderValue::from_str(&AuthManager::build_clear_cookie()) {
        resp.headers_mut().insert(header::SET_COOKIE, hv);
    }
    resp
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

async fn api_live(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(q): Query<CarQuery>,
) -> Response {
    if let Err(r) = require_auth(&state, &headers) {
        return r;
    }
    match db::get_live_cockpit(&state.pool, &state.mqtt, q.car_id).await {
        Ok(data) => Json(data).into_response(),
        Err(e) => {
            error!("live cockpit error: {e}");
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
