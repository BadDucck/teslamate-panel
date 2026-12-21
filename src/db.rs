use crate::mqtt::MqttHub;
use chrono::{DateTime, NaiveDateTime, Utc};
use serde::Serialize;
use sqlx::{PgPool, Row};
use std::collections::HashMap;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use tokio::sync::RwLock;

static BATTERY_CACHE: OnceLock<RwLock<HashMap<i64, (Instant, BatteryHealthSummary)>>> = OnceLock::new();
const BATTERY_CACHE_TTL: Duration = Duration::from_secs(300);

fn dt_iso(ndt: NaiveDateTime) -> String {
    DateTime::<Utc>::from_naive_utc_and_offset(ndt, Utc).to_rfc3339()
}

fn dt_opt_iso(ndt: Option<NaiveDateTime>) -> Option<String> {
    ndt.map(dt_iso)
}

fn downsample<T: Clone>(items: Vec<T>, max_points: usize) -> Vec<T> {
    let n = items.len();
    if n <= max_points || max_points < 3 {
        return items;
    }
    let mut out = Vec::with_capacity(max_points);
    let step = (n - 1) as f64 / (max_points - 1) as f64;
    for i in 0..max_points {
        let idx = ((i as f64) * step).round() as usize;
        out.push(items[idx.min(n - 1)].clone());
    }
    out
}

fn fallback_location(addr: Option<String>, lat: Option<f64>, lng: Option<f64>) -> String {
    if let Some(a) = addr {
        let t = a.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    if let (Some(la), Some(lo)) = (lat, lng) {
        return format!("{:.4}, {:.4}", la, lo);
    }
    String::new()
}

fn active_tz() -> String {
    std::env::var("TZ")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '_' | '-' | '+')))
        .unwrap_or_else(|| "UTC".into())
}

#[derive(Serialize)]
pub struct SettingsInfo {
    pub unit_of_length: String,
    pub unit_of_temperature: String,
    pub unit_of_pressure: String,
    pub preferred_range: String,
    pub base_url: Option<String>,
}

#[derive(Serialize)]
pub struct CarSummary {
    pub id: i64,
    pub name: String,
    pub model: Option<String>,
    pub trim_badging: Option<String>,
    pub marketing_name: Option<String>,
    pub exterior_color: Option<String>,
    pub wheel_type: Option<String>,
    pub vin: Option<String>,
    pub efficiency_wh_km: Option<f64>,
    pub lfp_battery: bool,
    pub state: String,
    pub battery_level: Option<i32>,
    pub usable_battery_level: Option<i32>,
    pub range_km: Option<f64>,
    pub odometer_km: Option<f64>,
    pub firmware: Option<String>,
    pub last_seen: Option<String>,
}

#[derive(Serialize)]
pub struct DbStats {
    pub total_drives: i64,
    pub total_charges: i64,
    pub total_positions: i64,
    pub mqtt_connected: bool,
}

#[derive(Serialize)]
pub struct BootstrapResponse {
    pub settings: SettingsInfo,
    pub cars: Vec<CarSummary>,
    pub db_stats: DbStats,
}

pub async fn get_settings(pool: &PgPool) -> Result<SettingsInfo, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT
            COALESCE(unit_of_length::text, 'km') AS unit_of_length,
            COALESCE(unit_of_temperature::text, 'C') AS unit_of_temperature,
            COALESCE(unit_of_pressure::text, 'bar') AS unit_of_pressure,
            COALESCE(preferred_range::text, 'rated') AS preferred_range,
            base_url
        FROM settings
        LIMIT 1
        "#,
    )
    .fetch_optional(pool)
    .await?;

    if let Some(r) = row {
        Ok(SettingsInfo {
            unit_of_length: r.try_get("unit_of_length").unwrap_or_else(|_| "km".into()),
            unit_of_temperature: r.try_get("unit_of_temperature").unwrap_or_else(|_| "C".into()),
            unit_of_pressure: r.try_get("unit_of_pressure").unwrap_or_else(|_| "bar".into()),
            preferred_range: r.try_get("preferred_range").unwrap_or_else(|_| "rated".into()),
            base_url: r.try_get("base_url").ok(),
        })
    } else {
        Ok(SettingsInfo {
            unit_of_length: "km".into(),
            unit_of_temperature: "C".into(),
            unit_of_pressure: "bar".into(),
            preferred_range: "rated".into(),
            base_url: None,
        })
    }
}

pub async fn get_bootstrap(pool: &PgPool, mqtt: &MqttHub) -> Result<BootstrapResponse, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let mqtt_all = mqtt.snapshot_all().await;

    let rows = sqlx::query(
        r#"
        SELECT
            c.id::bigint AS id,
            COALESCE(c.name, 'Tesla #' || c.id::text) AS name,
            c.model,
            c.trim_badging,
            c.marketing_name,
            c.exterior_color,
            c.wheel_type,
            c.vin,
            (c.efficiency * 1000.0)::float8 AS efficiency_wh_km,
            COALESCE(cs.lfp_battery, false) AS lfp_battery,
            lp.battery_level::int AS battery_level,
            lp.usable_battery_level::int AS usable_battery_level,
            CASE WHEN $1 = 'ideal' THEN lp.ideal_battery_range_km::float8 ELSE lp.rated_battery_range_km::float8 END AS range_km,
            lp.odometer::float8 AS odometer_km,
            lp.date AS last_pos_date,
            ls.state::text AS last_state,
            lu.version AS firmware
        FROM cars c
        LEFT JOIN car_settings cs ON cs.id = c.settings_id
        LEFT JOIN LATERAL (
            SELECT date, battery_level, usable_battery_level, ideal_battery_range_km, rated_battery_range_km, odometer
            FROM positions
            WHERE car_id = c.id AND ideal_battery_range_km IS NOT NULL
            ORDER BY date DESC
            LIMIT 1
        ) lp ON true
        LEFT JOIN LATERAL (
            SELECT state
            FROM states
            WHERE car_id = c.id
            ORDER BY start_date DESC
            LIMIT 1
        ) ls ON true
        LEFT JOIN LATERAL (
            SELECT split_part(version, ' ', 1) AS version
            FROM updates
            WHERE car_id = c.id
            ORDER BY start_date DESC
            LIMIT 1
        ) lu ON true
        ORDER BY c.display_priority ASC, c.id ASC
        "#,
    )
    .bind(&settings.preferred_range)
    .fetch_all(pool)
    .await?;

    let mut cars = Vec::with_capacity(rows.len());
    for r in rows {
        let id: i64 = r.try_get("id")?;
        let live = mqtt_all.get(&id);
        let live_str = |k: &str| -> Option<String> {
            live.and_then(|m| m.get(k))
                .filter(|v| !v.is_empty() && *v != "nil")
                .cloned()
        };

        let db_state: Option<String> = r.try_get("last_state").ok();
        let state = live_str("state").or(db_state).unwrap_or_else(|| "offline".into());

        let battery_level = live_str("battery_level")
            .and_then(|s| s.parse::<i32>().ok())
            .or_else(|| r.try_get("battery_level").ok().flatten());

        let usable_battery_level = live_str("usable_battery_level")
            .and_then(|s| s.parse::<i32>().ok())
            .or_else(|| r.try_get("usable_battery_level").ok().flatten());

        let range_key = if settings.preferred_range == "ideal" {
            "ideal_battery_range_km"
        } else {
            "rated_battery_range_km"
        };
        let range_km = live_str(range_key)
            .and_then(|s| s.parse::<f64>().ok())
            .or_else(|| r.try_get("range_km").ok().flatten());

        let odometer_km = live_str("odometer")
            .and_then(|s| s.parse::<f64>().ok())
            .or_else(|| r.try_get("odometer_km").ok().flatten());

        let firmware = live_str("version")
            .map(|v| v.split_whitespace().next().unwrap_or(&v).to_string())
            .or_else(|| r.try_get("firmware").ok().flatten());

        let last_pos: Option<NaiveDateTime> = r.try_get("last_pos_date").ok().flatten();
        let last_seen = live_str("since").or_else(|| dt_opt_iso(last_pos));

        cars.push(CarSummary {
            id,
            name: r.try_get("name")?,
            model: r.try_get("model").ok().flatten(),
            trim_badging: r.try_get("trim_badging").ok().flatten(),
            marketing_name: r.try_get("marketing_name").ok().flatten(),
            exterior_color: r.try_get("exterior_color").ok().flatten(),
            wheel_type: r.try_get("wheel_type").ok().flatten(),
            vin: r.try_get("vin").ok().flatten(),
            efficiency_wh_km: r.try_get("efficiency_wh_km").ok().flatten(),
            lfp_battery: r.try_get("lfp_battery").unwrap_or(false),
            state,
            battery_level,
            usable_battery_level,
            range_km,
            odometer_km,
            firmware,
            last_seen,
        });
    }

    let stats_row = sqlx::query(
        r#"
        SELECT
            (SELECT count(*)::bigint FROM drives) AS total_drives,
            (SELECT count(*)::bigint FROM charging_processes) AS total_charges,
            (SELECT reltuples::bigint FROM pg_class WHERE relname = 'positions') AS total_positions
        "#,
    )
    .fetch_one(pool)
    .await?;

    let db_stats = DbStats {
        total_drives: stats_row.try_get("total_drives").unwrap_or(0),
        total_charges: stats_row.try_get("total_charges").unwrap_or(0),
        total_positions: stats_row.try_get("total_positions").unwrap_or(0),
        mqtt_connected: mqtt.is_connected(),
    };

    Ok(BootstrapResponse {
        settings,
        cars,
        db_stats,
    })
}

#[derive(Serialize)]
pub struct LiveCarStatus {
    pub car_id: i64,
    pub state: String,
    pub since: Option<String>,
    pub battery_level: Option<i32>,
    pub usable_battery_level: Option<i32>,
    pub charge_limit_soc: Option<i32>,
    pub range_km: Option<f64>,
    pub est_range_km: Option<f64>,
    pub odometer_km: Option<f64>,
    pub speed_kmh: Option<i32>,
    pub power_kw: Option<i32>,
    pub charger_power_kw: Option<i32>,
    pub charger_voltage: Option<i32>,
    pub charger_current: Option<i32>,
    pub charging_state: Option<String>,
    pub time_to_full_charge: Option<f64>,
    pub charge_energy_added: Option<f64>,
    pub inside_temp: Option<f64>,
    pub outside_temp: Option<f64>,
    pub is_climate_on: Option<bool>,
    pub locked: Option<bool>,
    pub sentry_mode: Option<bool>,
    pub plugged_in: Option<bool>,
    pub doors_open: Option<bool>,
    pub windows_open: Option<bool>,
    pub frunk_open: Option<bool>,
    pub trunk_open: Option<bool>,
    pub update_available: Option<bool>,
    pub firmware: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub elevation: Option<i32>,
    pub heading: Option<i32>,
    pub location_name: Option<String>,
    pub tpms_fl: Option<f64>,
    pub tpms_fr: Option<f64>,
    pub tpms_rl: Option<f64>,
    pub tpms_rr: Option<f64>,
}

#[derive(Serialize)]
pub struct OverviewKpis {
    pub total_distance_km: f64,
    pub total_drives: i64,
    pub total_charges: i64,
    pub total_energy_added_kwh: f64,
    pub total_energy_used_kwh: f64,
    pub charging_efficiency_pct: Option<f64>,
    pub avg_consumption_wh_km: Option<f64>,
    pub battery_health_pct: Option<f64>,
    pub estimated_capacity_kwh: Option<f64>,
    pub full_range_km: Option<f64>,
    pub last_30d_km: f64,
    pub last_30d_drives: i64,
}

