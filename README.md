<div align="center">
  <br />
  <a href="https://duckhosts.com">
    <img src="static/duckhosts-logo.png" alt="DuckHosts" height="32" />
  </a>
  <h1>Panel for TeslaMate</h1>
  <p>
    <strong>An unofficial, independent, ultra-lightweight Rust web dashboard — a simple Grafana alternative for viewing your self-hosted TeslaMate database.</strong>
  </p>
  <p>
    <a href="#english">English</a> · <a href="#türkçe">Türkçe</a>
  </p>
  <p>
    <img src="https://img.shields.io/badge/Rust-Axum%20%2B%20SQLx-000000?style=flat-square&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/RAM-~3%20MB-10B981?style=flat-square" alt="RAM" />
    <img src="https://img.shields.io/badge/Theme-Pure%20OLED%20Black-000000?style=flat-square" alt="OLED Black" />
    <img src="https://img.shields.io/badge/Languages-TR%20%7C%20EN-38BDF8?style=flat-square" alt="Languages" />
    <img src="https://img.shields.io/badge/Database-Read--Only-F59E0B?style=flat-square" alt="Read Only" />
    <img src="https://img.shields.io/badge/License-MIT-white?style=flat-square" alt="MIT License" />
  </p>
  <br />
  <img src="docs/screenshots/overview.png" alt="TeslaMate Panel Overview" width="100%" />
  <p><sub><em>All screenshots shown below use synthetic, anonymized demonstration data.</em></sub></p>
</div>

---

<a id="english"></a>

## English

### Overview

