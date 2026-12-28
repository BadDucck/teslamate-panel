#!/bin/sh
set -eu

OPTIONS="/data/options.json"
export HOST="0.0.0.0"
export PORT="3100"
export DATA_DIR="/data"
export DATABASE_HOST="$(jq -r '.database_host // "local-teslamate-db"' "$OPTIONS")"
export DATABASE_PORT="$(jq -r '.database_port // 5432' "$OPTIONS")"
export DATABASE_USER="$(jq -r '.database_user // "teslamate"' "$OPTIONS")"
export DATABASE_PASS="$(jq -r '.database_pass // ""' "$OPTIONS")"
export DATABASE_NAME="$(jq -r '.database_name // "teslamate"' "$OPTIONS")"
export MQTT_HOST="$(jq -r '.mqtt_host // "local-teslamate-mqtt"' "$OPTIONS")"
export MQTT_PORT="$(jq -r '.mqtt_port // 1883' "$OPTIONS")"
export MQTT_NAMESPACE="$(jq -r '.mqtt_namespace // ""' "$OPTIONS")"
export PANEL_USER="$(jq -r '.panel_user // ""' "$OPTIONS")"
export PANEL_PASS="$(jq -r '.panel_pass // ""' "$OPTIONS")"
export HA_API_TOKEN="$(jq -r '.ha_api_token // ""' "$OPTIONS")"
export PUBLIC_BASE_URL="$(jq -r '.public_base_url // ""' "$OPTIONS")"
export TZ="$(jq -r '.tz // "Europe/Istanbul"' "$OPTIONS")"

exec /usr/local/bin/teslamate-panel