#[derive(Serialize)]
pub struct DriveRow {
    pub id: i64,
    pub start_date: String,
    pub end_date: Option<String>,
    pub start_address: String,
    pub end_address: String,
    pub start_lat: Option<f64>,
    pub start_lng: Option<f64>,
    pub end_lat: Option<f64>,
    pub end_lng: Option<f64>,
    pub distance_km: f64,
    pub duration_min: i32,
    pub start_battery: Option<i32>,
    pub end_battery: Option<i32>,
    pub avg_speed_kmh: Option<f64>,
    pub max_speed_kmh: Option<i32>,
    pub max_power_kw: Option<i32>,
    pub outside_temp: Option<f64>,
    pub energy_kwh: Option<f64>,
    pub consumption_wh_km: Option<f64>,
    pub ascent_m: Option<i32>,
    pub descent_m: Option<i32>,
}

#[derive(Serialize)]
pub struct ChargeRow {
    pub id: i64,
    pub start_date: String,
    pub end_date: Option<String>,
    pub location: String,
    pub charge_type: String,
    pub duration_min: i32,
    pub start_battery: Option<i32>,
    pub end_battery: Option<i32>,
    pub energy_added_kwh: f64,
    pub energy_used_kwh: f64,
    pub efficiency_pct: Option<f64>,
    pub avg_power_kw: Option<f64>,
    pub range_added_km: Option<f64>,
    pub outside_temp: Option<f64>,
    pub cost: Option<f64>,
    pub odometer_km: Option<f64>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}

#[derive(Serialize)]
pub struct SocPoint {
    pub t: String,
    pub soc: i32,
    pub range_km: Option<f64>,
}

#[derive(Serialize)]
pub struct OverviewResponse {
    pub live: LiveCarStatus,
    pub kpis: OverviewKpis,
    pub recent_drives: Vec<DriveRow>,
    pub recent_charges: Vec<ChargeRow>,
    pub soc_history_7d: Vec<SocPoint>,
}

fn parse_mqtt_i32(m: &HashMap<String, String>, k: &str) -> Option<i32> {
    m.get(k).and_then(|v| v.parse::<i32>().ok())
}
fn parse_mqtt_f64(m: &HashMap<String, String>, k: &str) -> Option<f64> {
    m.get(k).and_then(|v| v.parse::<f64>().ok())
}
fn parse_mqtt_bool(m: &HashMap<String, String>, k: &str) -> Option<bool> {
    m.get(k).and_then(|v| match v.as_str() {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    })
}
fn parse_mqtt_str(m: &HashMap<String, String>, k: &str) -> Option<String> {
    m.get(k)
        .filter(|v| !v.is_empty() && *v != "nil")
        .cloned()
}

pub async fn get_overview(
    pool: &PgPool,
    mqtt: &MqttHub,
    car_id: i64,
) -> Result<OverviewResponse, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let m = mqtt.snapshot_car(car_id).await;

    let pos = sqlx::query(
        r#"
        SELECT
            date,
            battery_level::int AS battery_level,
            usable_battery_level::int AS usable_battery_level,
            ideal_battery_range_km::float8 AS ideal_range,
            rated_battery_range_km::float8 AS rated_range,
            est_battery_range_km::float8 AS est_range,
            odometer::float8 AS odometer,
            speed::int AS speed,
            power::int AS power,
            inside_temp::float8 AS inside_temp,
            outside_temp::float8 AS outside_temp,
            is_climate_on,
            latitude::float8 AS latitude,
            longitude::float8 AS longitude,
            elevation::int AS elevation,
            tpms_pressure_fl::float8 AS tpms_fl,
            tpms_pressure_fr::float8 AS tpms_fr,
            tpms_pressure_rl::float8 AS tpms_rl,
            tpms_pressure_rr::float8 AS tpms_rr
        FROM positions
        WHERE car_id = $1 AND ideal_battery_range_km IS NOT NULL
        ORDER BY date DESC
        LIMIT 1
        "#,
    )
    .bind(car_id)
    .fetch_optional(pool)
    .await?;

    let state_row = sqlx::query(
        r#"
        SELECT state::text AS state, start_date
        FROM states
        WHERE car_id = $1
        ORDER BY start_date DESC
        LIMIT 1
        "#,
    )
    .bind(car_id)
    .fetch_optional(pool)
    .await?;

    let fw_row = sqlx::query(
        r#"
        SELECT split_part(version, ' ', 1) AS version
        FROM updates
        WHERE car_id = $1
        ORDER BY start_date DESC
        LIMIT 1
        "#,
    )
    .bind(car_id)
    .fetch_optional(pool)
    .await?;

    let loc_row = sqlx::query(
        r#"
        SELECT COALESCE(
            g.name,
            NULLIF(CONCAT_WS(', ', COALESCE(a.name, NULLIF(CONCAT_WS(' ', a.road, a.house_number), '')), COALESCE(a.city, a.neighbourhood)), '')
        ) AS loc
        FROM drives d
        LEFT JOIN addresses a ON a.id = d.end_address_id
        LEFT JOIN geofences g ON g.id = d.end_geofence_id
        WHERE d.car_id = $1 AND d.end_date IS NOT NULL
        ORDER BY d.end_date DESC
        LIMIT 1
        "#,
    )
    .bind(car_id)
    .fetch_optional(pool)
    .await?;

    let use_ideal = settings.preferred_range == "ideal";
    let range_key = if use_ideal {
        "ideal_battery_range_km"
    } else {
        "rated_battery_range_km"
    };

    let db_range = pos.as_ref().and_then(|r| {
        if use_ideal {
            r.try_get::<Option<f64>, _>("ideal_range").ok().flatten()
        } else {
            r.try_get::<Option<f64>, _>("rated_range").ok().flatten()
        }
    });

    let live = LiveCarStatus {
        car_id,
        state: parse_mqtt_str(&m, "state")
            .or_else(|| state_row.as_ref().and_then(|r| r.try_get("state").ok()))
            .unwrap_or_else(|| "offline".into()),
        since: parse_mqtt_str(&m, "since").or_else(|| {
            state_row
                .as_ref()
                .and_then(|r| r.try_get::<NaiveDateTime, _>("start_date").ok())
                .map(dt_iso)
        }),
        battery_level: parse_mqtt_i32(&m, "battery_level")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("battery_level").ok().flatten())),
        usable_battery_level: parse_mqtt_i32(&m, "usable_battery_level")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("usable_battery_level").ok().flatten())),
        charge_limit_soc: parse_mqtt_i32(&m, "charge_limit_soc"),
        range_km: parse_mqtt_f64(&m, range_key).or(db_range),
        est_range_km: parse_mqtt_f64(&m, "est_battery_range_km")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("est_range").ok().flatten())),
        odometer_km: parse_mqtt_f64(&m, "odometer")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("odometer").ok().flatten())),
        speed_kmh: parse_mqtt_i32(&m, "speed")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("speed").ok().flatten())),
        power_kw: parse_mqtt_i32(&m, "power")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("power").ok().flatten())),
        charger_power_kw: parse_mqtt_i32(&m, "charger_power"),
        charger_voltage: parse_mqtt_i32(&m, "charger_voltage"),
        charger_current: parse_mqtt_i32(&m, "charger_actual_current"),
        charging_state: parse_mqtt_str(&m, "charging_state"),
        time_to_full_charge: parse_mqtt_f64(&m, "time_to_full_charge"),
        charge_energy_added: parse_mqtt_f64(&m, "charge_energy_added"),
        inside_temp: parse_mqtt_f64(&m, "inside_temp")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("inside_temp").ok().flatten())),
        outside_temp: parse_mqtt_f64(&m, "outside_temp")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("outside_temp").ok().flatten())),
        is_climate_on: parse_mqtt_bool(&m, "is_climate_on")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("is_climate_on").ok().flatten())),
        locked: parse_mqtt_bool(&m, "locked"),
        sentry_mode: parse_mqtt_bool(&m, "sentry_mode"),
        plugged_in: parse_mqtt_bool(&m, "plugged_in"),
        doors_open: parse_mqtt_bool(&m, "doors_open"),
        windows_open: parse_mqtt_bool(&m, "windows_open"),
        frunk_open: parse_mqtt_bool(&m, "frunk_open"),
        trunk_open: parse_mqtt_bool(&m, "trunk_open"),
        update_available: parse_mqtt_bool(&m, "update_available"),
        firmware: parse_mqtt_str(&m, "version")
            .map(|v| v.split_whitespace().next().unwrap_or(&v).to_string())
            .or_else(|| fw_row.and_then(|r| r.try_get("version").ok().flatten())),
        latitude: parse_mqtt_f64(&m, "latitude")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("latitude").ok().flatten())),
        longitude: parse_mqtt_f64(&m, "longitude")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("longitude").ok().flatten())),
        elevation: parse_mqtt_i32(&m, "elevation")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("elevation").ok().flatten())),
        heading: parse_mqtt_i32(&m, "heading"),
        location_name: loc_row.and_then(|r| r.try_get("loc").ok().flatten()),
        tpms_fl: parse_mqtt_f64(&m, "tpms_pressure_fl")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("tpms_fl").ok().flatten())),
        tpms_fr: parse_mqtt_f64(&m, "tpms_pressure_fr")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("tpms_fr").ok().flatten())),
        tpms_rl: parse_mqtt_f64(&m, "tpms_pressure_rl")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("tpms_rl").ok().flatten())),
        tpms_rr: parse_mqtt_f64(&m, "tpms_pressure_rr")
            .or_else(|| pos.as_ref().and_then(|r| r.try_get("tpms_rr").ok().flatten())),
    };

    let range_col_start = if use_ideal {
        "start_ideal_range_km"
    } else {
        "start_rated_range_km"
    };
    let range_col_end = if use_ideal {
        "end_ideal_range_km"
    } else {
        "end_rated_range_km"
    };

    let kpi_sql = format!(
        r#"
        SELECT
            COALESCE((SELECT sum(distance)::float8 FROM drives WHERE car_id = $1 AND end_date IS NOT NULL), 0.0) AS total_distance_km,
            COALESCE((SELECT count(*)::bigint FROM drives WHERE car_id = $1 AND end_date IS NOT NULL), 0) AS total_drives,
            COALESCE((SELECT sum(distance)::float8 FROM drives WHERE car_id = $1 AND end_date IS NOT NULL AND start_date >= (NOW() AT TIME ZONE 'UTC') - INTERVAL '30 days'), 0.0) AS last_30d_km,
            COALESCE((SELECT count(*)::bigint FROM drives WHERE car_id = $1 AND end_date IS NOT NULL AND start_date >= (NOW() AT TIME ZONE 'UTC') - INTERVAL '30 days'), 0) AS last_30d_drives,
            COALESCE((SELECT count(*)::bigint FROM charging_processes WHERE car_id = $1 AND charge_energy_added > 0.01), 0) AS total_charges,
            COALESCE((SELECT sum(charge_energy_added)::float8 FROM charging_processes WHERE car_id = $1 AND charge_energy_added > 0.01), 0.0) AS total_energy_added_kwh,
            COALESCE((SELECT sum(GREATEST(charge_energy_added, COALESCE(charge_energy_used, charge_energy_added)))::float8 FROM charging_processes WHERE car_id = $1 AND charge_energy_added > 0.01), 0.0) AS total_energy_used_kwh,
            (
                SELECT (sum(({range_col_start} - {range_col_end}) * cars.efficiency) / NULLIF(sum(distance), 0) * 1000.0)::float8
                FROM drives
                INNER JOIN cars ON cars.id = drives.car_id
                WHERE drives.car_id = $1 AND distance > 0 AND ({range_col_start} - {range_col_end}) >= 0.1
            ) AS avg_consumption_wh_km
        "#
    );
    let kr = sqlx::query(&kpi_sql).bind(car_id).fetch_one(pool).await?;

    let added: f64 = kr.try_get("total_energy_added_kwh").unwrap_or(0.0);
    let used: f64 = kr.try_get("total_energy_used_kwh").unwrap_or(0.0);
    let chg_eff = if used > 0.01 {
        Some((added / used * 100.0).min(100.0))
    } else {
        None
    };

    // Quick battery health
    let bh = get_battery_health_summary(pool, car_id, &settings.preferred_range).await.ok();

    let kpis = OverviewKpis {
        total_distance_km: kr.try_get("total_distance_km").unwrap_or(0.0),
        total_drives: kr.try_get("total_drives").unwrap_or(0),
        total_charges: kr.try_get("total_charges").unwrap_or(0),
        total_energy_added_kwh: added,
        total_energy_used_kwh: used,
        charging_efficiency_pct: chg_eff,
        avg_consumption_wh_km: kr.try_get("avg_consumption_wh_km").ok().flatten(),
        battery_health_pct: bh.as_ref().and_then(|b| b.health_pct),
        estimated_capacity_kwh: bh.as_ref().and_then(|b| b.current_capacity_kwh),
        full_range_km: bh.as_ref().and_then(|b| b.current_range_100_km),
        last_30d_km: kr.try_get("last_30d_km").unwrap_or(0.0),
        last_30d_drives: kr.try_get("last_30d_drives").unwrap_or(0),
    };

    let recent_drives = query_drives_list(pool, car_id, None, 6, 0, None, &settings.preferred_range).await?;
    let recent_charges = query_charges_list(pool, car_id, None, "all", 6, 0, &settings.preferred_range).await?;

    // 7-day SoC history (from drives + charging_processes endpoints — super fast, zero 9M-row scan!)
    let soc_sql = format!(
        r#"
        SELECT t, soc, rng FROM (
            SELECT d.start_date AS t, sp.battery_level::int AS soc, d.{range_col_start}::float8 AS rng
            FROM drives d
            JOIN positions sp ON sp.id = d.start_position_id
            WHERE d.car_id = $1 AND d.start_date >= (NOW() AT TIME ZONE 'UTC') - INTERVAL '7 days' AND sp.battery_level IS NOT NULL
            UNION ALL
            SELECT d.end_date AS t, ep.battery_level::int AS soc, d.{range_col_end}::float8 AS rng
            FROM drives d
            JOIN positions ep ON ep.id = d.end_position_id
            WHERE d.car_id = $1 AND d.end_date IS NOT NULL AND d.end_date >= (NOW() AT TIME ZONE 'UTC') - INTERVAL '7 days' AND ep.battery_level IS NOT NULL
            UNION ALL
            SELECT cp.start_date AS t, cp.start_battery_level::int AS soc, cp.{range_col_start}::float8 AS rng
            FROM charging_processes cp
            WHERE cp.car_id = $1 AND cp.start_date >= (NOW() AT TIME ZONE 'UTC') - INTERVAL '7 days' AND cp.start_battery_level IS NOT NULL
            UNION ALL
            SELECT cp.end_date AS t, cp.end_battery_level::int AS soc, cp.{range_col_end}::float8 AS rng
            FROM charging_processes cp
            WHERE cp.car_id = $1 AND cp.end_date IS NOT NULL AND cp.end_date >= (NOW() AT TIME ZONE 'UTC') - INTERVAL '7 days' AND cp.end_battery_level IS NOT NULL
        ) s
        ORDER BY t ASC
        "#
    );
    let soc_rows = sqlx::query(&soc_sql).bind(car_id).fetch_all(pool).await?;
    let soc_history_7d: Vec<SocPoint> = soc_rows
        .into_iter()
        .filter_map(|r| {
            let t: NaiveDateTime = r.try_get("t").ok()?;
            let soc: i32 = r.try_get("soc").ok()?;
            let range_km: Option<f64> = r.try_get("rng").ok().flatten();
            Some(SocPoint {
                t: dt_iso(t),
                soc,
                range_km,
            })
        })
        .collect();

    Ok(OverviewResponse {
        live,
        kpis,
        recent_drives,
        recent_charges,
        soc_history_7d,
    })
}