**Panel for TeslaMate** is an independent, unofficial, single-binary Rust web interface built **solely as a simple, lightweight alternative to Grafana** for visualizing data already stored in your own self-hosted [TeslaMate](https://github.com/teslamate-org/teslamate) PostgreSQL database.

> [!NOTE]
> **Disclaimer & Non-Affiliation:** This project is an independent third-party visualization dashboard created exclusively to replace Grafana. It is **not affiliated with, endorsed by, sponsored by, or officially connected to TeslaMate (`teslamate-org`), Tesla, Inc., or Grafana Labs**. It contains **zero TeslaMate, Tesla, or Grafana source code** — it only reads standard tables from your own self-hosted database in `READ ONLY` mode (you must still run TeslaMate separately to log vehicle data). All product names and trademarks belong to their respective owners and are used solely to indicate compatibility.

Built with an OLED pure-black (`#000000`) aesthetic and plain, approachable labels so anyone — even on their very first visit — can immediately understand their vehicle's battery health, drives, charging history, and energy efficiency without fighting complex Grafana dashboards.

### Screenshots

> *All screenshots use synthetic, anonymized demo data.*

| Drive Detail (Route Map + Speed & Power) | Charge Detail (Supercharger Curve & Map) |
| :---: | :---: |
| ![Drive Detail](docs/screenshots/drive-detail.png) | ![Charge Detail](docs/screenshots/charge-detail.png) |

| Battery Health & Capacity Trend | Analytics (Monthly, Temperature & Speed) |
| :---: | :---: |
| ![Battery Health](docs/screenshots/battery.png) | ![Analytics](docs/screenshots/analytics.png) |

<details>
<summary><strong>First-Run Setup Screen (/setup)</strong></summary>
<br />
<p align="center">
  <img src="docs/screenshots/setup.png" alt="First-Run Setup" width="85%" />
</p>
</details>

### Why Replace Grafana?

Measured live on a **Raspberry Pi 5 (4 GB)** running a 9M+ row TeslaMate PostgreSQL database:

| Metric | Grafana (Official) | TeslaMate Panel (Rust) |
| :--- | :---: | :---: |
| **Memory Usage (RAM)** | ~260–300 MB | **~3.3 MB** (~80x lighter) |
| **Idle CPU** | ~0.1–0.5% | **~0.0%** |
| **External CDN Dependencies** | Multiple | **Zero** (Chart.js & Leaflet embedded) |
| **Mobile Experience** | Desktop-oriented | **Native-feel mobile UI + PWA** |
| **Live Vehicle Updates** | Page refresh | **Instant real-time stream (SSE)** |
| **Database Safety** | Standard connection | **Enforced PostgreSQL `READ ONLY`** |

### Features

- **Pure OLED Black Interface (`#000000`)**: Crisp hairline borders, tabular numerals, responsive desktop sidebar + mobile bottom navigation bar, and iOS/Android PWA (`Add to Home Screen`) support.
- **Bilingual (`TR | EN`)**: Instant 1-click Turkish and English switching across all pages, charts, tooltips, and date/number formatting.
- **First-Run Web Setup (`/setup`)**: On a fresh install with no password configured, the first visitor creates an administrator account directly from the browser. Passwords are salted and stretched (60,000 rounds of HMAC-SHA256) and stored locally in `/data/auth.json` (`0600`).
- **Passkey / WebAuthn Sign-In *(New in v1.2.0)***: Passwordless one-tap login with **Apple iCloud Keychain (Face ID / Touch ID)**, **Google Password Manager**, **Windows Hello**, **1Password**, and **Bitwarden**. Supports WebAuthn Conditional UI autofill (`autocomplete="username webauthn"`), multi-device passkey management modal inside the panel, automatic reverse-proxy HTTPS detection (`X-Forwarded-Proto` / `PUBLIC_BASE_URL`), and zero heavy WebAuthn crate bloat (built-in RFC 8949 CBOR + `p256` ES256 verifier persisted to `/data/passkeys.json`, `0600`).
- **Overview**: Multi-vehicle switcher, live battery level & charge limit bar, estimated range, climate/lock/sentry/door chips, 4-wheel TPMS tire pressure card (PSI), live dark OpenStreetMap location pin, 7-day battery trend, and recent drives & charges.
- **Drives**: Period filters (`7d / 30d / 90d / 1y / All`), instant address search, and a centered widescreen detail modal with:
  - Interactive dark route map (keyless OpenStreetMap tiles).
  - Combined **Speed (line) + Power (bi-color acceleration/regen bars)** chart with zero baseline, mode toggles (`All / Speed / Power`), and live hover readout.
  - **Battery % & Elevation** profile chart.
  - **Map + Chart synchronization**: hovering anywhere along the drive charts moves a live marker along the exact GPS point on the route map.
- **Charges**: AC/DC energy breakdown, charging efficiency, cost metrics, and a detail modal featuring the full **Power (kW) & SoC (%)** charging curve with voltage, current, and outdoor temperature in tooltips.
- **Battery Health**: Compatible with TeslaMate's PostgreSQL schema — health ring, degradation %, estimated usable capacity (kWh) vs. new, 100% projected range, charge cycles, and historical capacity trend over mileage.
- **Analytics**: Monthly mileage & charging bar chart, efficiency (`Wh/km`) vs. outdoor temperature, efficiency vs. speed bands, vehicle state breakdown, **Standby Drain (Vampire Drain)** for parked sessions > 6 hours, software update history, and most visited destinations.
- **Trips & Driving Heatmap *(New in v1.1.0)***:
  - **365-Day Activity Calendar**: GitHub-style daily driving heatmap with active days, streaks, busiest day, and total hours behind the wheel.
  - **Driving Heatmap**: Interactive dark Leaflet canvas density map of your most driven routes and areas.
  - **Grouped Road Trips**: Automatically groups consecutive drives separated by short stops or charging sessions into multi-leg trips with an interactive timeline modal (click any drive or charge leg for full details).
- **Deep Insights *(New in v1.1.0)***:
  - **Real-World Range vs. Rated Range**: Projects true 100% and current remaining range from your actual recent consumption (`Wh/km`) and usable battery capacity.
  - **4-Wheel TPMS History (PSI)**: Daily average PSI trend chart across all 4 tires with ambient temperature tooltips and automatic low-pressure / single-wheel leak detection alerts.
  - **Terrain & Grade Efficiency**: Compares consumption (`Wh/km`), mileage, and elevation gain/loss across **Uphill**, **Flat**, and **Downhill** drives.
  - **Standby, Sleep & Sentry Drain Breakdown**: Categorizes parked sessions (`≥ 2h`) into **Deep Sleep**, **Partially Awake**, and **Awake / Sentry** with daily `%` drop and average Watt draw.
  - **Efficiency by Software Version**: Enriches Tesla firmware update history with distance driven, average `Wh/km`, and average temperature per version.
- **Optional Home Assistant Summary API *(New in v1.1.0)***: Set `HA_API_TOKEN` (16+ chars) to enable `GET /api/ha/summary?car_id=<id>` with `X-HA-Token` authentication for lightweight Home Assistant REST sensors and Live Activities.
- **Strictly Read-Only**: Every PostgreSQL connection executes `SET SESSION CHARACTERISTICS AS TRANSACTION READ ONLY;` on connect — the panel cannot modify or corrupt TeslaMate data.

---

### Quick Start (Docker Compose)

#### Option A — Run alongside your existing TeslaMate stack (Recommended)

1. Clone this repository:
   ```bash
   git clone https://github.com/BadDucck/teslamate-panel.git
   cd teslamate-panel
   ```
2. Create your `.env` file from the template:
   ```bash
   cp .env.example .env
   ```
   Edit `.env` and set `DATABASE_PASS` (matching your existing TeslaMate PostgreSQL password) and `TZ` (e.g., `Europe/Istanbul`, `Europe/Berlin`, `America/New_York`).
3. Verify your existing TeslaMate Docker network name:
   ```bash
   docker network ls | grep teslamate
   ```
   Update the `networks:` name at the bottom of `docker-compose.yml` if yours differs from `teslamate_default`.
4. Build and start:
   ```bash
   docker compose up -d --build
   ```
5. Open **`http://<your-server-ip>:3100`** in your browser.
   You will automatically land on the **First-Run Setup (`/setup`)** page to create your username and password.

#### Option B — Replace `grafana` directly inside TeslaMate's `docker-compose.yml`

Simply remove or comment out the `grafana` service in your TeslaMate `docker-compose.yml` and add:

```yaml
  teslamate-panel:
    build: ./teslamate-panel
    restart: always
    environment:
      - DATABASE_HOST=database
      - DATABASE_PORT=5432
      - DATABASE_USER=teslamate
      - DATABASE_PASS=secret
      - DATABASE_NAME=teslamate
      - MQTT_HOST=mosquitto
      - MQTT_PORT=1883
      - TZ=Europe/Istanbul
    ports:
      - 3100:3100
    volumes:
      - teslamate-panel-data:/data
```

*(Remember to declare `teslamate-panel-data:` under top-level `volumes:`.)*

---

### Quick Start (Home Assistant OS / Raspberry Pi)

A ready-to-use Home Assistant Local Add-on definition is included in `ha-addon/`:

1. Copy the repository files (`Cargo.toml`, `src/`, `static/`) together with `ha-addon/{config.yaml,Dockerfile,ha-entrypoint.sh}` into `/addons/teslamate_panel/` on your Home Assistant OS host.
2. In Home Assistant, go to **Settings → Apps → App Store → ⋮ → Check for updates**.
3. Install **TeslaMate Panel (Rust)** from Local Apps.
4. Open the **Configuration** tab, set your `database_host`, `database_pass`, and `mqtt_host` (leave `panel_pass` empty to use the web First-Run Setup screen, or set a password directly).
5. Enable **Start on boot** and **Watchdog**, then start the app and visit `http://<pi-ip>:3100`.

---

### Build from Source

Requires Rust 1.80+ (Cargo):

```bash
git clone https://github.com/BadDucck/teslamate-panel.git
cd teslamate-panel
cargo build --release

DATABASE_HOST=127.0.0.1 \
DATABASE_PASS=your_db_password \
MQTT_HOST=127.0.0.1 \
DATA_DIR=./data \
TZ=Europe/Istanbul \
./target/release/teslamate-panel
```

---

### Configuration Reference

| Variable | Default | Description |
| :--- | :--- | :--- |
| `DATABASE_HOST` | `database` | PostgreSQL hostname |
| `DATABASE_PORT` | `5432` | PostgreSQL port |
| `DATABASE_USER` | `teslamate` | PostgreSQL username |
| `DATABASE_PASS` | *(empty)* | PostgreSQL password |
| `DATABASE_NAME` | `teslamate` | PostgreSQL database name |
| `MQTT_HOST` | `mosquitto` | MQTT broker host for live updates (optional; panel works gracefully without MQTT) |
| `MQTT_PORT` | `1883` | MQTT broker port |
| `MQTT_NAMESPACE` | *(empty)* | Optional TeslaMate MQTT namespace |
| `HOST` | `0.0.0.0` | Listen address |
| `PORT` | `3100` | Listen port |
| `DATA_DIR` | `/data` | Persistent directory storing `auth.json`, `passkeys.json`, and `session.key` |
| `TZ` | `UTC` | IANA timezone for daily/monthly grouping (e.g., `Europe/Istanbul`, `America/New_York`) |
| `PANEL_USER` | *(unset)* | Optional env override for username (skips `/setup` when paired with `PANEL_PASS`) |
| `PANEL_PASS` | *(unset)* | Optional env override for password (leave unset to use interactive `/setup`) |
| `PUBLIC_BASE_URL` | *(auto)* | Optional public HTTPS origin (e.g. `https://panel.example.com`) to pin WebAuthn Passkeys behind reverse proxies; auto-detected from `Host` + `X-Forwarded-Proto` when unset |
| `HA_API_TOKEN` | *(unset)* | Optional token (`>= 16` chars) enabling `GET /api/ha/summary` via `X-HA-Token` header for Home Assistant |

### Authentication, Passkeys & Password Reset

- **First-Run Setup:** When `PANEL_PASS` is unset and `/data/auth.json` does not exist, all routes redirect to `/setup`. Once an account is created, `/setup` permanently locks (`403 Forbidden`).
- **Passkeys (WebAuthn):** Sign in over HTTPS (or `localhost`), click the key icon (**Passkeys**) in the sidebar or top bar, and register your device with Face ID, Touch ID, Windows Hello, or your password manager. Registered public keys are stored locally in `/data/passkeys.json` (`0600`).
- **Brute-Force Protection:** 5 consecutive failed password or passkey login attempts temporarily block the client IP for 15 minutes.
- **Resetting a Forgotten Password:** Delete `/data/auth.json` inside your persistent volume and restart the container. The `/setup` screen will automatically appear again.

---

### Security & Privacy

- All PostgreSQL sessions are locked to `READ ONLY`.
- Session cookies are `HttpOnly`, `SameSite=Lax`, and HMAC-SHA256 signed with a locally generated 256-bit secret (`/data/session.key`).
- Zero telemetry, zero analytics, zero third-party script CDNs (Chart.js and Leaflet are compiled directly into the Rust binary).

### Third-Party Components & Attribution

This repository embeds or connects to the following open-source projects and data sources:

| Component | Version | License | Source |
| :--- | :---: | :---: | :--- |
| **Chart.js** | 4.4.7 | MIT | https://www.chartjs.org |
| **Leaflet** | 1.9.4 | BSD-2-Clause | https://leafletjs.com |
| **OpenStreetMap** map tiles | — | ODbL | https://www.openstreetmap.org/copyright |

Rust backend crates (`axum`, `sqlx`, `tokio`, `rumqttc`, etc.) are declared in `Cargo.toml` under their respective open-source licenses.

---

<a id="türkçe"></a>

## Türkçe

### Genel Bakış

**Panel for TeslaMate**, kendi sunucusunda veya Raspberry Pi üzerinde [TeslaMate](https://github.com/teslamate-org/teslamate) çalıştıran kullanıcılar için **yalnızca Grafana yerine kullanılabilecek basit, hafif ve modern bir web arayüzü** olarak Rust ile sıfırdan geliştirilmiştir.

> [!NOTE]
> **Yasal Uyarı ve Bağımsızlık Bildirimi:** Bu proje yalnızca mevcut TeslaMate veritabanını görüntülemek için **Grafana'ya basit bir alternatif** olarak hazırlanmış bağımsız ve gayriresmî bir arayüzdür. **TeslaMate (`teslamate-org`), Tesla, Inc. veya Grafana Labs ile hiçbir resmi bağlantısı, ortaklığı veya sponsorluğu yoktur.** Proje içinde TeslaMate, Tesla veya Grafana kaynak kodu bulunmaz; tamamen sıfırdan yazılmıştır ve kendi veritabanınızı yalnızca `READ ONLY` (salt-okunur) modda okur (araç verilerini toplamak için TeslaMate'in ayrıca kurulu olması gerekir). Tüm marka ve ürün adları ilgili hak sahiplerine aittir ve yalnızca uyumluluğu belirtmek amacıyla kullanılmıştır.

Teknik karmaşıklıktan uzak, ilk kez açan birinin bile zahmetsizce okuyabileceği sade bir tasarımla aracınızın pil durumunu, sürüş rotalarını, şarj eğrilerini, batarya sağlığını ve tüketim analizlerini tek yerde sunar.

### Ekran Görüntüleri

> *Aşağıdaki tüm ekran görüntüleri tamamen sentetik ve anonim demo verileriyle oluşturulmuştur.*

| Sürüş Detayı (Rota Haritası + Hız & Güç) | Şarj Detayı (Güç Eğrisi & Konum) |
| :---: | :---: |
| ![Sürüş Detayı](docs/screenshots/drive-detail.png) | ![Şarj Detayı](docs/screenshots/charge-detail.png) |

| Batarya Sağlığı & Kapasite Eğrisi | İstatistikler ve Verimlilik Analizi |
| :---: | :---: |
| ![Batarya Sağlığı](docs/screenshots/battery.png) | ![İstatistikler](docs/screenshots/analytics.png) |

### Neden Grafana Yerine Bu Panel?

9 milyondan fazla satır barındıran canlı bir TeslaMate veritabanıyla **Raspberry Pi 5 (4 GB)** üzerinde ölçülen gerçek değerler:

- **~3,3 MB RAM tüketimi** *(Grafana ~260–300 MB tüketir — yaklaşık 80 kat daha hafif)*
- **%0,0 boşta CPU kullanımı**
- **Sıfır harici CDN bağımlılığı** *(Chart.js ve Leaflet doğrudan derlenen binary içine gömülüdür)*
- **Anahtarsız karanlık haritalar** *(API anahtarı gerektirmeyen OpenStreetMap)*
- **Mobil öncelikli tasarım & PWA** *(iPhone/Android'de "Ana Ekrana Ekle" ile uygulama gibi çalışır)*
- **Salt-okunur veritabanı güvenliği** *(PostgreSQL bağlantısı `READ ONLY` olarak açılır, TeslaMate verilerine asla yazmaz)*

### Özellikler

- **Türkçe ve İngilizce (`TR | EN`) Dil Desteği:** Üst çubuktan tek tıkla anında dil değiştirme.
- **İlk Kurulum Ekranı (`/setup`):** Temiz kurulumda paneli ilk kez açtığınızda kullanıcı adı ve şifrenizi tarayıcıdan oluşturabilirsiniz. Şifre tuzlanıp 60.000 tur HMAC-SHA256 ile özetlenerek `/data/auth.json` dosyasında saklanır.
- **Passkey / Geçiş Anahtarı ile Giriş *(v1.2.0 Yeni)***: **Apple iCloud Anahtar Zinciri (Face ID / Touch ID)**, **Google Şifre Yöneticisi**, **Windows Hello**, **1Password** ve **Bitwarden** ile şifre yazmadan tek dokunuşla giriş. Tarayıcı otomatik doldurma (Conditional UI), panel içi çoklu cihaz yönetim penceresi, ters proxy arkasında otomatik HTTPS algılama (`PUBLIC_BASE_URL` isteğe bağlı) ve `/data/passkeys.json` (`0600`) yerel saklama desteği.
- **Genel Bakış:** Çoklu araç seçimi, canlı pil seviyesi ve menzil, kilit/klima/nöbetçi/kapı göstergeleri, 4 teker TPMS lastik basıncı (PSI), son konum haritası, 7 günlük pil grafiği ve son sürüş/şarjlar.
- **Sürüşler:** Dönem filtreleri, adres arama ve ekranın ortasında açılan geniş detay penceresinde:
  - Karanlık tema interaktif rota haritası,
  - Aynı grafikte **Hız (çizgi) + Güç (çekiş/rejenerasyon iki renkli çubuk)** görünümü (`Tümü / Hız / Güç` seçicili),
  - **Pil & Rakım** profili,
  - Grafik üzerinde fareyi kaydırırken haritada aracın tam o andaki konumunu gösteren **canlı senkronize işaretçi**.
- **Şarjlar:** AC/DC enerji dağılımı, şarj verimliliği, maliyet özeti ve oturum bazlı **Güç (kW) & Pil (%)** şarj eğrisi.
- **Batarya Sağlığı:** TeslaMate veritabanı şemasıyla uyumlu batarya sağlık halkası, degradasyon yüzdesi, tahmini kapasite (kWh), %100 menzil karşılaştırması, şarj döngüsü ve kilometreye göre kapasite grafiği.
- **İstatistikler:** Aylık mesafe ve şarj grafiği, dış sıcaklık ve hıza göre tüketim (`Wh/km`), araç durum dağılımı, **Park Halinde Pil Kaybı (6 saat+)**, yazılım güncelleme geçmişi ve en sık gidilen yerler.
- **Yolculuklar & Harita *(v1.1.0 Yeni)***:
  - **365 Günlük Sürüş Aktivite Takvimi:** GitHub tarzı günlük sürüş ısı takvimi, aktif gün sayısı, en uzun seri ve en yoğun gün özeti.
  - **Sürüş Isı Haritası:** En sık kullandığınız rotaların ve bölgelerin karanlık harita yoğunluk görünümü.
  - **Gruplanmış Uzun Yollar (Trips):** Kısa duraklar ve şarj molalarıyla birbirine bağlanan sürüşleri tek yolculukta birleştirme ve tıklanabilir adım zaman çizelgesi.
- **Derin Analiz *(v1.1.0 Yeni)***:
  - **Gerçek Menzil vs Fabrika Menzili:** Son dönem gerçek tüketiminize (`Wh/km`) ve kullanılabilir batarya kapasitenize göre gerçek %100 ve anlık menzil tahmini.
  - **Lastik Basınç (TPMS) Geçmişi (PSI):** 4 lastiğin günlük ortalama PSI trend grafiği + düşük basınç ve tekil lastik kaçak uyarısı.
  - **Eğim ve Yol Profili Verimliliği:** **Yokuş Yukarı**, **Düz Yol** ve **Yokuş Aşağı** sürüşlerde `Wh/km` tüketim kıyası.
  - **Park, Uyku ve Nöbetçi Modu Kaybı:** 2 saat üzeri parkların **Derin Uyku**, **Kısmi Uyanık** ve **Uyanık / Nöbetçi** ayrımında günlük `%` ve `W` tüketim analizi.
  - **Yazılım Sürümüne Göre Tüketim:** Kurulan her Tesla yazılım sürümünde yapılan km, ortalama `Wh/km` ve ortalama dış sıcaklık.

### Hızlı Kurulum (Docker Compose)

```bash
git clone https://github.com/BadDucck/teslamate-panel.git
cd teslamate-panel
cp .env.example .env
# .env dosyasında DATABASE_PASS ve TZ değerlerini düzenleyin
docker compose up -d --build
```

Kurulum tamamlandıktan sonra tarayıcıdan **`http://<sunucu-ip>:3100`** adresini açın. İlk girişte otomatik olarak **İlk Kurulum (`/setup`)** ekranı açılacak ve kendi kullanıcı adı / şifrenizi oluşturabileceksiniz.

> **Şifre sıfırlama:** Şifrenizi unutursanız kalıcı `/data` dizinindeki `auth.json` dosyasını silip konteyneri yeniden başlatmanız yeterlidir; `/setup` ekranı yeniden aktif olur.

---

### License / Lisans

MIT License — Developed by **[DuckHosts](https://duckhosts.com)**.