async fn query_drives_list(
    pool: &PgPool,
    car_id: i64,
    days: Option<i64>,
    limit: i64,
    offset: i64,
    search: Option<&str>,
    preferred_range: &str,
) -> Result<Vec<DriveRow>, sqlx::Error> {
    let use_ideal = preferred_range == "ideal";
    let rs = if use_ideal { "start_ideal_range_km" } else { "start_rated_range_km" };
    let re = if use_ideal { "end_ideal_range_km" } else { "end_rated_range_km" };

    let search_pattern = search
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| format!("%{}%", s));

    let sql = format!(
        r#"
        WITH d AS (
            SELECT
                drives.id::bigint AS id,
                drives.start_date,
                drives.end_date,
                COALESCE(
                    sg.name,
                    NULLIF(CONCAT_WS(', ', COALESCE(sa.name, NULLIF(CONCAT_WS(' ', sa.road, sa.house_number), '')), COALESCE(sa.city, sa.neighbourhood)), '')
                ) AS start_address,
                COALESCE(
                    eg.name,
                    NULLIF(CONCAT_WS(', ', COALESCE(ea.name, NULLIF(CONCAT_WS(' ', ea.road, ea.house_number), '')), COALESCE(ea.city, ea.neighbourhood)), '')
                ) AS end_address,
                sp.latitude::float8 AS start_lat,
                sp.longitude::float8 AS start_lng,
                ep.latitude::float8 AS end_lat,
                ep.longitude::float8 AS end_lng,
                COALESCE(drives.distance, 0)::float8 AS distance_km,
                COALESCE(drives.duration_min, 0)::int AS duration_min,
                sp.battery_level::int AS start_battery,
                ep.battery_level::int AS end_battery,
                (drives.distance / NULLIF(COALESCE(NULLIF(drives.duration_min, 0) * 60.0, EXTRACT(EPOCH FROM (drives.end_date - drives.start_date))), 0) * 3600.0)::float8 AS avg_speed_kmh,
                drives.speed_max::int AS max_speed_kmh,
                drives.power_max::int AS max_power_kw,
                drives.outside_temp_avg::float8 AS outside_temp,
                ((drives.{rs} - drives.{re}) * car.efficiency)::float8 AS energy_kwh,
                (CASE WHEN drives.distance > 0.1 AND (drives.{rs} - drives.{re}) > 0 THEN ((drives.{rs} - drives.{re}) * car.efficiency / drives.distance * 1000.0) ELSE NULL END)::float8 AS consumption_wh_km,
                drives.ascent::int AS ascent_m,
                drives.descent::int AS descent_m
            FROM drives
            LEFT JOIN addresses sa ON sa.id = drives.start_address_id
            LEFT JOIN addresses ea ON ea.id = drives.end_address_id
            LEFT JOIN positions sp ON sp.id = drives.start_position_id
            LEFT JOIN positions ep ON ep.id = drives.end_position_id
            LEFT JOIN geofences sg ON sg.id = drives.start_geofence_id
            LEFT JOIN geofences eg ON eg.id = drives.end_geofence_id
            LEFT JOIN cars car ON car.id = drives.car_id
            WHERE drives.car_id = $1
              AND drives.end_date IS NOT NULL
              AND ($2::bigint IS NULL OR drives.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        )
        SELECT * FROM d
        WHERE ($3::text IS NULL OR COALESCE(start_address, '') ILIKE $3 OR COALESCE(end_address, '') ILIKE $3)
        ORDER BY start_date DESC
        LIMIT $4 OFFSET $5
        "#
    );

    let rows = sqlx::query(&sql)
        .bind(car_id)
        .bind(days)
        .bind(search_pattern)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let start_lat: Option<f64> = r.try_get("start_lat").ok().flatten();
        let start_lng: Option<f64> = r.try_get("start_lng").ok().flatten();
        let end_lat: Option<f64> = r.try_get("end_lat").ok().flatten();
        let end_lng: Option<f64> = r.try_get("end_lng").ok().flatten();
        let sa: Option<String> = r.try_get("start_address").ok().flatten();
        let ea: Option<String> = r.try_get("end_address").ok().flatten();

        out.push(DriveRow {
            id: r.try_get("id")?,
            start_date: dt_iso(r.try_get("start_date")?),
            end_date: dt_opt_iso(r.try_get("end_date").ok().flatten()),
            start_address: fallback_location(sa, start_lat, start_lng),
            end_address: fallback_location(ea, end_lat, end_lng),
            start_lat,
            start_lng,
            end_lat,
            end_lng,
            distance_km: r.try_get("distance_km").unwrap_or(0.0),
            duration_min: r.try_get("duration_min").unwrap_or(0),
            start_battery: r.try_get("start_battery").ok().flatten(),
            end_battery: r.try_get("end_battery").ok().flatten(),
            avg_speed_kmh: r.try_get("avg_speed_kmh").ok().flatten(),
            max_speed_kmh: r.try_get("max_speed_kmh").ok().flatten(),
            max_power_kw: r.try_get("max_power_kw").ok().flatten(),
            outside_temp: r.try_get("outside_temp").ok().flatten(),
            energy_kwh: r.try_get("energy_kwh").ok().flatten(),
            consumption_wh_km: r.try_get("consumption_wh_km").ok().flatten(),
            ascent_m: r.try_get("ascent_m").ok().flatten(),
            descent_m: r.try_get("descent_m").ok().flatten(),
        });
    }
    Ok(out)
}

#[derive(Serialize)]
pub struct DrivesSummary {
    pub count: i64,
    pub total_km: f64,
    pub total_min: i64,
    pub max_speed_kmh: Option<i32>,
    pub avg_speed_kmh: Option<f64>,
    pub energy_kwh: f64,
    pub avg_wh_per_km: Option<f64>,
}

#[derive(Serialize)]
pub struct DrivesResponse {
    pub summary: DrivesSummary,
    pub drives: Vec<DriveRow>,
}

pub async fn get_drives(
    pool: &PgPool,
    car_id: i64,
    days: Option<i64>,
    limit: i64,
    offset: i64,
    search: Option<&str>,
) -> Result<DrivesResponse, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let use_ideal = settings.preferred_range == "ideal";
    let rs = if use_ideal { "start_ideal_range_km" } else { "start_rated_range_km" };
    let re = if use_ideal { "end_ideal_range_km" } else { "end_rated_range_km" };

    let sum_sql = format!(
        r#"
        SELECT
            count(*)::bigint AS cnt,
            COALESCE(sum(d.distance), 0)::float8 AS total_km,
            COALESCE(sum(d.duration_min), 0)::bigint AS total_min,
            max(d.speed_max)::int AS max_speed_kmh,
            COALESCE(sum(CASE WHEN (d.{rs} - d.{re}) > 0 THEN (d.{rs} - d.{re}) * c.efficiency ELSE 0 END), 0)::float8 AS energy_kwh,
            (
                sum(CASE WHEN d.distance > 0 AND (d.{rs} - d.{re}) >= 0.1 THEN (d.{rs} - d.{re}) * c.efficiency ELSE 0 END)
                / NULLIF(sum(CASE WHEN d.distance > 0 AND (d.{rs} - d.{re}) >= 0.1 THEN d.distance ELSE 0 END), 0)
                * 1000.0
            )::float8 AS avg_wh_per_km
        FROM drives d
        INNER JOIN cars c ON c.id = d.car_id
        WHERE d.car_id = $1
          AND d.end_date IS NOT NULL
          AND ($2::bigint IS NULL OR d.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        "#
    );
    let sr = sqlx::query(&sum_sql)
        .bind(car_id)
        .bind(days)
        .fetch_one(pool)
        .await?;

    let total_km: f64 = sr.try_get("total_km").unwrap_or(0.0);
    let total_min: i64 = sr.try_get("total_min").unwrap_or(0);
    let avg_speed_kmh = if total_min > 0 {
        Some(total_km / (total_min as f64 / 60.0))
    } else {
        None
    };

    let summary = DrivesSummary {
        count: sr.try_get("cnt").unwrap_or(0),
        total_km,
        total_min,
        max_speed_kmh: sr.try_get("max_speed_kmh").ok().flatten(),
        avg_speed_kmh,
        energy_kwh: sr.try_get("energy_kwh").unwrap_or(0.0),
        avg_wh_per_km: sr.try_get("avg_wh_per_km").ok().flatten(),
    };

    let drives = query_drives_list(pool, car_id, days, limit, offset, search, &settings.preferred_range).await?;
    Ok(DrivesResponse { summary, drives })
}

#[derive(Clone, Serialize)]
pub struct DrivePoint {
    pub t: String,
    pub lat: f64,
    pub lng: f64,
    pub speed: Option<i32>,
    pub power: Option<i32>,
    pub soc: Option<i32>,
    pub elevation: Option<i32>,
    pub inside_temp: Option<f64>,
    pub outside_temp: Option<f64>,
}

#[derive(Serialize)]
pub struct SpeedBucket {
    pub bucket: i32,
    pub pct: f64,
    pub minutes: f64,
}

#[derive(Serialize)]
pub struct DriveDetailResponse {
    pub drive: DriveRow,
    pub start_km: Option<f64>,
    pub end_km: Option<f64>,
    pub inside_temp_avg: Option<f64>,
    pub min_power_kw: Option<i32>,
    pub regen_kwh: Option<f64>,
    pub total_points: usize,
    pub points: Vec<DrivePoint>,
    pub speed_histogram: Vec<SpeedBucket>,
}

pub async fn get_drive_detail(pool: &PgPool, drive_id: i64) -> Result<Option<DriveDetailResponse>, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let use_ideal = settings.preferred_range == "ideal";
    let rs = if use_ideal { "start_ideal_range_km" } else { "start_rated_range_km" };
    let re = if use_ideal { "end_ideal_range_km" } else { "end_rated_range_km" };

    let hdr_sql = format!(
        r#"
        SELECT
            drives.id::bigint AS id,
            drives.start_date,
            drives.end_date,
            COALESCE(sg.name, NULLIF(CONCAT_WS(', ', COALESCE(sa.name, NULLIF(CONCAT_WS(' ', sa.road, sa.house_number), '')), COALESCE(sa.city, sa.neighbourhood)), '')) AS start_address,
            COALESCE(eg.name, NULLIF(CONCAT_WS(', ', COALESCE(ea.name, NULLIF(CONCAT_WS(' ', ea.road, ea.house_number), '')), COALESCE(ea.city, ea.neighbourhood)), '')) AS end_address,
            sp.latitude::float8 AS start_lat,
            sp.longitude::float8 AS start_lng,
            ep.latitude::float8 AS end_lat,
            ep.longitude::float8 AS end_lng,
            COALESCE(drives.distance, 0)::float8 AS distance_km,
            COALESCE(drives.duration_min, 0)::int AS duration_min,
            sp.battery_level::int AS start_battery,
            ep.battery_level::int AS end_battery,
            (drives.distance / NULLIF(COALESCE(NULLIF(drives.duration_min, 0) * 60.0, EXTRACT(EPOCH FROM (drives.end_date - drives.start_date))), 0) * 3600.0)::float8 AS avg_speed_kmh,
            drives.speed_max::int AS max_speed_kmh,
            drives.power_max::int AS max_power_kw,
            drives.power_min::int AS min_power_kw,
            drives.outside_temp_avg::float8 AS outside_temp,
            drives.inside_temp_avg::float8 AS inside_temp_avg,
            drives.start_km::float8 AS start_km,
            drives.end_km::float8 AS end_km,
            ((drives.{rs} - drives.{re}) * car.efficiency)::float8 AS energy_kwh,
            (CASE WHEN drives.distance > 0.1 AND (drives.{rs} - drives.{re}) > 0 THEN ((drives.{rs} - drives.{re}) * car.efficiency / drives.distance * 1000.0) ELSE NULL END)::float8 AS consumption_wh_km,
            drives.ascent::int AS ascent_m,
            drives.descent::int AS descent_m
        FROM drives
        LEFT JOIN addresses sa ON sa.id = drives.start_address_id
        LEFT JOIN addresses ea ON ea.id = drives.end_address_id
        LEFT JOIN positions sp ON sp.id = drives.start_position_id
        LEFT JOIN positions ep ON ep.id = drives.end_position_id
        LEFT JOIN geofences sg ON sg.id = drives.start_geofence_id
        LEFT JOIN geofences eg ON eg.id = drives.end_geofence_id
        LEFT JOIN cars car ON car.id = drives.car_id
        WHERE drives.id = $1
        "#
    );

    let Some(r) = sqlx::query(&hdr_sql).bind(drive_id).fetch_optional(pool).await? else {
        return Ok(None);
    };

    let start_lat: Option<f64> = r.try_get("start_lat").ok().flatten();
    let start_lng: Option<f64> = r.try_get("start_lng").ok().flatten();
    let end_lat: Option<f64> = r.try_get("end_lat").ok().flatten();
    let end_lng: Option<f64> = r.try_get("end_lng").ok().flatten();
    let sa: Option<String> = r.try_get("start_address").ok().flatten();
    let ea: Option<String> = r.try_get("end_address").ok().flatten();

    let drive = DriveRow {
        id: r.try_get("id")?,
        start_date: dt_iso(r.try_get("start_date")?),
        end_date: dt_opt_iso(r.try_get("end_date").ok().flatten()),
        start_address: fallback_location(sa, start_lat, start_lng),
        end_address: fallback_location(ea, end_lat, end_lng),
        start_lat,
        start_lng,
        end_lat,
        end_lng,
        distance_km: r.try_get("distance_km").unwrap_or(0.0),
        duration_min: r.try_get("duration_min").unwrap_or(0),
        start_battery: r.try_get("start_battery").ok().flatten(),
        end_battery: r.try_get("end_battery").ok().flatten(),
        avg_speed_kmh: r.try_get("avg_speed_kmh").ok().flatten(),
        max_speed_kmh: r.try_get("max_speed_kmh").ok().flatten(),
        max_power_kw: r.try_get("max_power_kw").ok().flatten(),
        outside_temp: r.try_get("outside_temp").ok().flatten(),
        energy_kwh: r.try_get("energy_kwh").ok().flatten(),
        consumption_wh_km: r.try_get("consumption_wh_km").ok().flatten(),
        ascent_m: r.try_get("ascent_m").ok().flatten(),
        descent_m: r.try_get("descent_m").ok().flatten(),
    };

    let pos_rows = sqlx::query(
        r#"
        SELECT
            date,
            latitude::float8 AS lat,
            longitude::float8 AS lng,
            speed::int AS speed,
            power::int AS power,
            battery_level::int AS soc,
            elevation::int AS elevation,
            inside_temp::float8 AS inside_temp,
            outside_temp::float8 AS outside_temp
        FROM positions
        WHERE drive_id = $1 AND latitude IS NOT NULL AND longitude IS NOT NULL
        ORDER BY date ASC
        "#,
    )
    .bind(drive_id)
    .fetch_all(pool)
    .await?;

    let mut raw_points = Vec::with_capacity(pos_rows.len());
    let mut regen_kwh_acc = 0.0f64;
    let mut prev_ts: Option<NaiveDateTime> = None;
    let mut speed_secs: HashMap<i32, f64> = HashMap::new();
    let mut total_moving_secs = 0.0f64;

    for pr in pos_rows {
        let d: NaiveDateTime = pr.try_get("date")?;
        let speed: Option<i32> = pr.try_get("speed").ok().flatten();
        let power: Option<i32> = pr.try_get("power").ok().flatten();

        if let Some(pt) = prev_ts {
            let secs = (d - pt).num_milliseconds() as f64 / 1000.0;
            if secs > 0.0 && secs < 15.0 {
                if let Some(pw) = power {
                    if pw < 0 && secs < 2.5 {
                        regen_kwh_acc += (-pw as f64) * (secs / 3600.0);
                    }
                }
                if let Some(sp) = speed {
                    if sp > 0 {
                        let b = ((sp as f64 / 20.0).floor() as i32) * 20;
                        *speed_secs.entry(b.min(160)).or_insert(0.0) += secs;
                        total_moving_secs += secs;
                    }
                }
            }
        }
        prev_ts = Some(d);

        raw_points.push(DrivePoint {
            t: dt_iso(d),
            lat: pr.try_get("lat")?,
            lng: pr.try_get("lng")?,
            speed,
            power,
            soc: pr.try_get("soc").ok().flatten(),
            elevation: pr.try_get("elevation").ok().flatten(),
            inside_temp: pr.try_get("inside_temp").ok().flatten(),
            outside_temp: pr.try_get("outside_temp").ok().flatten(),
        });
    }

    let total_points = raw_points.len();
    let points = downsample(raw_points, 320);

    let mut speed_histogram: Vec<SpeedBucket> = speed_secs
        .into_iter()
        .map(|(bucket, secs)| SpeedBucket {
            bucket,
            pct: if total_moving_secs > 0.0 {
                secs / total_moving_secs * 100.0
            } else {
                0.0
            },
            minutes: secs / 60.0,
        })
        .collect();
    speed_histogram.sort_by_key(|b| b.bucket);

    Ok(Some(DriveDetailResponse {
        drive,
        start_km: r.try_get("start_km").ok().flatten(),
        end_km: r.try_get("end_km").ok().flatten(),
        inside_temp_avg: r.try_get("inside_temp_avg").ok().flatten(),
        min_power_kw: r.try_get("min_power_kw").ok().flatten(),
        regen_kwh: if regen_kwh_acc > 0.001 { Some(regen_kwh_acc) } else { None },
        total_points,
        points,
        speed_histogram,
    }))
}

async fn query_charges_list(
    pool: &PgPool,
    car_id: i64,
    days: Option<i64>,
    charge_type: &str,
    limit: i64,
    offset: i64,
    preferred_range: &str,
) -> Result<Vec<ChargeRow>, sqlx::Error> {
    let use_ideal = preferred_range == "ideal";
    let rs = if use_ideal { "start_ideal_range_km" } else { "start_rated_range_km" };
    let re = if use_ideal { "end_ideal_range_km" } else { "end_rated_range_km" };

    let sql = format!(
        r#"
        WITH data AS (
            SELECT
                cp.id::bigint AS id,
                cp.start_date,
                cp.end_date,
                COALESCE(
                    g.name,
                    NULLIF(CONCAT_WS(', ', COALESCE(a.name, NULLIF(CONCAT_WS(' ', a.road, a.house_number), '')), COALESCE(a.city, a.neighbourhood)), '')
                ) AS location,
                COALESCE(ct.charge_type, 'AC') AS charge_type,
                COALESCE(cp.duration_min, 0)::int AS duration_min,
                cp.start_battery_level::int AS start_battery,
                cp.end_battery_level::int AS end_battery,
                COALESCE(cp.charge_energy_added, 0)::float8 AS energy_added_kwh,
                GREATEST(COALESCE(cp.charge_energy_used, cp.charge_energy_added, 0), COALESCE(cp.charge_energy_added, 0))::float8 AS energy_used_kwh,
                (cp.{re} - cp.{rs})::float8 AS range_added_km,
                cp.outside_temp_avg::float8 AS outside_temp,
                cp.cost::float8 AS cost,
                p.odometer::float8 AS odometer_km,
                p.latitude::float8 AS latitude,
                p.longitude::float8 AS longitude
            FROM charging_processes cp
            LEFT JOIN LATERAL (
                SELECT CASE WHEN NULLIF(mode() WITHIN GROUP (ORDER BY c.charger_phases), 0) IS NULL THEN 'DC' ELSE 'AC' END AS charge_type
                FROM charges c
                WHERE c.charging_process_id = cp.id
            ) ct ON true
            LEFT JOIN positions p ON p.id = cp.position_id
            LEFT JOIN addresses a ON a.id = cp.address_id
            LEFT JOIN geofences g ON g.id = cp.geofence_id
            WHERE cp.car_id = $1
              AND COALESCE(cp.charge_energy_added, 0) > 0.01
              AND ($2::bigint IS NULL OR cp.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        )
        SELECT * FROM data
        WHERE ($3 = 'all' OR UPPER(charge_type) = UPPER($3))
        ORDER BY start_date DESC
        LIMIT $4 OFFSET $5
        "#
    );

    let rows = sqlx::query(&sql)
        .bind(car_id)
        .bind(days)
        .bind(charge_type)
        .bind(limit)
        .bind(offset)
        .fetch_all(pool)
        .await?;

    let mut out = Vec::with_capacity(rows.len());
    for r in rows {
        let added: f64 = r.try_get("energy_added_kwh").unwrap_or(0.0);
        let used: f64 = r.try_get("energy_used_kwh").unwrap_or(0.0);
        let dur: i32 = r.try_get("duration_min").unwrap_or(0);
        let lat: Option<f64> = r.try_get("latitude").ok().flatten();
        let lng: Option<f64> = r.try_get("longitude").ok().flatten();
        let loc: Option<String> = r.try_get("location").ok().flatten();

        out.push(ChargeRow {
            id: r.try_get("id")?,
            start_date: dt_iso(r.try_get("start_date")?),
            end_date: dt_opt_iso(r.try_get("end_date").ok().flatten()),
            location: fallback_location(loc, lat, lng),
            charge_type: r.try_get("charge_type").unwrap_or_else(|_| "AC".into()),
            duration_min: dur,
            start_battery: r.try_get("start_battery").ok().flatten(),
            end_battery: r.try_get("end_battery").ok().flatten(),
            energy_added_kwh: added,
            energy_used_kwh: used,
            efficiency_pct: if used > 0.01 { Some((added / used * 100.0).min(100.0)) } else { None },
            avg_power_kw: if dur > 0 { Some(added * 60.0 / dur as f64) } else { None },
            range_added_km: r.try_get("range_added_km").ok().flatten(),
            outside_temp: r.try_get("outside_temp").ok().flatten(),
            cost: r.try_get("cost").ok().flatten(),
            odometer_km: r.try_get("odometer_km").ok().flatten(),
            latitude: lat,
            longitude: lng,
        });
    }
    Ok(out)
}

#[derive(Serialize)]
pub struct ChargesSummary {
    pub count: i64,
    pub added_kwh: f64,
    pub used_kwh: f64,
    pub efficiency_pct: Option<f64>,
    pub total_cost: f64,
    pub avg_cost_per_kwh: Option<f64>,
    pub ac_kwh: f64,
    pub dc_kwh: f64,
    pub ac_count: i64,
    pub dc_count: i64,
    pub total_duration_min: i64,
}

#[derive(Serialize)]
pub struct ChargesResponse {
    pub summary: ChargesSummary,
    pub charges: Vec<ChargeRow>,
}

pub async fn get_charges(
    pool: &PgPool,
    car_id: i64,
    days: Option<i64>,
    charge_type: &str,
    limit: i64,
    offset: i64,
) -> Result<ChargesResponse, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let rows = sqlx::query(
        r#"
        SELECT
            COALESCE(ct.charge_type, 'AC') AS charge_type,
            count(*)::bigint AS cnt,
            COALESCE(sum(cp.charge_energy_added), 0)::float8 AS added_kwh,
            COALESCE(sum(GREATEST(COALESCE(cp.charge_energy_used, cp.charge_energy_added, 0), COALESCE(cp.charge_energy_added, 0))), 0)::float8 AS used_kwh,
            COALESCE(sum(cp.cost), 0)::float8 AS total_cost,
            COALESCE(sum(cp.duration_min), 0)::bigint AS total_min
        FROM charging_processes cp
        LEFT JOIN LATERAL (
            SELECT CASE WHEN NULLIF(mode() WITHIN GROUP (ORDER BY c.charger_phases), 0) IS NULL THEN 'DC' ELSE 'AC' END AS charge_type
            FROM charges c
            WHERE c.charging_process_id = cp.id
        ) ct ON true
        WHERE cp.car_id = $1
          AND COALESCE(cp.charge_energy_added, 0) > 0.01
          AND ($2::bigint IS NULL OR cp.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        GROUP BY 1
        "#,
    )
    .bind(car_id)
    .bind(days)
    .fetch_all(pool)
    .await?;

    let mut summary = ChargesSummary {
        count: 0,
        added_kwh: 0.0,
        used_kwh: 0.0,
        efficiency_pct: None,
        total_cost: 0.0,
        avg_cost_per_kwh: None,
        ac_kwh: 0.0,
        dc_kwh: 0.0,
        ac_count: 0,
        dc_count: 0,
        total_duration_min: 0,
    };

    for r in rows {
        let ct: String = r.try_get("charge_type").unwrap_or_else(|_| "AC".into());
        let cnt: i64 = r.try_get("cnt").unwrap_or(0);
        let added: f64 = r.try_get("added_kwh").unwrap_or(0.0);
        let used: f64 = r.try_get("used_kwh").unwrap_or(0.0);
        let cost: f64 = r.try_get("total_cost").unwrap_or(0.0);
        let mins: i64 = r.try_get("total_min").unwrap_or(0);

        if ct == "DC" {
            summary.dc_kwh += used;
            summary.dc_count += cnt;
        } else {
            summary.ac_kwh += used;
            summary.ac_count += cnt;
        }
        if charge_type == "all" || ct.eq_ignore_ascii_case(charge_type) {
            summary.count += cnt;
            summary.added_kwh += added;
            summary.used_kwh += used;
            summary.total_cost += cost;
            summary.total_duration_min += mins;
        }
    }
    if summary.used_kwh > 0.01 {
        summary.efficiency_pct = Some((summary.added_kwh / summary.used_kwh * 100.0).min(100.0));
        if summary.total_cost > 0.0 {
            summary.avg_cost_per_kwh = Some(summary.total_cost / summary.used_kwh);
        }
    }

    let charges = query_charges_list(pool, car_id, days, charge_type, limit, offset, &settings.preferred_range).await?;
    Ok(ChargesResponse { summary, charges })
}

#[derive(Clone, Serialize)]
pub struct ChargeCurvePoint {
    pub t: String,
    pub soc: Option<i32>,
    pub power_kw: Option<i32>,
    pub voltage: Option<i32>,
    pub current: Option<i32>,
    pub outside_temp: Option<f64>,
    pub battery_heater: bool,
}

#[derive(Serialize)]
pub struct ChargeDetailResponse {
    pub charge: ChargeRow,
    pub max_power_kw: Option<i32>,
    pub max_voltage: Option<i32>,
    pub max_current: Option<i32>,
    pub points: Vec<ChargeCurvePoint>,
}

pub async fn get_charge_detail(pool: &PgPool, charge_id: i64) -> Result<Option<ChargeDetailResponse>, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let use_ideal = settings.preferred_range == "ideal";
    let rs = if use_ideal { "start_ideal_range_km" } else { "start_rated_range_km" };
    let re = if use_ideal { "end_ideal_range_km" } else { "end_rated_range_km" };

    let sql = format!(
        r#"
        SELECT
            cp.id::bigint AS id,
            cp.start_date,
            cp.end_date,
            COALESCE(g.name, NULLIF(CONCAT_WS(', ', COALESCE(a.name, NULLIF(CONCAT_WS(' ', a.road, a.house_number), '')), COALESCE(a.city, a.neighbourhood)), '')) AS location,
            COALESCE(ct.charge_type, 'AC') AS charge_type,
            COALESCE(cp.duration_min, 0)::int AS duration_min,
            cp.start_battery_level::int AS start_battery,
            cp.end_battery_level::int AS end_battery,
            COALESCE(cp.charge_energy_added, 0)::float8 AS energy_added_kwh,
            GREATEST(COALESCE(cp.charge_energy_used, cp.charge_energy_added, 0), COALESCE(cp.charge_energy_added, 0))::float8 AS energy_used_kwh,
            (cp.{re} - cp.{rs})::float8 AS range_added_km,
            cp.outside_temp_avg::float8 AS outside_temp,
            cp.cost::float8 AS cost,
            p.odometer::float8 AS odometer_km,
            p.latitude::float8 AS latitude,
            p.longitude::float8 AS longitude
        FROM charging_processes cp
        LEFT JOIN LATERAL (
            SELECT CASE WHEN NULLIF(mode() WITHIN GROUP (ORDER BY c.charger_phases), 0) IS NULL THEN 'DC' ELSE 'AC' END AS charge_type
            FROM charges c
            WHERE c.charging_process_id = cp.id
        ) ct ON true
        LEFT JOIN positions p ON p.id = cp.position_id
        LEFT JOIN addresses a ON a.id = cp.address_id
        LEFT JOIN geofences g ON g.id = cp.geofence_id
        WHERE cp.id = $1
        "#
    );

    let Some(r) = sqlx::query(&sql).bind(charge_id).fetch_optional(pool).await? else {
        return Ok(None);
    };

    let added: f64 = r.try_get("energy_added_kwh").unwrap_or(0.0);
    let used: f64 = r.try_get("energy_used_kwh").unwrap_or(0.0);
    let dur: i32 = r.try_get("duration_min").unwrap_or(0);
    let lat: Option<f64> = r.try_get("latitude").ok().flatten();
    let lng: Option<f64> = r.try_get("longitude").ok().flatten();
    let loc: Option<String> = r.try_get("location").ok().flatten();

    let charge = ChargeRow {
        id: r.try_get("id")?,
        start_date: dt_iso(r.try_get("start_date")?),
        end_date: dt_opt_iso(r.try_get("end_date").ok().flatten()),
        location: fallback_location(loc, lat, lng),
        charge_type: r.try_get("charge_type").unwrap_or_else(|_| "AC".into()),
        duration_min: dur,
        start_battery: r.try_get("start_battery").ok().flatten(),
        end_battery: r.try_get("end_battery").ok().flatten(),
        energy_added_kwh: added,
        energy_used_kwh: used,
        efficiency_pct: if used > 0.01 { Some((added / used * 100.0).min(100.0)) } else { None },
        avg_power_kw: if dur > 0 { Some(added * 60.0 / dur as f64) } else { None },
        range_added_km: r.try_get("range_added_km").ok().flatten(),
        outside_temp: r.try_get("outside_temp").ok().flatten(),
        cost: r.try_get("cost").ok().flatten(),
        odometer_km: r.try_get("odometer_km").ok().flatten(),
        latitude: lat,
        longitude: lng,
    };

    let rows = sqlx::query(
        r#"
        SELECT
            date,
            battery_level::int AS soc,
            charger_power::int AS power_kw,
            charger_voltage::int AS voltage,
            charger_actual_current::int AS current,
            outside_temp::float8 AS outside_temp,
            COALESCE(battery_heater_on, battery_heater, false) AS heater
        FROM charges
        WHERE charging_process_id = $1
        ORDER BY date ASC
        "#,
    )
    .bind(charge_id)
    .fetch_all(pool)
    .await?;

    let mut max_p: Option<i32> = None;
    let mut max_v: Option<i32> = None;
    let mut max_c: Option<i32> = None;
    let mut pts = Vec::with_capacity(rows.len());

    for cr in rows {
        let pw: Option<i32> = cr.try_get("power_kw").ok().flatten();
        let v: Option<i32> = cr.try_get("voltage").ok().flatten();
        let c: Option<i32> = cr.try_get("current").ok().flatten();
        if let Some(x) = pw { max_p = Some(max_p.map_or(x, |m| m.max(x))); }
        if let Some(x) = v { max_v = Some(max_v.map_or(x, |m| m.max(x))); }
        if let Some(x) = c { max_c = Some(max_c.map_or(x, |m| m.max(x))); }
        pts.push(ChargeCurvePoint {
            t: dt_iso(cr.try_get("date")?),
            soc: cr.try_get("soc").ok().flatten(),
            power_kw: pw,
            voltage: v,
            current: c,
            outside_temp: cr.try_get("outside_temp").ok().flatten(),
            battery_heater: cr.try_get("heater").unwrap_or(false),
        });
    }

    Ok(Some(ChargeDetailResponse {
        charge,
        max_power_kw: max_p,
        max_voltage: max_v,
        max_current: max_c,
        points: downsample(pts, 260),
    }))
}

#[derive(Clone, Serialize)]
pub struct BatteryHealthSummary {
    pub usable_new_kwh: Option<f64>,
    pub current_capacity_kwh: Option<f64>,
    pub capacity_diff_kwh: Option<f64>,
    pub health_pct: Option<f64>,
    pub degradation_pct: Option<f64>,
    pub max_range_new_km: Option<f64>,
    pub current_range_100_km: Option<f64>,
    pub range_lost_km: Option<f64>,
    pub rated_efficiency_wh_km: Option<f64>,
    pub current_soc: Option<i32>,
    pub current_stored_kwh: Option<f64>,
    pub lfp_battery: bool,
}

#[derive(Serialize)]
pub struct BatteryHistoryPoint {
    pub date: String,
    pub odometer_km: f64,
    pub kwh: f64,
    pub pct_of_new: Option<f64>,
}

#[derive(Serialize)]
pub struct BatteryHealthResponse {
    pub summary: BatteryHealthSummary,
    pub logged_km: f64,
    pub odometer_km: f64,
    pub mileage_span_km: f64,
    pub total_charges: i64,
    pub charging_cycles: Option<i64>,
    pub total_energy_added_kwh: f64,
    pub total_energy_used_kwh: f64,
    pub charging_efficiency_pct: Option<f64>,
    pub ac_energy_kwh: f64,
    pub dc_energy_kwh: f64,
    pub history: Vec<BatteryHistoryPoint>,
}

async fn get_battery_health_summary(
    pool: &PgPool,
    car_id: i64,
    preferred_range: &str,
) -> Result<BatteryHealthSummary, sqlx::Error> {
    let cache = BATTERY_CACHE.get_or_init(|| RwLock::new(HashMap::new()));
    {
        let guard = cache.read().await;
        if let Some((ts, cached)) = guard.get(&car_id) {
            if ts.elapsed() < BATTERY_CACHE_TTL {
                return Ok(cached.clone());
            }
        }
    }

    let range_col = if preferred_range == "ideal" {
        "ideal_battery_range_km"
    } else {
        "rated_battery_range_km"
    };

    let sql = format!(
        r#"
        WITH Aux AS (
            SELECT
                car_id,
                COALESCE(derived_efficiency, car_efficiency)::float8 AS efficiency
            FROM (
                SELECT
                    (ROUND((charge_energy_added / NULLIF(end_rated_range_km - start_rated_range_km, 0))::numeric, 3) * 100)::float8 AS derived_efficiency,
                    COUNT(*) AS cnt,
                    cars.id AS car_id,
                    (cars.efficiency * 100.0)::float8 AS car_efficiency
                FROM cars
                LEFT JOIN charging_processes ON
                    cars.id = charging_processes.car_id
                    AND duration_min > 10
                    AND end_battery_level <= 95
                    AND start_rated_range_km IS NOT NULL
                    AND end_rated_range_km IS NOT NULL
                    AND charge_energy_added > 0
                WHERE cars.id = $1
                GROUP BY 1, 3, 4
                ORDER BY 2 DESC
                LIMIT 1
            ) e
        ),
        CurrentCapacity AS (
            SELECT AVG(c.rated_battery_range_km * aux.efficiency / NULLIF(c.usable_battery_level, 0))::float8 AS capacity
            FROM (
                SELECT cp.id
                FROM charging_processes cp
                INNER JOIN Aux aux ON cp.car_id = aux.car_id
                WHERE cp.car_id = $1
                  AND cp.end_date IS NOT NULL
                  AND cp.charge_energy_added >= aux.efficiency
                ORDER BY cp.end_date DESC
                LIMIT 10
            ) last_sessions
            CROSS JOIN LATERAL (
                SELECT rated_battery_range_km, usable_battery_level
                FROM charges
                WHERE charging_process_id = last_sessions.id AND usable_battery_level > 0
                ORDER BY date DESC
                LIMIT 1
            ) c
            CROSS JOIN Aux aux
        ),
        MaxCapacity AS (
            SELECT MAX(c.rated_battery_range_km * aux.efficiency / NULLIF(c.usable_battery_level, 0))::float8 AS capacity
            FROM charging_processes cp
            INNER JOIN (
                SELECT charging_process_id, MAX(date) AS date
                FROM charges WHERE usable_battery_level > 0
                GROUP BY charging_process_id
            ) gc ON cp.id = gc.charging_process_id
            INNER JOIN charges c ON c.charging_process_id = cp.id AND c.date = gc.date
            INNER JOIN Aux aux ON cp.car_id = aux.car_id
            WHERE cp.car_id = $1
              AND cp.end_date IS NOT NULL
              AND cp.charge_energy_added >= aux.efficiency
        ),
        CurrentPos AS (
            SELECT range_km, soc
            FROM (
                (SELECT date, {range_col}::float8 AS range_km, usable_battery_level::int AS soc
                 FROM positions
                 WHERE car_id = $1 AND ideal_battery_range_km IS NOT NULL AND usable_battery_level > 0
                 ORDER BY date DESC LIMIT 1)
                UNION ALL
                (SELECT c.date, c.{range_col}::float8 AS range_km, c.usable_battery_level::int AS soc
                 FROM charges c
                 INNER JOIN charging_processes p ON p.id = c.charging_process_id
                 WHERE p.car_id = $1 AND c.usable_battery_level > 0
                 ORDER BY c.date DESC LIMIT 1)
            ) d
            ORDER BY date DESC
            LIMIT 1
        ),
        MaxRange AS (
            SELECT
                (CASE WHEN sum(usable_battery_level) = 0 THEN sum(r) * 100.0
                      ELSE sum(r) / sum(usable_battery_level) * 100.0 END)::float8 AS max_range
            FROM (
                SELECT c.date, c.usable_battery_level, c.{range_col}::float8 AS r
                FROM charges c
                INNER JOIN charging_processes p ON p.id = c.charging_process_id
                WHERE p.car_id = $1 AND c.usable_battery_level IS NOT NULL
            ) d
            GROUP BY floor(extract(epoch FROM date) / 86400)
            ORDER BY 1 DESC
            LIMIT 1
        ),
        CarCfg AS (
            SELECT COALESCE(cs.lfp_battery, false) AS lfp_battery
            FROM cars
            LEFT JOIN car_settings cs ON cs.id = cars.settings_id
            WHERE cars.id = $1
        )
        SELECT
            mc.capacity AS usable_new_kwh,
            cc.capacity AS current_capacity_kwh,
            mr.max_range AS max_range_new_km,
            (cp.range_km * 100.0 / NULLIF(cp.soc, 0))::float8 AS current_range_100_km,
            (aux.efficiency * 10.0)::float8 AS rated_efficiency_wh_km,
            cp.soc AS current_soc,
            COALESCE(cfg.lfp_battery, false) AS lfp_battery
        FROM (SELECT 1) base
        LEFT JOIN Aux aux ON true
        LEFT JOIN MaxCapacity mc ON true
        LEFT JOIN CurrentCapacity cc ON true
        LEFT JOIN CurrentPos cp ON true
        LEFT JOIN MaxRange mr ON true
        LEFT JOIN CarCfg cfg ON true
        "#
    );

    let r = sqlx::query(&sql).bind(car_id).fetch_one(pool).await?;
    let usable_new: Option<f64> = r.try_get("usable_new_kwh").ok().flatten();
    let current_cap: Option<f64> = r.try_get("current_capacity_kwh").ok().flatten();
    let max_range_new: Option<f64> = r.try_get("max_range_new_km").ok().flatten();
    let current_range_100: Option<f64> = r.try_get("current_range_100_km").ok().flatten();
    let current_soc: Option<i32> = r.try_get("current_soc").ok().flatten();

    let (health_pct, degradation_pct, cap_diff) = match (usable_new, current_cap) {
        (Some(un), Some(cc)) if un > 0.0 => {
            let deg = (100.0 - (cc * 100.0 / un)).max(0.0);
            let h = (100.0 - deg).min(100.0);
            (Some(h), Some(deg), Some(cc - un))
        }
        _ => (None, None, None),
    };

    let range_lost = match (max_range_new, current_range_100) {
        (Some(mr), Some(cr)) => Some((mr - cr).max(0.0)),
        _ => None,
    };
    let stored_kwh = match (current_soc, current_cap) {
        (Some(soc), Some(cc)) => Some(soc as f64 * cc / 100.0),
        _ => None,
    };

    let res = BatteryHealthSummary {
        usable_new_kwh: usable_new,
        current_capacity_kwh: current_cap,
        capacity_diff_kwh: cap_diff,
        health_pct,
        degradation_pct,
        max_range_new_km: max_range_new,
        current_range_100_km: current_range_100,
        range_lost_km: range_lost,
        rated_efficiency_wh_km: r.try_get("rated_efficiency_wh_km").ok().flatten(),
        current_soc,
        current_stored_kwh: stored_kwh,
        lfp_battery: r.try_get("lfp_battery").unwrap_or(false),
    };
    cache.write().await.insert(car_id, (Instant::now(), res.clone()));
    Ok(res)
}

pub async fn get_battery_health(pool: &PgPool, car_id: i64) -> Result<BatteryHealthResponse, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let summary = get_battery_health_summary(pool, car_id, &settings.preferred_range).await?;
    let rated_eff_100 = summary.rated_efficiency_wh_km.unwrap_or(150.0) / 10.0;

    let drow = sqlx::query(
        r#"
        SELECT
            COALESCE(sum(distance), 0)::float8 AS logged_km,
            COALESCE(max(end_km), 0)::float8 AS odometer_km,
            COALESCE(max(end_km) - min(start_km), 0)::float8 AS mileage_span_km
        FROM drives
        WHERE car_id = $1 AND end_date IS NOT NULL
        "#,
    )
    .bind(car_id)
    .fetch_one(pool)
    .await?;

    let crow = sqlx::query(
        r#"
        SELECT
            count(*)::bigint AS total_charges,
            COALESCE(sum(charge_energy_added), 0)::float8 AS added_kwh,
            COALESCE(sum(GREATEST(charge_energy_added, COALESCE(charge_energy_used, charge_energy_added))), 0)::float8 AS used_kwh
        FROM charging_processes
        WHERE car_id = $1 AND charge_energy_added > 0.01
        "#,
    )
    .bind(car_id)
    .fetch_one(pool)
    .await?;

    let acdc_rows = sqlx::query(
        r#"
        SELECT
            COALESCE(ct.charge_type, 'AC') AS charge_type,
            COALESCE(sum(GREATEST(cp.charge_energy_added, COALESCE(cp.charge_energy_used, cp.charge_energy_added))), 0)::float8 AS used_kwh
        FROM charging_processes cp
        LEFT JOIN LATERAL (
            SELECT CASE WHEN NULLIF(mode() WITHIN GROUP (ORDER BY c.charger_phases), 0) IS NULL THEN 'DC' ELSE 'AC' END AS charge_type
            FROM charges c
            WHERE c.charging_process_id = cp.id
        ) ct ON true
        WHERE cp.car_id = $1 AND cp.charge_energy_added > 0.01
        GROUP BY 1
        "#,
    )
    .bind(car_id)
    .fetch_all(pool)
    .await?;

    let mut ac_kwh = 0.0;
    let mut dc_kwh = 0.0;
    for ar in acdc_rows {
        let ct: String = ar.try_get("charge_type").unwrap_or_else(|_| "AC".into());
        let u: f64 = ar.try_get("used_kwh").unwrap_or(0.0);
        if ct == "DC" { dc_kwh = u; } else { ac_kwh = u; }
    }

    let added_kwh: f64 = crow.try_get("added_kwh").unwrap_or(0.0);
    let used_kwh: f64 = crow.try_get("used_kwh").unwrap_or(0.0);
    let cycles = summary.usable_new_kwh.filter(|&u| u > 0.0).map(|u| (added_kwh / u).floor() as i64);
    let chg_eff = if used_kwh > 0.01 { Some((added_kwh / used_kwh * 100.0).min(100.0)) } else { None };

    let tz = active_tz();
    let hist_rows = sqlx::query(
        r#"
        SELECT
            to_char(cp.end_date AT TIME ZONE 'UTC' AT TIME ZONE $3, 'YYYY-MM-DD') AS dt,
            AVG(p.odometer)::float8 AS odometer_km,
            AVG(c.rated_battery_range_km * $2 / NULLIF(c.usable_battery_level, 0))::float8 AS kwh
        FROM charging_processes cp
        JOIN (
            SELECT charging_process_id, MAX(date) AS date
            FROM charges WHERE usable_battery_level > 0
            GROUP BY charging_process_id
        ) lc ON cp.id = lc.charging_process_id
        INNER JOIN charges c ON c.charging_process_id = cp.id AND c.date = lc.date
        INNER JOIN positions p ON p.id = cp.position_id
        WHERE cp.car_id = $1
          AND cp.end_date IS NOT NULL
          AND cp.charge_energy_added >= $2
          AND p.odometer IS NOT NULL
        GROUP BY 1
        ORDER BY 1 ASC
        "#,
    )
    .bind(car_id)
    .bind(rated_eff_100)
    .bind(&tz)
    .fetch_all(pool)
    .await?;

    let mut history = Vec::with_capacity(hist_rows.len());
    for hr in hist_rows {
        let kwh: Option<f64> = hr.try_get("kwh").ok().flatten();
        let odo: Option<f64> = hr.try_get("odometer_km").ok().flatten();
        if let (Some(k), Some(o)) = (kwh, odo) {
            history.push(BatteryHistoryPoint {
                date: hr.try_get("dt").unwrap_or_default(),
                odometer_km: o,
                kwh: k,
                pct_of_new: summary.usable_new_kwh.filter(|&u| u > 0.0).map(|u| (k / u * 100.0).min(100.0)),
            });
        }
    }

    Ok(BatteryHealthResponse {
        summary,
        logged_km: drow.try_get("logged_km").unwrap_or(0.0),
        odometer_km: drow.try_get("odometer_km").unwrap_or(0.0),
        mileage_span_km: drow.try_get("mileage_span_km").unwrap_or(0.0),
        total_charges: crow.try_get("total_charges").unwrap_or(0),
        charging_cycles: cycles,
        total_energy_added_kwh: added_kwh,
        total_energy_used_kwh: used_kwh,
        charging_efficiency_pct: chg_eff,
        ac_energy_kwh: ac_kwh,
        dc_energy_kwh: dc_kwh,
        history,
    })
}

#[derive(Serialize)]
pub struct MonthlyStat {
    pub month: String,
    pub distance_km: f64,
    pub drives: i64,
    pub energy_kwh: f64,
    pub wh_per_km: Option<f64>,
    pub charge_kwh: f64,
    pub charges: i64,
}

#[derive(Serialize)]
pub struct TempEfficiency {
    pub temp_c: i32,
    pub wh_per_km: f64,
    pub total_km: f64,
    pub avg_speed_kmh: f64,
}

#[derive(Serialize)]
pub struct SpeedEfficiency {
    pub speed_bucket: i32,
    pub wh_per_km: f64,
    pub total_km: f64,
    pub drives: i64,
}

#[derive(Serialize)]
pub struct StateStat {
    pub state: String,
    pub hours: f64,
    pub pct: f64,
}

#[derive(Serialize)]
pub struct VampireDrainRow {
    pub start_date: String,
    pub end_date: String,
    pub duration_hours: f64,
    pub sleep_pct: f64,
    pub soc_diff: i32,
    pub range_lost_km: Option<f64>,
    pub energy_lost_kwh: Option<f64>,
    pub avg_power_w: Option<f64>,
}

#[derive(Serialize)]
pub struct SoftwareUpdateRow {
    pub id: i64,
    pub version: String,
    pub start_date: String,
    pub duration_min: Option<i64>,
}

#[derive(Serialize)]
pub struct TopLocationRow {
    pub name: String,
    pub visits: i64,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
}

#[derive(Serialize)]
pub struct StatsResponse {
    pub monthly: Vec<MonthlyStat>,
    pub temp_efficiency: Vec<TempEfficiency>,
    pub speed_efficiency: Vec<SpeedEfficiency>,
    pub states: Vec<StateStat>,
    pub vampire_drain: Vec<VampireDrainRow>,
    pub updates: Vec<SoftwareUpdateRow>,
    pub top_locations: Vec<TopLocationRow>,
}

pub async fn get_stats(pool: &PgPool, car_id: i64, days: Option<i64>) -> Result<StatsResponse, sqlx::Error> {
    let settings = get_settings(pool).await?;
    let use_ideal = settings.preferred_range == "ideal";
    let rs = if use_ideal { "start_ideal_range_km" } else { "start_rated_range_km" };
    let re = if use_ideal { "end_ideal_range_km" } else { "end_rated_range_km" };

    // 1. Monthly stats (last 18 months or within days)
    let tz = active_tz();
    let m_sql = format!(
        r#"
        WITH dm AS (
            SELECT
                to_char(d.start_date AT TIME ZONE 'UTC' AT TIME ZONE $3, 'YYYY-MM') AS month,
                COALESCE(sum(d.distance), 0)::float8 AS distance_km,
                count(*)::bigint AS drives,
                COALESCE(sum(CASE WHEN (d.{rs} - d.{re}) > 0 THEN (d.{rs} - d.{re}) * c.efficiency ELSE 0 END), 0)::float8 AS energy_kwh,
                (
                    sum(CASE WHEN d.distance > 0 AND (d.{rs} - d.{re}) >= 0.1 THEN (d.{rs} - d.{re}) * c.efficiency ELSE 0 END)
                    / NULLIF(sum(CASE WHEN d.distance > 0 AND (d.{rs} - d.{re}) >= 0.1 THEN d.distance ELSE 0 END), 0)
                    * 1000.0
                )::float8 AS wh_per_km
            FROM drives d
            JOIN cars c ON c.id = d.car_id
            WHERE d.car_id = $1 AND d.end_date IS NOT NULL
              AND ($2::bigint IS NULL OR d.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
            GROUP BY 1
        ),
        cm AS (
            SELECT
                to_char(cp.start_date AT TIME ZONE 'UTC' AT TIME ZONE $3, 'YYYY-MM') AS month,
                COALESCE(sum(cp.charge_energy_added), 0)::float8 AS charge_kwh,
                count(*)::bigint AS charges
            FROM charging_processes cp
            WHERE cp.car_id = $1 AND cp.charge_energy_added > 0.01
              AND ($2::bigint IS NULL OR cp.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
            GROUP BY 1
        )
        SELECT
            COALESCE(dm.month, cm.month) AS month,
            COALESCE(dm.distance_km, 0)::float8 AS distance_km,
            COALESCE(dm.drives, 0)::bigint AS drives,
            COALESCE(dm.energy_kwh, 0)::float8 AS energy_kwh,
            dm.wh_per_km,
            COALESCE(cm.charge_kwh, 0)::float8 AS charge_kwh,
            COALESCE(cm.charges, 0)::bigint AS charges
        FROM dm
        FULL OUTER JOIN cm ON dm.month = cm.month
        ORDER BY 1 ASC
        "#
    );
    let m_rows = sqlx::query(&m_sql).bind(car_id).bind(days).bind(&tz).fetch_all(pool).await?;
    let monthly = m_rows
        .into_iter()
        .map(|r| MonthlyStat {
            month: r.try_get("month").unwrap_or_default(),
            distance_km: r.try_get("distance_km").unwrap_or(0.0),
            drives: r.try_get("drives").unwrap_or(0),
            energy_kwh: r.try_get("energy_kwh").unwrap_or(0.0),
            wh_per_km: r.try_get("wh_per_km").ok().flatten(),
            charge_kwh: r.try_get("charge_kwh").unwrap_or(0.0),
            charges: r.try_get("charges").unwrap_or(0),
        })
        .collect();

    // 2. Efficiency by outdoor temperature (5C buckets)
    let t_sql = format!(
        r#"
        WITH t AS (
            SELECT
                (ROUND(outside_temp_avg::numeric / 5.0, 0) * 5)::int AS temp_c,
                sum({rs} - {re})::float8 AS total_range,
                sum(distance)::float8 AS total_distance,
                sum(duration_min)::float8 AS duration,
                car_id
            FROM drives
            WHERE distance >= 3
              AND car_id = $1
              AND ({rs} - {re}) > 0.1
              AND outside_temp_avg IS NOT NULL
              AND ($2::bigint IS NULL OR start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
            GROUP BY 1, car_id
        )
        SELECT
            t.temp_c,
            (t.total_range * c.efficiency / NULLIF(t.total_distance, 0) * 1000.0)::float8 AS wh_per_km,
            t.total_distance AS total_km,
            (t.total_distance / NULLIF(t.duration, 0) * 60.0)::float8 AS avg_speed_kmh
        FROM t
        JOIN cars c ON c.id = t.car_id
        WHERE t.total_distance >= 10
        ORDER BY t.temp_c ASC
        "#
    );
    let t_rows = sqlx::query(&t_sql).bind(car_id).bind(days).fetch_all(pool).await?;
    let temp_efficiency = t_rows
        .into_iter()
        .filter_map(|r| {
            Some(TempEfficiency {
                temp_c: r.try_get("temp_c").ok()?,
                wh_per_km: r.try_get("wh_per_km").ok()?,
                total_km: r.try_get("total_km").ok()?,
                avg_speed_kmh: r.try_get("avg_speed_kmh").unwrap_or(0.0),
            })
        })
        .collect();

    // 3. Efficiency by speed (20 km/h buckets)
    let sp_sql = format!(
        r#"
        WITH sb AS (
            SELECT
                car_id,
                (FLOOR((distance / NULLIF(duration_min, 0) * 60.0) / 20.0) * 20)::int AS speed_bucket,
                ({rs} - {re})::float8 AS range_loss,
                distance::float8 AS distance
            FROM drives
            WHERE distance >= 3
              AND duration_min > 0
              AND car_id = $1
              AND ({rs} - {re}) > 0.1
              AND ($2::bigint IS NULL OR start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        )
        SELECT
            sb.speed_bucket,
            (sum(sb.range_loss * c.efficiency) / NULLIF(sum(sb.distance), 0) * 1000.0)::float8 AS wh_per_km,
            sum(sb.distance)::float8 AS total_km,
            count(*)::bigint AS drives
        FROM sb
        JOIN cars c ON c.id = sb.car_id
        WHERE sb.speed_bucket >= 0 AND sb.speed_bucket <= 160
        GROUP BY sb.speed_bucket, c.efficiency
        ORDER BY sb.speed_bucket ASC
        "#
    );
    let sp_rows = sqlx::query(&sp_sql).bind(car_id).bind(days).fetch_all(pool).await?;
    let speed_efficiency = sp_rows
        .into_iter()
        .filter_map(|r| {
            Some(SpeedEfficiency {
                speed_bucket: r.try_get("speed_bucket").ok()?,
                wh_per_km: r.try_get("wh_per_km").ok()?,
                total_km: r.try_get("total_km").ok()?,
                drives: r.try_get("drives").unwrap_or(0),
            })
        })
        .collect();

    // 4. States breakdown
    let st_rows = sqlx::query(
        r#"
        SELECT
            state::text AS state,
            COALESCE(sum(EXTRACT(EPOCH FROM (COALESCE(end_date, NOW() AT TIME ZONE 'UTC') - start_date))), 0)::float8 / 3600.0 AS hours
        FROM states
        WHERE car_id = $1
          AND ($2::bigint IS NULL OR start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        GROUP BY 1
        ORDER BY 2 DESC
        "#,
    )
    .bind(car_id)
    .bind(days)
    .fetch_all(pool)
    .await?;

    let mut raw_states: Vec<(String, f64)> = st_rows
        .into_iter()
        .map(|r| (r.try_get("state").unwrap_or_default(), r.try_get("hours").unwrap_or(0.0)))
        .collect();
    let total_h: f64 = raw_states.iter().map(|(_, h)| *h).sum();
    let states = raw_states
        .drain(..)
        .map(|(state, hours)| StateStat {
            state,
            hours,
            pct: if total_h > 0.0 { hours / total_h * 100.0 } else { 0.0 },
        })
        .collect();

    // 5. Vampire Drain (standby periods > 6h, last 30)
    let vd_sql = format!(
        r#"
        WITH merge AS (
            SELECT
                c.start_date, c.end_date,
                c.{rs}::float8 AS sr, c.{re}::float8 AS er,
                c.start_battery_level::int AS sb, c.end_battery_level::int AS eb,
                p.odometer::float8 AS skm, p.odometer::float8 AS ekm
            FROM charging_processes c
            JOIN positions p ON c.position_id = p.id
            WHERE c.car_id = $1 AND c.end_date IS NOT NULL
              AND ($2::bigint IS NULL OR c.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
            UNION ALL
            SELECT
                d.start_date, d.end_date,
                d.{rs}::float8 AS sr, d.{re}::float8 AS er,
                sp.battery_level::int AS sb, ep.battery_level::int AS eb,
                d.start_km::float8 AS skm, d.end_km::float8 AS ekm
            FROM drives d
            JOIN positions sp ON d.start_position_id = sp.id
            JOIN positions ep ON d.end_position_id = ep.id
            WHERE d.car_id = $1 AND d.end_date IS NOT NULL
              AND ($2::bigint IS NULL OR d.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        ),
        v AS (
            SELECT
                lag(t.end_date) OVER w AS start_date,
                t.start_date AS end_date,
                lag(t.er) OVER w AS start_range,
                t.sr AS end_range,
                lag(t.ekm) OVER w AS start_km,
                t.skm AS end_km,
                EXTRACT(EPOCH FROM (t.start_date - lag(t.end_date) OVER w))::float8 AS duration,
                lag(t.eb) OVER w AS start_battery,
                t.sb AS end_battery
            FROM merge t
            WINDOW w AS (ORDER BY t.start_date ASC)
        )
        SELECT
            v.start_date,
            v.end_date,
            (v.duration / 3600.0)::float8 AS duration_hours,
            LEAST(100.0, GREATEST(0.0, COALESCE(st.sleep, 0)::float8 / NULLIF(v.duration, 0) * 100.0))::float8 AS sleep_pct,
            GREATEST(COALESCE(v.start_battery - v.end_battery, 0), 0)::int AS soc_diff,
            (v.start_range - v.end_range)::float8 AS range_lost_km,
            ((v.start_range - v.end_range) * c.efficiency)::float8 AS energy_lost_kwh,
            (((v.start_range - v.end_range) * c.efficiency) / NULLIF(v.duration / 3600.0, 0) * 1000.0)::float8 AS avg_power_w
        FROM v
        JOIN cars c ON c.id = $1
        LEFT JOIN LATERAL (
            SELECT EXTRACT(EPOCH FROM sum(LEAST(COALESCE(s.end_date, v.end_date), v.end_date) - GREATEST(s.start_date, v.start_date))) AS sleep
            FROM states s
            WHERE s.car_id = $1
              AND s.state IN ('asleep', 'offline')
              AND s.start_date < v.end_date
              AND (s.end_date IS NULL OR s.end_date > v.start_date)
        ) st ON true
        WHERE v.duration >= 21600
          AND v.start_range IS NOT NULL AND v.end_range IS NOT NULL
          AND (v.start_range - v.end_range) >= 0
          AND ABS(COALESCE(v.end_km - v.start_km, 0)) < 1.5
        ORDER BY v.start_date DESC
        LIMIT 25
        "#
    );
    let vd_rows = sqlx::query(&vd_sql).bind(car_id).bind(days).fetch_all(pool).await?;
    let vampire_drain = vd_rows
        .into_iter()
        .filter_map(|r| {
            Some(VampireDrainRow {
                start_date: dt_iso(r.try_get("start_date").ok()?),
                end_date: dt_iso(r.try_get("end_date").ok()?),
                duration_hours: r.try_get("duration_hours").unwrap_or(0.0),
                sleep_pct: r.try_get("sleep_pct").unwrap_or(0.0),
                soc_diff: r.try_get("soc_diff").unwrap_or(0),
                range_lost_km: r.try_get("range_lost_km").ok().flatten(),
                energy_lost_kwh: r.try_get("energy_lost_kwh").ok().flatten(),
                avg_power_w: r.try_get("avg_power_w").ok().flatten(),
            })
        })
        .collect();

    // 6. Software updates
    let u_rows = sqlx::query(
        r#"
        SELECT
            id::bigint AS id,
            split_part(version, ' ', 1) AS version,
            start_date,
            (EXTRACT(EPOCH FROM (end_date - start_date)) / 60.0)::bigint AS duration_min
        FROM updates
        WHERE car_id = $1
        ORDER BY start_date DESC
        LIMIT 40
        "#,
    )
    .bind(car_id)
    .fetch_all(pool)
    .await?;
    let updates = u_rows
        .into_iter()
        .filter_map(|r| {
            Some(SoftwareUpdateRow {
                id: r.try_get("id").ok()?,
                version: r.try_get("version").ok()?,
                start_date: dt_iso(r.try_get("start_date").ok()?),
                duration_min: r.try_get("duration_min").ok().flatten(),
            })
        })
        .collect();

    // 7. Top visited locations
    let loc_rows = sqlx::query(
        r#"
        SELECT
            COALESCE(
                g.name,
                NULLIF(CONCAT_WS(', ', COALESCE(a.name, NULLIF(CONCAT_WS(' ', a.road, a.house_number), '')), COALESCE(a.city, a.neighbourhood)), '')
            ) AS name,
            count(*)::bigint AS visits,
            avg(ep.latitude)::float8 AS lat,
            avg(ep.longitude)::float8 AS lng
        FROM drives d
        LEFT JOIN addresses a ON a.id = d.end_address_id
        LEFT JOIN geofences g ON g.id = d.end_geofence_id
        LEFT JOIN positions ep ON ep.id = d.end_position_id
        WHERE d.car_id = $1
          AND d.end_date IS NOT NULL
          AND ($2::bigint IS NULL OR d.start_date >= (NOW() AT TIME ZONE 'UTC') - ($2::bigint * INTERVAL '1 day'))
        GROUP BY 1
        HAVING COALESCE(
            g.name,
            NULLIF(CONCAT_WS(', ', COALESCE(a.name, NULLIF(CONCAT_WS(' ', a.road, a.house_number), '')), COALESCE(a.city, a.neighbourhood)), '')
        ) IS NOT NULL
        ORDER BY visits DESC
        LIMIT 15
        "#,
    )
    .bind(car_id)
    .bind(days)
    .fetch_all(pool)
    .await?;

    let top_locations = loc_rows
        .into_iter()
        .filter_map(|r| {
            Some(TopLocationRow {
                name: r.try_get("name").ok()?,
                visits: r.try_get("visits").unwrap_or(0),
                lat: r.try_get("lat").ok().flatten(),
                lng: r.try_get("lng").ok().flatten(),
            })
        })
        .collect();

    Ok(StatsResponse {
        monthly,
        temp_efficiency,
        speed_efficiency,
        states,
        vampire_drain,
        updates,
        top_locations,
    })
}
