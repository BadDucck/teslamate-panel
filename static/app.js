(() => {
  'use strict';

  const I18N = {
    tr: {
      locale: 'tr-TR',
      pageTitle: 'TeslaMate · Araç Paneli',
      panelSubtitle: 'TeslaMate Paneli',
      navOverview: 'Genel Bakış',
      navDrives: 'Sürüşler',
      navCharges: 'Şarjlar',
      navBattery: 'Batarya Sağlığı',
      navStats: 'İstatistikler',
      navGroupExtended: 'Gelişmiş',
      navTrips: 'Yolculuklar & Harita',
      navInsights: 'Derin Analiz',
      navLive: 'Canlı Sürüş',
      mnavOverview: 'Özet',
      mnavDrives: 'Sürüşler',
      mnavCharges: 'Şarjlar',
      mnavBattery: 'Batarya',
      mnavStats: 'Analiz',
      mnavTrips: 'Yolculuk',
      mnavInsights: 'Derin',
      mnavLive: 'Canlı',
      logout: 'Çıkış Yap',
      refresh: 'Yenile',
      close: 'Kapat',
      unknownLocation: 'Bilinmeyen Konum',
      loadingOverview: 'Araç verileri yükleniyor...',
      loadingDrives: 'Sürüş geçmişi yükleniyor...',
      loadingDriveDetail: 'Rota ve grafik verileri hazırlanıyor...',
      loadingCharges: 'Şarj geçmişi yükleniyor...',
      loadingChargeDetail: 'Şarj eğrisi hazırlanıyor...',
      loadingBattery: 'Batarya sağlığı hesaplanıyor...',
      loadingStats: 'İstatistikler hazırlanıyor...',
      loadError: 'Veri yüklenirken hata oluştu',
      initError: 'Başlatılamadı',
      justNow: 'az önce',
      minAgo: (n) => `${n} dk önce`,
      hrAgo: (n) => `${n} saat önce`,
      dayAgo: (n) => `${n} gün önce`,
      minUnit: 'dk',
      hrUnit: 'sa',
      speedUnit: 'km/s',
      states: {
        driving: 'Sürüşte',
        charging: 'Şarj Oluyor',
        online: 'Çevrimiçi',
        asleep: 'Uykuda',
        suspended: 'Uykuya Geçiyor',
        offline: 'Çevrimdışı',
        updating: 'Güncelleniyor',
      },
      unknownState: 'Bilinmiyor',
      // Overview
      vehicleSummary: 'Araç Özeti',
      odometer: 'Kilometre',
      outside: 'Dış',
      cabin: 'Kabin',
      locked: 'Kilitli',
      unlocked: 'Kilit Açık',
      sentryOn: 'Nöbetçi Modu Açık',
      climateOn: 'Klima Açık',
      pluggedIn: 'Fişe Takılı',
      doorsOpen: 'Kapı / Bagaj Açık',
      speed: 'Hız',
      power: 'Güç',
      chargePower: 'Şarj Gücü',
      remaining: 'Kalan',
      chargeLimit: (p) => `Şarj limiti %${p}`,
      currentBattery: 'Güncel pil seviyesi',
      usablePct: (p) => ` · Kullanılabilir %${p}`,
      estRange: 'Tahmini menzil',
      lastLocTpms: 'Son Konum ve Lastik Basıncı',
      noLocation: 'Konum bilgisi yok',
      altitudeM: (m) => `${m} m rakım`,
      fl: 'Ön Sol',
      fr: 'Ön Sağ',
      rl: 'Arka Sol',
      rr: 'Arka Sağ',
      kpiTotalDist: 'Toplam Mesafe',
      kpiDrivesCount: (d, k) => `${d} sürüş · Son 30 günde ${k} km`,
      kpiAvgCons: 'Ortalama Tüketim',
      kpiPer100: (k) => `Her 100 km'de ~${k} kWh enerji`,
      kpiNetCons: 'Net sürüş tüketimi',
      kpiBatHealth: 'Batarya Sağlığı',
      kpiBatSub: (cap, rng) => `~${cap} kWh · %100'de ~${rng} km`,
      kpiBatNeedMore: 'Yeterli şarj kaydı yok',
      kpiTotalCharge: 'Toplam Şarj Enerjisi',
      kpiChargeSub: (c, eff) => `${c} şarj${eff ? ` · %${eff} verimlilik` : ''}`,
      soc7dTitle: 'Son 7 Gün Pil Seviyesi',
      soc7dSub: 'Sürüş ve şarjlar boyunca pil değişimi (%)',
      soc7dEmpty: 'Son 7 günde yeni sürüş veya şarj kaydı yok.',
      recentDrives: 'Son Sürüşler',
      recentDrivesSub: 'Rota ve grafikler için satıra tıklayın',
      recentCharges: 'Son Şarjlar',
      recentChargesSub: 'Şarj eğrisi için satıra tıklayın',
      viewAll: 'Tümünü Gör →',
      noDrives: 'Kayıtlı sürüş yok.',
      noCharges: 'Kayıtlı şarj yok.',
      // Drives
      drivesTitle: 'Sürüşler',
      drivesDesc: 'Herhangi bir sürüşe tıklayarak rota haritasını, hız ve tüketim grafiklerini inceleyin.',
      searchPlaceholder: 'Adres veya semt ara...',
      periods: { 7: '7 Gün', 30: '30 Gün', 90: '90 Gün', 365: '1 Yıl', 0: 'Tümü' },
      periodsStats: { 90: '90 Gün', 365: '1 Yıl', 0: 'Tüm Zamanlar' },
      allTypes: 'Tümü',
      colDate: 'Tarih',
      colRoute: 'Başlangıç → Varış',
      colDist: 'Mesafe',
      colDur: 'Süre',
      colBat: 'Pil',
      colCons: 'Tüketim',
      drivesEnergySub: (k) => `Toplam ${k} kWh sürüş enerjisi`,
      avgSpeed: 'Ortalama Hız',
      avgSpeedSub: 'Seçili dönem ortalaması',
      maxSpeed: 'En Yüksek Hız',
      maxSpeedSub: 'Dönem içi maksimum hız',
      noDrivesMatch: 'Seçili dönemde uygun sürüş bulunamadı.',
      showAllTime: 'Tüm Zamanları Göster',
      loadMoreDrives: 'Daha Fazla Sürüş Yükle',
      // Drive Detail
      driveDetailEyebrow: 'SÜRÜŞ DETAYI',
      driveNumber: (id, dt) => `SÜRÜŞ #${id} · ${dt}`,
      loading: 'Yükleniyor...',
      distDur: 'Mesafe / Süre',
      batUsage: 'Pil Kullanımı',
      energyUsed: (k) => `${k} kWh harcandı`,
      efficiency: 'Verimlilik',
      regenHint: (k) => `+${k} kWh geri kazanım`,
      speedAvgMax: 'Hız (Ort / Max)',
      maxPowerHint: (p) => `km/s · Max güç ${p} kW`,
      outsideTemp: 'Dış Sıcaklık',
      cabinAvg: 'Kabin Ort.',
      ascentDescent: (a, d) => `Tırmanış <strong>+${a} m</strong> / İniş <strong>-${d} m</strong>`,
      speedPowerTitle: 'Hız ve Güç Grafiği',
      legendSpeed: 'Hız (km/s)',
      legendPowerPos: 'Güç · Çekiş (+kW)',
      legendPowerNeg: 'Rejenerasyon (-kW)',
      hoverChartHint: 'Grafik üzerinde gezinin',
      modeBoth: 'Tümü',
      modeSpeed: 'Hız',
      modePower: 'Güç',
      socElevTitle: 'Pil Yüzdesi ve Rakım',
      socElevSub: 'Yol boyunca pil değişimi (%) ve yükseklik profili (m)',
      pinStart: 'Başlangıç',
      pinEnd: 'Varış',
      timePrefix: 'Saat',
      ttSpeed: (v) => `Hız: ${v} km/s`,
      ttRegen: (v) => `Rejenerasyon: ${v} kW`,
      ttDrivePower: (v) => `Güç (Çekiş): +${v} kW`,
      ttZeroPower: 'Güç: 0 kW',
      ttBattery: (v) => `Pil: %${v}`,
      ttBatteryRange: (soc, rng) => `Pil: %${soc}${rng != null ? `  ·  ${rng} km menzil` : ''}`,
      ttElevation: (v) => `Rakım: ${v} m`,
      driveDetailErr: 'Sürüş detayı yüklenemedi',
      // Charges
      chargesTitle: 'Şarjlar',
      chargesDesc: 'AC/DC dağılımı, şarj verimliliği ve oturum bazlı güç eğrileri.',
      energyAdded: 'Eklenen Enerji',
      chargesDurSub: (c, d) => `${c} şarj · ${d} toplam süre`,
      energyGrid: 'Şebekeden Çekilen',
      chargeEffHint: (e) => `%${e} şarj verimliliği`,
      measuredEnergy: 'Ölçülen enerji',
      acdcRatio: 'AC / DC Oranı',
      totalCost: 'Toplam Maliyet',
      avgCostKwh: (c) => `Ort. ${c} / kWh`,
      noCostHint: 'Maliyet kaydı girilmemiş',
      colLoc: 'Konum',
      colType: 'Tip',
      colEnergy: 'Enerji',
      colDurPower: 'Süre / Güç',
      rangeAdded: (k) => `+${k} km menzil`,
      effShort: (e) => `%${e} verim`,
      noChargesMatch: 'Seçili dönemde şarj kaydı bulunamadı.',
      loadMoreCharges: 'Daha Fazla Şarj Yükle',
      // Charge Detail
      chargeDetailEyebrow: 'ŞARJ DETAYI',
      chargeNumber: (id, type, dt) => `ŞARJ #${id} · ${type} · ${dt}`,
      addedUsed: 'Eklenen / Çekilen',
      usedHint: (u, eff) => `${u} kWh çekildi${eff ? ` (%${eff})` : ''}`,
      batLevel: 'Pil Seviyesi',
      peakAvgPower: 'Tepe / Ort. Güç',
      avgPowerDur: (p, d) => `Ort. ${p} · ${d}`,
      elecValues: 'Elektrik Değerleri',
      chargeCurveTitle: 'Şarj Eğrisi (Güç ve Pil Yüzdesi)',
      chargeCurveSub: 'Şarj süresince çekilen güç (kW) ve pil doluluk oranı (%)',
      ttChargePower: (v) => `Şarj Gücü: ${v} kW`,
      ttBatLevel: (v) => `Pil Seviyesi: %${v}`,
      ttVoltage: (v) => `Voltaj: ${v} V`,
      ttCurrent: (v) => `Akım: ${v} A`,
      ttOutsideTemp: (v) => `Dış Sıcaklık: ${v}°C`,
      chargeDetailErr: 'Şarj detayı yüklenemedi',
      // Battery
      batteryTitle: 'Batarya Sağlığı',
      batteryDesc: 'Kapasite, menzil ve batarya durum özeti.',
      lfpBadge: 'LFP Batarya',
      nmcBadge: 'NMC / NCA Batarya',
      batSummaryText: (h, d, r) => `Aracınızın bataryası ilk kayıtlı maksimum kapasitesinin <strong>%${h}</strong>'ini koruyor (tahmini <strong>%${d}</strong> kayıp). Tam şarj (%100) edildiğinde tahmini <strong>${r} km</strong> menzil sunuyor.`,
      batSummaryEmpty: 'Batarya sağlığını hesaplamak için daha fazla şarj verisi gerekiyor.',
      curNewCap: 'Güncel / Yeni Kapasite',
      diffKwh: (d) => `Fark: ${d} kWh`,
      usableCap: 'Kullanılabilir kapasite',
      range100: '%100 Menzil (Şimdi / Yeni)',
      rangeDiff: (r) => `Menzil farkı: -${r} km`,
      storedEnergy: 'Şu Anki Depolu Enerji',
      storedSub: (soc, ref) => `%${soc} doluluk · Referans ${ref} Wh/km`,
      chargeCycles: 'Şarj Döngüsü',
      totalSessions: (c) => `Toplam ${c} şarj oturumu`,
      acdcEnergy: 'AC / DC Şarj Enerjisi',
      chargeEfficiency: 'Şarj Verimliliği',
      loggedKm: (k) => `Kayıtlı: ${k} km`,
      capTrendTitle: 'Zamana ve Kilometreye Göre Batarya Kapasitesi',
      capTrendSub: 'Her noktada aracın o günkü tahmini kullanılabilir batarya kapasitesi (kWh)',
      capTrendEmpty: 'Grafik oluşturmak için yeterli şarj verisi yok.',
      ttCapacity: (k, pct) => `Kapasite: ${k} kWh${pct ? `  (%${pct} sağlık)` : ''}`,
      // Stats
      statsTitle: 'İstatistikler ve Analiz',
      statsDesc: 'Aylık sürüş trendleri, hava sıcaklığı ve hızın tüketime etkisi, park kaybı ve yazılım geçmişi.',
      monthlyTitle: 'Aylık Mesafe ve Şarj Enerjisi',
      monthlySub: 'Her ay kaç km yol yapıldığı ve kaç kWh şarj edildiği',
      dsDist: 'Mesafe (km)',
      dsCharge: 'Şarj (kWh)',
      ttMonthlyDist: (km, d) => `Mesafe: ${km} km (${d} sürüş)`,
      ttMonthlyCharge: (kwh, c) => `Şarj: ${kwh} kWh (${c} oturum)`,
      ttAvgCons: (wh) => `Ort. Tüketim: ${wh} Wh/km`,
      tempEffTitle: 'Sıcaklığa Göre Tüketim',
      tempEffSub: 'Hava sıcaklığına göre enerji tüketimi (Wh/km)',
      ttOutsideTitle: (c) => `Dış Sıcaklık: ${c}°C`,
      ttConsDetail: (wh, kwh100) => `Tüketim: ${wh} Wh/km (${kwh100} kWh/100km)`,
      ttTempMeta: (km, spd) => `Mesafe: ${km} km  ·  Ort. hız: ${spd} km/s`,
      speedEffTitle: 'Hıza Göre Tüketim',
      speedEffSub: 'Ortalama sürüş hızı aralıklarında enerji tüketimi (Wh/km)',
      ttSpeedRange: (a, b) => `Hız Aralığı: ${a}–${b} km/s`,
      ttSpeedMeta: (km, d) => `${km} km  ·  ${d} sürüş`,
      stateDistTitle: 'Araç Durum Dağılımı',
      stateDistSub: 'Aracın zamanını hangi modlarda geçirdiği',
      noData: 'Veri yok.',
      topLocTitle: 'En Sık Gidilen Yerler',
      topLocSub: 'Sürüşlerin en çok sonlandığı adresler',
      visitsCount: (v) => `${v} kez`,
      noLocData: 'Konum verisi yok.',
      drainTitle: 'Park Halinde Pil Kaybı',
      drainSub: '6 saatten uzun park sürelerinde uyku yüzdesi ve harcanan enerji',
      colParkPeriod: 'Park Dönemi',
      colSleepRate: 'Uyku Oranı',
      colBatLoss: 'Pil Kaybı',
      colAvgPow: 'Ort. Güç',
      noDrainData: '6 saatten uzun park kaydı bulunamadı.',
      updatesTitle: 'Yazılım Güncelleme Geçmişi',
      updatesSub: 'Araca kurulan Tesla yazılım sürümleri',
      noUpdates: 'Yazılım güncelleme kaydı yok.',
      // Trips, Heatmap & Calendar
      loadingTrips: 'Yolculuklar, ısı haritası ve takvim hazırlanıyor...',
      tripsTitle: 'Yolculuklar ve Isı Haritası',
      tripsDesc: 'Yıllık sürüş takvimi, rota yoğunluk ısı haritası ve şarj molalarıyla gruplanmış uzun yollar.',
      calTitle: '365 Günlük Sürüş Aktivite Takvimi',
      calSub: 'Her kare bir günü gösterir; renk koyulaştıkça o gün yapılan mesafe artar',
      calHoverHint: 'Detay için bir günün üzerine gelin',
      calDayReadout: (dt, km, d, kwh) => `${dt}  ·  ${km} km  ·  ${d} sürüş  ·  ${kwh} kWh`,
      calNoDriveDay: (dt) => `${dt}  ·  Sürüş yok`,
      calActiveDays: 'Aktif Sürüş Günü',
      calActiveSub: (s) => `En uzun seri: ${s} gün`,
      calStreakNow: (s) => `Mevcut seri: ${s} gün`,
      calTotal365: 'Son 365 Gün Mesafe',
      calDrives365: (d) => `${d} sürüş kaydı`,
      calHours365: 'Direksiyon Süresi',
      calHoursSub: 'Son 1 yıl toplam sürüş',
      calBusiest: 'En Aktif Gün',
      calLess: 'Az',
      calMore: 'Çok',
      calDaysShort: ['Pzt', '', 'Çar', '', 'Cum', '', 'Paz'],
      monthsShort: ['Oca', 'Şub', 'Mar', 'Nis', 'May', 'Haz', 'Tem', 'Ağu', 'Eyl', 'Eki', 'Kas', 'Ara'],
      heatmapTitle: 'Sürüş Isı Haritası',
      heatmapSub: 'En sık geçtiğiniz güzergahların ve bölgelerin yoğunluk haritası',
      heatmapSamples: (n) => `${n} GPS noktası`,
      heatmapLow: 'Seyrek',
      heatmapHigh: 'Yoğun',
      groupedTripsTitle: 'Gruplanmış Uzun Yollar (Trips)',
      groupedTripsSub: 'Kısa duraklar ve şarj molalarıyla birbirine bağlanan sürüşler — detay için tıklayın',
      tripLegsBadge: (d) => `${d} sürüş`,
      tripChgBadge: (c) => `${c} şarj molası`,
      tripTotalDur: 'Toplam Süre',
      tripDriveChgDur: (d, c) => c > 0 ? `${d} sürüş · ${c} şarj` : `${d} sürüş`,
      noTripsData: 'Seçili dönemde gruplanmış uzun yolculuk bulunamadı.',
      tripDetailEyebrow: 'YOLCULUK DETAYI',
      tripDetailTitle: (i, dt) => `YOLCULUK #${i} · ${dt}`,
      tripTimelineTitle: 'Yolculuk Akışı (Sürüşler ve Şarj Molaları)',
      tripTimelineSub: 'Harita veya şarj eğrisini açmak için herhangi bir adıma tıklayın',
      tripChargeAdded: (k) => `+${k} kWh şarj`,
      // Deep Insights
      loadingInsights: 'Derin analiz verileri hesaplanıyor...',
      insightsTitle: 'Derin Analiz',
      insightsDesc: 'Gerçek sürüş menzili, lastik basınç trendi, eğim verimliliği, nöbetçi/park kaybı ve yazılım tüketimi.',
      periodsInsights: { 30: '30 Gün', 90: '90 Gün', 365: '1 Yıl', 0: 'Tümü' },
      realRangeTitle: 'Gerçek Menzil vs Fabrika Menzili',
      realRangeSub: 'Fabrika referansı yerine son dönemdeki gerçek sürüş ortalamanıza göre hesaplanan menzil',
      realRange100: 'Gerçek %100 Menzil',
      ratedRange100: 'Gösterge %100 Menzil',
      realRangeNow: 'Şu Anki Gerçek Menzil',
      ratedRangeNow: 'Gösterge Menzili',
      realRangeExplain: (km, wh, rated) => `Son <strong>${km} km</strong> sürüş ortalamanız <strong>${wh} Wh/km</strong> (fabrika referansı ${rated} Wh/km). Bu tempoda tam dolu batarya ile gerçek menzil tahmini yukarıdaki gibidir.`,
      realRangeDiffPos: (d) => `Fabrika tahmininden +${d} km daha verimli`,
      realRangeDiffNeg: (d) => `Fabrika tahmininden ${d} km fark`,
      tpmsHistTitle: 'Lastik Basınç (TPMS) Geçmişi (PSI)',
      tpmsHistSub: '4 lastiğin günlük ortalama PSI değişimi ve erken kaçak takibi',
      tpmsOkMsg: '4 lastik basıncı dengeli görünüyor — anormal tekil düşüş tespit edilmedi.',
      tpmsWarnLow: (w, psi) => `Düşük basınç uyarısı: ${w} lastiği ${psi} psi (36 psi altında). Kontrol etmeniz önerilir.`,
      tpmsWarnImbalance: (w, psi, avg, diff) => `Dengesizlik / olası kaçak uyarısı: ${w} (${psi} psi), diğer 3 lastik ortalamasından (${avg} psi) ${diff} psi daha düşük.`,
      tpmsEmpty: 'Bu dönem için lastik basıncı (TPMS) geçmiş kaydı bulunamadı.',
      terrainTitle: 'Eğim ve Yol Profiline Göre Verimlilik',
      terrainSub: 'Düz yol, tırmanış ve iniş sürüşlerinde ortalama enerji tüketimi (Wh/km)',
      terrainLabels: { uphill: 'Yokuş Yukarı', flat: 'Düz Yol', downhill: 'Yokuş Aşağı' },
      terrainMeta: (km, d, spd) => `${km} km · ${d} sürüş · ort. ${spd} km/s`,
      terrainElevMeta: (a, d) => `+${a} m / -${d} m`,
      drainBreakTitle: 'Park, Uyku ve Nöbetçi Modu Kaybı',
      drainBreakSub: '2 saatten uzun park dönemlerinin uyku oranına göre ayrıştırılmış enerji kaybı',
      drainModes: { asleep: 'Derin Uyku', mixed: 'Kısmi Uyanık', awake_sentry: 'Uyanık / Nöbetçi' },
      drainModeHint: {
        asleep: 'Uyku oranı ≥ %80 — minimum bekleme tüketimi',
        mixed: 'Uyku oranı %15–%80 — ara ara uyanma',
        awake_sentry: 'Uyku oranı < %15 — Nöbetçi Modu / aktif bekleme',
      },
      drainPctDay: (p) => `Ort. -%${p} / gün`,
      drainSessionMeta: (s, h, kwh, w) => `${s} park · ${h} sa · ${kwh} kWh · ort. ${w} W`,
      colDrainMode: 'Durum',
      colDrainRate: 'Günlük Kayıp',
      fwEffTitle: 'Yazılım Sürümlerine Göre Tüketim',
      fwEffSub: 'Her Tesla yazılım sürümünde yapılan mesafe ve ortalama tüketim karşılaştırması',
      colFwVer: 'Sürüm',
      colFwDate: 'Kurulum',
      colFwDist: 'Mesafe',
      colFwEff: 'Ort. Tüketim',
      colFwTemp: 'Ort. Sıcaklık',
      colFwDur: 'Kurulum Süresi',
      // Live Drive / Kiosk
      loadingLive: 'Canlı sürüş kokpiti bağlanıyor...',
      liveTitle: 'Canlı Sürüş Kokpiti',
      liveDesc: 'Anlık hız, güç/rejenerasyon, batarya, lastik basıncı ve canlı rota haritası',
      liveFullscreen: 'Tam Ekran (Kiosk)',
      liveExitFullscreen: 'Tam Ekrandan Çık',
      liveMqttOn: 'MQTT Canlı Akış Aktif',
      liveMqttOff: 'Son Veritabanı Konumu',
      liveOngoingBadge: 'Aktif Sürüş Kaydı',
      liveLastDriveBadge: 'Son Sürüş Rotası',
      liveSpeed: 'Anlık Hız',
      livePower: 'Anlık Güç',
      liveRegenLbl: 'Rejenerasyon',
      liveDrawLbl: 'Çekiş',
      liveIdleLbl: 'Boşta',
      liveBatCard: 'Batarya & Gerçek Menzil',
      liveRealEst: (km) => `Gerçek ~${km} km`,
      liveRatedEst: (km) => `Gösterge ${km} km`,
      liveTripCard: 'Aktif / Son Sürüş',
      liveNoTrip: 'Kayıtlı sürüş yok',
      liveEnvTitle: 'Kabin, Dış Hava ve Lastikler (PSI)',
    },
    en: {
      locale: 'en-US',
      pageTitle: 'TeslaMate · Vehicle Dashboard',
      panelSubtitle: 'TeslaMate Panel',
      navOverview: 'Overview',
      navDrives: 'Drives',
      navCharges: 'Charges',
      navBattery: 'Battery Health',
      navStats: 'Analytics',
      navGroupExtended: 'Extended',
      navTrips: 'Trips & Heatmap',
      navInsights: 'Deep Insights',
      navLive: 'Live Drive',
      mnavOverview: 'Overview',
      mnavDrives: 'Drives',
      mnavCharges: 'Charges',
      mnavBattery: 'Battery',
      mnavStats: 'Stats',
      mnavTrips: 'Trips',
      mnavInsights: 'Insights',
      mnavLive: 'Live',
      logout: 'Sign Out',
      refresh: 'Refresh',
      close: 'Close',
      unknownLocation: 'Unknown Location',
      loadingOverview: 'Loading vehicle data...',
      loadingDrives: 'Loading drive history...',
      loadingDriveDetail: 'Preparing route and telemetry...',
      loadingCharges: 'Loading charging history...',
      loadingChargeDetail: 'Preparing charging curve...',
      loadingBattery: 'Calculating battery health...',
      loadingStats: 'Preparing analytics...',
      loadError: 'Error loading data',
      initError: 'Unable to initialize',
      justNow: 'just now',
      minAgo: (n) => `${n}m ago`,
      hrAgo: (n) => `${n}h ago`,
      dayAgo: (n) => `${n}d ago`,
      minUnit: 'min',
      hrUnit: 'h',
      speedUnit: 'km/h',
      states: {
        driving: 'Driving',
        charging: 'Charging',
        online: 'Online',
        asleep: 'Asleep',
        suspended: 'Falling Asleep',
        offline: 'Offline',
        updating: 'Updating',
      },
      unknownState: 'Unknown',
      // Overview
      vehicleSummary: 'Vehicle Summary',
      odometer: 'Odometer',
      outside: 'Outside',
      cabin: 'Cabin',
      locked: 'Locked',
      unlocked: 'Unlocked',
      sentryOn: 'Sentry Active',
      climateOn: 'Climate On',
      pluggedIn: 'Plugged In',
      doorsOpen: 'Door / Trunk Open',
      speed: 'Speed',
      power: 'Power',
      chargePower: 'Charge Power',
      remaining: 'Remaining',
      chargeLimit: (p) => `Charge limit ${p}%`,
      currentBattery: 'Current battery level',
      usablePct: (p) => ` · Usable ${p}%`,
      estRange: 'Estimated range',
      lastLocTpms: 'Last Location & Tire Pressure',
      noLocation: 'No location available',
      altitudeM: (m) => `${m} m elev.`,
      fl: 'Front Left',
      fr: 'Front Right',
      rl: 'Rear Left',
      rr: 'Rear Right',
      kpiTotalDist: 'Total Distance',
      kpiDrivesCount: (d, k) => `${d} drives · ${k} km in last 30d`,
      kpiAvgCons: 'Avg. Consumption',
      kpiPer100: (k) => `~${k} kWh per 100 km`,
      kpiNetCons: 'Net driving efficiency',
      kpiBatHealth: 'Battery Health',
      kpiBatSub: (cap, rng) => `~${cap} kWh · ~${rng} km at 100%`,
      kpiBatNeedMore: 'Not enough charge data yet',
      kpiTotalCharge: 'Total Energy Added',
      kpiChargeSub: (c, eff) => `${c} charges${eff ? ` · ${eff}% efficiency` : ''}`,
      soc7dTitle: '7-Day Battery Level',
      soc7dSub: 'State of charge across drives and charges (%)',
      soc7dEmpty: 'No drives or charges recorded in the last 7 days.',
      recentDrives: 'Recent Drives',
      recentDrivesSub: 'Click any row for route map and charts',
      recentCharges: 'Recent Charges',
      recentChargesSub: 'Click any row for charging curve',
      viewAll: 'View All →',
      noDrives: 'No recorded drives.',
      noCharges: 'No recorded charges.',
      // Drives
      drivesTitle: 'Drives',
      drivesDesc: 'Click any drive to inspect the route map, speed, power, and efficiency charts.',
      searchPlaceholder: 'Search address or area...',
      periods: { 7: '7 Days', 30: '30 Days', 90: '90 Days', 365: '1 Year', 0: 'All' },
      periodsStats: { 90: '90 Days', 365: '1 Year', 0: 'All Time' },
      allTypes: 'All',
      colDate: 'Date',
      colRoute: 'Start → Destination',
      colDist: 'Distance',
      colDur: 'Duration',
      colBat: 'Battery',
      colCons: 'Efficiency',
      drivesEnergySub: (k) => `${k} kWh total drive energy`,
      avgSpeed: 'Average Speed',
      avgSpeedSub: 'Selected period average',
      maxSpeed: 'Top Speed',
      maxSpeedSub: 'Peak speed in period',
      noDrivesMatch: 'No drives found for this period.',
      showAllTime: 'Show All Time',
      loadMoreDrives: 'Load More Drives',
      // Drive Detail
      driveDetailEyebrow: 'DRIVE DETAILS',
      driveNumber: (id, dt) => `DRIVE #${id} · ${dt}`,
      loading: 'Loading...',
      distDur: 'Distance / Duration',
      batUsage: 'Battery Used',
      energyUsed: (k) => `${k} kWh consumed`,
      efficiency: 'Efficiency',
      regenHint: (k) => `+${k} kWh regenerated`,
      speedAvgMax: 'Speed (Avg / Max)',
      maxPowerHint: (p) => `km/h · Peak power ${p} kW`,
      outsideTemp: 'Outside Temp',
      cabinAvg: 'Cabin Avg.',
      ascentDescent: (a, d) => `Ascent <strong>+${a} m</strong> / Descent <strong>-${d} m</strong>`,
      speedPowerTitle: 'Speed & Power',
      legendSpeed: 'Speed (km/h)',
      legendPowerPos: 'Power · Drive (+kW)',
      legendPowerNeg: 'Regen (-kW)',
      hoverChartHint: 'Hover over chart',
      modeBoth: 'All',
      modeSpeed: 'Speed',
      modePower: 'Power',
      socElevTitle: 'Battery & Elevation',
      socElevSub: 'State of charge (%) and elevation profile (m) along the route',
      pinStart: 'Start',
      pinEnd: 'Destination',
      timePrefix: 'Time',
      ttSpeed: (v) => `Speed: ${v} km/h`,
      ttRegen: (v) => `Regen: ${v} kW`,
      ttDrivePower: (v) => `Power (Drive): +${v} kW`,
      ttZeroPower: 'Power: 0 kW',
      ttBattery: (v) => `Battery: ${v}%`,
      ttBatteryRange: (soc, rng) => `Battery: ${soc}%${rng != null ? `  ·  ${rng} km range` : ''}`,
      ttElevation: (v) => `Elevation: ${v} m`,
      driveDetailErr: 'Failed to load drive details',
      // Charges
      chargesTitle: 'Charges',
      chargesDesc: 'AC/DC split, charging efficiency, and session power curves.',
      energyAdded: 'Energy Added',
      chargesDurSub: (c, d) => `${c} sessions · ${d} total time`,
      energyGrid: 'Energy Used (Grid)',
      chargeEffHint: (e) => `${e}% charging efficiency`,
      measuredEnergy: 'Measured energy',
      acdcRatio: 'AC / DC Split',
      totalCost: 'Total Cost',
      avgCostKwh: (c) => `Avg. ${c} / kWh`,
      noCostHint: 'No cost recorded',
      colLoc: 'Location',
      colType: 'Type',
      colEnergy: 'Energy',
      colDurPower: 'Time / Power',
      rangeAdded: (k) => `+${k} km range`,
      effShort: (e) => `${e}% eff.`,
      noChargesMatch: 'No charging sessions found for this period.',
      loadMoreCharges: 'Load More Charges',
      // Charge Detail
      chargeDetailEyebrow: 'CHARGE DETAILS',
      chargeNumber: (id, type, dt) => `CHARGE #${id} · ${type} · ${dt}`,
      addedUsed: 'Added / Used',
      usedHint: (u, eff) => `${u} kWh drawn${eff ? ` (${eff}%)` : ''}`,
      batLevel: 'Battery Level',
      peakAvgPower: 'Peak / Avg Power',
      avgPowerDur: (p, d) => `Avg. ${p} · ${d}`,
      elecValues: 'Electrical',
      chargeCurveTitle: 'Charging Curve (Power & Battery)',
      chargeCurveSub: 'Power delivery (kW) and state of charge (%) over time',
      ttChargePower: (v) => `Power: ${v} kW`,
      ttBatLevel: (v) => `Battery: ${v}%`,
      ttVoltage: (v) => `Voltage: ${v} V`,
      ttCurrent: (v) => `Current: ${v} A`,
      ttOutsideTemp: (v) => `Outside Temp: ${v}°C`,
      chargeDetailErr: 'Failed to load charge details',
      // Battery
      batteryTitle: 'Battery Health',
      batteryDesc: 'Estimated usable capacity, degradation, and full-charge range.',
      lfpBadge: 'LFP Battery',
      nmcBadge: 'NMC / NCA Battery',
      batSummaryText: (h, d, r) => `Your battery retains approximately <strong>${h}%</strong> of its initial recorded capacity (est. <strong>${d}%</strong> degradation). At 100% charge, projected range is <strong>${r} km</strong>.`,
      batSummaryEmpty: 'More charging sessions are needed to estimate battery health.',
      curNewCap: 'Current / New Capacity',
      diffKwh: (d) => `Difference: ${d} kWh`,
      usableCap: 'Usable capacity',
      range100: '100% Range (Now / New)',
      rangeDiff: (r) => `Range difference: -${r} km`,
      storedEnergy: 'Current Stored Energy',
      storedSub: (soc, ref) => `${soc}% SoC · Ref. ${ref} Wh/km`,
      chargeCycles: 'Charge Cycles',
      totalSessions: (c) => `${c} total charging sessions`,
      acdcEnergy: 'AC / DC Charge Energy',
      chargeEfficiency: 'Charging Efficiency',
      loggedKm: (k) => `Logged: ${k} km`,
      capTrendTitle: 'Battery Capacity Over Time & Mileage',
      capTrendSub: 'Estimated usable battery capacity (kWh) per recorded charging session',
      capTrendEmpty: 'Not enough charging data to render capacity trend.',
      ttCapacity: (k, pct) => `Capacity: ${k} kWh${pct ? `  (${pct}% health)` : ''}`,
      // Stats
      statsTitle: 'Analytics',
      statsDesc: 'Monthly distance trends, temperature & speed efficiency, standby drain, and software updates.',
      monthlyTitle: 'Monthly Distance & Charging',
      monthlySub: 'Total kilometers driven and energy charged each month',
      dsDist: 'Distance (km)',
      dsCharge: 'Charged (kWh)',
      ttMonthlyDist: (km, d) => `Distance: ${km} km (${d} drives)`,
      ttMonthlyCharge: (kwh, c) => `Charged: ${kwh} kWh (${c} sessions)`,
      ttAvgCons: (wh) => `Avg. Consumption: ${wh} Wh/km`,
      tempEffTitle: 'Efficiency vs. Temperature',
      tempEffSub: 'How outdoor temperature affects consumption (Wh/km)',
      ttOutsideTitle: (c) => `Outside Temp: ${c}°C`,
      ttConsDetail: (wh, kwh100) => `Consumption: ${wh} Wh/km (${kwh100} kWh/100km)`,
      ttTempMeta: (km, spd) => `Distance: ${km} km  ·  Avg. speed: ${spd} km/h`,
      speedEffTitle: 'Efficiency vs. Speed',
      speedEffSub: 'Energy consumption across average driving speed ranges (Wh/km)',
      ttSpeedRange: (a, b) => `Speed Band: ${a}–${b} km/h`,
      ttSpeedMeta: (km, d) => `${km} km  ·  ${d} drives`,
      stateDistTitle: 'Vehicle State Breakdown',
      stateDistSub: 'Time spent in each vehicle mode',
      noData: 'No data.',
      topLocTitle: 'Most Visited Places',
      topLocSub: 'Most frequent drive destinations',
      visitsCount: (v) => `${v} visits`,
      noLocData: 'No location data.',
      drainTitle: 'Standby Drain (Parked)',
      drainSub: 'Parked sessions over 6 hours showing sleep rate and energy loss',
      colParkPeriod: 'Parked Period',
      colSleepRate: 'Sleep Rate',
      colBatLoss: 'Battery Drop',
      colAvgPow: 'Avg. Power',
      noDrainData: 'No parked sessions longer than 6 hours found.',
      updatesTitle: 'Software Update History',
      updatesSub: 'Tesla firmware versions installed on this vehicle',
      noUpdates: 'No software updates recorded.',
      // Trips, Heatmap & Calendar
      loadingTrips: 'Preparing trips, heatmap, and calendar...',
      tripsTitle: 'Trips & Driving Heatmap',
      tripsDesc: '365-day activity calendar, route density heatmap, and multi-leg trips with charge stops.',
      calTitle: '365-Day Driving Activity Calendar',
      calSub: 'Each tile represents a day; brighter green means more kilometers driven',
      calHoverHint: 'Hover over any day for details',
      calDayReadout: (dt, km, d, kwh) => `${dt}  ·  ${km} km  ·  ${d} drives  ·  ${kwh} kWh`,
      calNoDriveDay: (dt) => `${dt}  ·  No drives`,
      calActiveDays: 'Active Driving Days',
      calActiveSub: (s) => `Longest streak: ${s} days`,
      calStreakNow: (s) => `Current streak: ${s} days`,
      calTotal365: 'Last 365 Days Distance',
      calDrives365: (d) => `${d} logged drives`,
      calHours365: 'Time Behind Wheel',
      calHoursSub: 'Total driving in last year',
      calBusiest: 'Busiest Day',
      calLess: 'Less',
      calMore: 'More',
      calDaysShort: ['Mon', '', 'Wed', '', 'Fri', '', 'Sun'],
      monthsShort: ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
      heatmapTitle: 'Driving Heatmap',
      heatmapSub: 'Spatial density of your most frequently driven routes and areas',
      heatmapSamples: (n) => `${n} GPS samples`,
      heatmapLow: 'Low',
      heatmapHigh: 'High',
      groupedTripsTitle: 'Grouped Road Trips',
      groupedTripsSub: 'Consecutive drives linked by short stops or charging sessions — click to inspect',
      tripLegsBadge: (d) => `${d} legs`,
      tripChgBadge: (c) => `${c} charge stops`,
      tripTotalDur: 'Total Time',
      tripDriveChgDur: (d, c) => c > 0 ? `${d} drive · ${c} charge` : `${d} drive`,
      noTripsData: 'No grouped road trips found in this period.',
      tripDetailEyebrow: 'TRIP DETAILS',
      tripDetailTitle: (i, dt) => `TRIP #${i} · ${dt}`,
      tripTimelineTitle: 'Trip Timeline (Drives & Charge Stops)',
      tripTimelineSub: 'Click any leg to open the full route map or charging curve',
      tripChargeAdded: (k) => `+${k} kWh added`,
      // Deep Insights
      loadingInsights: 'Calculating deep insights...',
      insightsTitle: 'Deep Insights',
      insightsDesc: 'Real-world range estimate, tire pressure trend, terrain efficiency, standby/sentry drain, and firmware efficiency.',
      periodsInsights: { 30: '30 Days', 90: '90 Days', 365: '1 Year', 0: 'All' },
      realRangeTitle: 'Real-World Range vs. Rated Range',
      realRangeSub: 'Projected range calculated from your actual recent consumption rather than factory rating',
      realRange100: 'Real 100% Range',
      ratedRange100: 'Rated 100% Range',
      realRangeNow: 'Real Range Now',
      ratedRangeNow: 'Rated Range Now',
      realRangeExplain: (km, wh, rated) => `Based on your last <strong>${km} km</strong> averaging <strong>${wh} Wh/km</strong> (factory reference ${rated} Wh/km).`,
      realRangeDiffPos: (d) => `+${d} km more efficient than rated`,
      realRangeDiffNeg: (d) => `${d} km vs rated estimate`,
      tpmsHistTitle: 'Tire Pressure (TPMS) Trend (PSI)',
      tpmsHistSub: 'Daily average 4-wheel PSI history with early leak detection',
      tpmsOkMsg: 'All 4 tires look balanced — no abnormal single-wheel pressure drop detected.',
      tpmsWarnLow: (w, psi) => `Low pressure alert: ${w} is at ${psi} psi (below 36 psi). Check tire soon.`,
      tpmsWarnImbalance: (w, psi, avg, diff) => `Pressure imbalance / possible leak: ${w} (${psi} psi) is ${diff} psi below the other 3 tires (${avg} psi).`,
      tpmsEmpty: 'No TPMS tire pressure history recorded for this period.',
      terrainTitle: 'Terrain & Grade Efficiency',
      terrainSub: 'Average energy consumption across flat, uphill, and downhill drives (Wh/km)',
      terrainLabels: { uphill: 'Uphill', flat: 'Flat', downhill: 'Downhill' },
      terrainMeta: (km, d, spd) => `${km} km · ${d} drives · avg ${spd} km/h`,
      terrainElevMeta: (a, d) => `+${a} m / -${d} m`,
      drainBreakTitle: 'Standby, Sleep & Sentry Drain',
      drainBreakSub: 'Parked sessions over 2 hours grouped by sleep rate and active standby draw',
      drainModes: { asleep: 'Deep Sleep', mixed: 'Partially Awake', awake_sentry: 'Awake / Sentry' },
      drainModeHint: {
        asleep: 'Sleep rate ≥ 80% — minimal idle draw',
        mixed: 'Sleep rate 15–80% — periodic wakeups',
        awake_sentry: 'Sleep rate < 15% — Sentry Mode / active standby',
      },
      drainPctDay: (p) => `Avg. -${p}% / day`,
      drainSessionMeta: (s, h, kwh, w) => `${s} parks · ${h} h · ${kwh} kWh · avg ${w} W`,
      colDrainMode: 'Mode',
      colDrainRate: 'Daily Loss',
      fwEffTitle: 'Efficiency by Software Version',
      fwEffSub: 'Distance driven and average consumption per installed Tesla firmware',
      colFwVer: 'Version',
      colFwDate: 'Installed',
      colFwDist: 'Distance',
      colFwEff: 'Avg. Efficiency',
      colFwTemp: 'Avg. Temp',
      colFwDur: 'Install Time',
      // Live Drive / Kiosk
      loadingLive: 'Connecting live drive cockpit...',
      liveTitle: 'Live Drive Cockpit',
      liveDesc: 'Real-time speed, power/regen meter, battery, tire pressure, and live GPS map',
      liveFullscreen: 'Fullscreen (Kiosk)',
      liveExitFullscreen: 'Exit Fullscreen',
      liveMqttOn: 'MQTT Live Stream Active',
      liveMqttOff: 'Last Recorded Position',
      liveOngoingBadge: 'Ongoing Drive',
      liveLastDriveBadge: 'Last Drive Route',
      liveSpeed: 'Speed',
      livePower: 'Live Power',
      liveRegenLbl: 'Regen',
      liveDrawLbl: 'Power',
      liveIdleLbl: 'Idle',
      liveBatCard: 'Battery & Real Range',
      liveRealEst: (km) => `Real ~${km} km`,
      liveRatedEst: (km) => `Rated ${km} km`,
      liveTripCard: 'Current / Last Drive',
      liveNoTrip: 'No recorded drive',
      liveEnvTitle: 'Climate & Tire Pressure (PSI)',
    },
  };

  function detectInitialLang() {
    const saved = localStorage.getItem('tm_lang');
    if (saved === 'tr' || saved === 'en') return saved;
    return (navigator.language || '').toLowerCase().startsWith('tr') ? 'tr' : 'en';
  }

  const state = {
    lang: detectInitialLang(),
    bootstrap: null,
    carId: null,
    tab: 'overview',
    drivesDays: 30,
    drivesQuery: '',
    drivesOffset: 0,
    drivesItems: [],
    chargesDays: 90,
    chargesType: 'all',
    chargesOffset: 0,
    chargesItems: [],
    statsDays: 365,
    tripsDays: 365,
    insightsDays: 90,
    liveCtx: null,
    charts: [],
    maps: [],
    drawerCharts: [],
    drawerMaps: [],
    sse: null,
  };

  const t = () => I18N[state.lang];

  function fmtInt(v) {
    return v == null || isNaN(v) ? '—' : new Intl.NumberFormat(t().locale, { maximumFractionDigits: 0 }).format(v);
  }
  function fmt1(v) {
    return v == null || isNaN(v) ? '—' : new Intl.NumberFormat(t().locale, { minimumFractionDigits: 1, maximumFractionDigits: 1 }).format(v);
  }
  function fmt2(v) {
    return v == null || isNaN(v) ? '—' : new Intl.NumberFormat(t().locale, { minimumFractionDigits: 2, maximumFractionDigits: 2 }).format(v);
  }
  const BAR_TO_PSI = 14.5037738;
  function fmtPsi(v) {
    if (v == null || isNaN(v)) return '—';
    const psi = v > 10 ? v : v * BAR_TO_PSI;
    return `${fmt1(psi)} psi`;
  }
  function fmtDate(iso) {
    if (!iso) return '—';
    return new Date(iso).toLocaleDateString(t().locale, { day: '2-digit', month: '2-digit', year: 'numeric' });
  }
  function fmtTime(iso) {
    if (!iso) return '';
    return new Date(iso).toLocaleTimeString(t().locale, { hour: '2-digit', minute: '2-digit', hour12: false });
  }
  function fmtDateTime(iso) {
    return !iso ? '—' : `${fmtDate(iso)} ${fmtTime(iso)}`;
  }
  function fmtDuration(mins) {
    if (mins == null || isNaN(mins)) return '—';
    const m = Math.round(mins);
    const ui = t();
    if (m < 60) return `${m} ${ui.minUnit}`;
    const h = Math.floor(m / 60);
    const r = m % 60;
    return r ? `${h} ${ui.hrUnit} ${r} ${ui.minUnit}` : `${h} ${ui.hrUnit}`;
  }
  function fmtRelative(iso) {
    if (!iso) return '';
    const ui = t();
    const secs = Math.max(0, Math.floor((Date.now() - new Date(iso).getTime()) / 1000));
    if (secs < 60) return ui.justNow;
    if (secs < 3600) return ui.minAgo(Math.floor(secs / 60));
    if (secs < 86400) return ui.hrAgo(Math.floor(secs / 3600));
    return ui.dayAgo(Math.floor(secs / 86400));
  }
  function fmtLoc(s) {
    return s && s.trim() ? s : t().unknownLocation;
  }
  function stateLabel(s) {
    return t().states[s] || s || t().unknownState;
  }
  function batColor(soc) {
    if (soc == null) return '#52525B';
    if (soc <= 20) return '#EF4444';
    if (soc <= 35) return '#F59E0B';
    return '#10B981';
  }
  function esc(str) {
    return String(str ?? '')
      .replace(/&/g, '&amp;')
      .replace(/</g, '&lt;')
      .replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;');
  }

  function applyStaticI18n() {
    const ui = t();
    document.documentElement.lang = state.lang;
    document.title = ui.pageTitle;
    document.querySelectorAll('[data-i18n]').forEach((el) => {
      const key = el.dataset.i18n;
      if (typeof ui[key] === 'string') el.textContent = ui[key];
    });
    const rBtn = document.getElementById('refreshBtn');
    if (rBtn) rBtn.title = ui.refresh;
    const lmBtn = document.getElementById('logoutBtnMobile');
    if (lmBtn) lmBtn.title = ui.logout;
    const dcBtn = document.getElementById('drawerClose');
    if (dcBtn) dcBtn.title = ui.close;
    document.querySelectorAll('#langSwitch .lang-btn').forEach((b) => {
      b.classList.toggle('active', b.dataset.lang === state.lang);
    });
  }

  async function api(url) {
    const res = await fetch(url, { credentials: 'same-origin' });
    if (res.status === 401) {
      window.location.href = '/login';
      throw new Error('Unauthorized');
    }
    if (!res.ok) {
      const txt = await res.text();
      throw new Error(txt || `HTTP ${res.status}`);
    }
    return res.json();
  }

  function destroyMainVisuals() {
    state.charts.forEach((c) => { try { c.destroy(); } catch {} });
    state.charts = [];
    state.maps.forEach((m) => { try { m.remove(); } catch {} });
    state.maps = [];
    state.liveCtx = null;
  }
  function destroyDrawerVisuals() {
    state.drawerCharts.forEach((c) => { try { c.destroy(); } catch {} });
    state.drawerCharts = [];
    state.drawerMaps.forEach((m) => { try { m.remove(); } catch {} });
    state.drawerMaps = [];
  }

  // Global Chart.js Crosshair + Zero-Line Plugin & Fluid OLED Defaults
  if (window.Chart) {
    const crosshairPlugin = {
      id: 'tmCrosshair',
      afterDatasetsDraw(chart) {
        const { ctx, chartArea } = chart;
        if (!chartArea) return;

        const zeroAxisId = chart.options?.plugins?.tmCrosshair?.zeroLineAxis;
        if (zeroAxisId && chart.scales[zeroAxisId]) {
          const y0 = chart.scales[zeroAxisId].getPixelForValue(0);
          if (y0 >= chartArea.top && y0 <= chartArea.bottom) {
            ctx.save();
            ctx.beginPath();
            ctx.setLineDash([4, 4]);
            ctx.lineWidth = 1;
            ctx.strokeStyle = 'rgba(255, 255, 255, 0.22)';
            ctx.moveTo(chartArea.left, y0);
            ctx.lineTo(chartArea.right, y0);
            ctx.stroke();
            ctx.restore();
          }
        }

        const active = chart.tooltip?.getActiveElements?.() || [];
        if (active.length > 0) {
          const x = active[0].element.x;
          if (x >= chartArea.left && x <= chartArea.right) {
            ctx.save();
            ctx.beginPath();
            ctx.setLineDash([3, 3]);
            ctx.lineWidth = 1;
            ctx.strokeStyle = 'rgba(255, 255, 255, 0.28)';
            ctx.moveTo(x, chartArea.top);
            ctx.lineTo(x, chartArea.bottom);
            ctx.stroke();
            ctx.restore();
          }
        }
      },
    };
    Chart.register(crosshairPlugin);

    Chart.defaults.color = '#8A8F98';
    Chart.defaults.borderColor = 'rgba(255,255,255,0.06)';
    Chart.defaults.font.family = '-apple-system, BlinkMacSystemFont, "SF Pro Display", Inter, sans-serif';
    Chart.defaults.interaction = { mode: 'index', intersect: false, axis: 'x' };
    Chart.defaults.hover = { mode: 'index', intersect: false, axis: 'x' };
    Chart.defaults.elements.point.radius = 0;
    Chart.defaults.elements.point.hoverRadius = 6;
    Chart.defaults.elements.point.hitRadius = 24;
    Chart.defaults.elements.point.hoverBorderWidth = 2.5;
    Chart.defaults.elements.point.hoverBorderColor = '#000000';
    Chart.defaults.plugins.tooltip.enabled = true;
    Chart.defaults.plugins.tooltip.mode = 'index';
    Chart.defaults.plugins.tooltip.intersect = false;
    Chart.defaults.plugins.tooltip.backgroundColor = 'rgba(9, 9, 11, 0.96)';
    Chart.defaults.plugins.tooltip.borderColor = 'rgba(255,255,255,0.20)';
    Chart.defaults.plugins.tooltip.borderWidth = 1;
    Chart.defaults.plugins.tooltip.titleColor = '#FAFAFA';
    Chart.defaults.plugins.tooltip.titleFont = { size: 12.5, weight: '600' };
    Chart.defaults.plugins.tooltip.titleMarginBottom = 8;
    Chart.defaults.plugins.tooltip.bodyColor = '#E4E4E7';
    Chart.defaults.plugins.tooltip.bodyFont = { size: 12.5 };
    Chart.defaults.plugins.tooltip.bodySpacing = 6;
    Chart.defaults.plugins.tooltip.padding = 12;
    Chart.defaults.plugins.tooltip.boxPadding = 6;
    Chart.defaults.plugins.tooltip.cornerRadius = 12;
    Chart.defaults.plugins.tooltip.usePointStyle = true;
    Chart.defaults.plugins.tooltip.animation = { duration: 70 };
  }

  function bucketDrivePoints(points, maxBuckets = 115) {
    if (points.length <= maxBuckets) return points;
    const out = [];
    const bucketSize = points.length / maxBuckets;
    for (let i = 0; i < maxBuckets; i++) {
      const start = Math.floor(i * bucketSize);
      const end = Math.min(points.length, Math.max(start + 1, Math.floor((i + 1) * bucketSize)));
      const slice = points.slice(start, end);
      const mid = slice[Math.floor(slice.length / 2)];
      const avgOf = (fn) => {
        const vals = slice.map(fn).filter((v) => v != null && !isNaN(v));
        return vals.length ? Math.round(vals.reduce((a, b) => a + b, 0) / vals.length) : null;
      };
      out.push({
        t: mid.t,
        lat: mid.lat,
        lng: mid.lng,
        speed: avgOf((p) => p.speed),
        power: avgOf((p) => p.power),
        soc: mid.soc,
        elevation: avgOf((p) => p.elevation),
      });
    }
    return out;
  }

  function createDarkMap(elId, center, zoom = 14) {
    const el = document.getElementById(elId);
    if (!el || !window.L) return null;
    const map = window.L.map(el, { zoomControl: true, attributionControl: true }).setView(center, zoom);
    window.L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
      maxZoom: 19,
      attribution: '&copy; OpenStreetMap',
    }).addTo(map);
    return map;
  }

  function renderCarSwitcher() {
    const el = document.getElementById('carSwitcher');
    if (!state.bootstrap) return;
    el.innerHTML = state.bootstrap.cars
      .map((c) => {
        const active = c.id === state.carId ? 'active' : '';
        const soc = c.battery_level != null ? `${c.battery_level}%` : '';
        return `
          <button class="car-pill ${active}" data-car-id="${c.id}">
            <span class="status-dot ${esc(c.state)}"></span>
            <span>${esc(c.name)}</span>
            <span class="pill-soc">${soc}</span>
          </button>
        `;
      })
      .join('');

    el.querySelectorAll('.car-pill').forEach((btn) => {
      btn.addEventListener('click', () => {
        const id = Number(btn.dataset.carId);
        if (id !== state.carId) {
          state.carId = id;
          localStorage.setItem('tm_car_id', String(id));
          renderCarSwitcher();
          loadCurrentTab();
        }
      });
    });
  }

  function currentCar() {
    return state.bootstrap?.cars.find((c) => c.id === state.carId) || state.bootstrap?.cars[0];
  }

  // ==================== TAB 1: OVERVIEW ====================
  async function renderOverview() {
    const ui = t();
    const content = document.getElementById('mainContent');
    content.innerHTML = `<div class="loading-state">${esc(ui.loadingOverview)}</div>`;
    const data = await api(`/api/overview?car_id=${state.carId}`);
    const car = currentCar();
    const lv = data.live;
    const k = data.kpis;
    const soc = lv.battery_level ?? 0;

    const modelText = [
      car?.model ? `Model ${car.model}` : null,
      car?.trim_badging || null,
      car?.exterior_color || null,
      lv.firmware ? `v${lv.firmware}` : null,
    ].filter(Boolean).join(' · ');

    const chips = [];
    if (lv.odometer_km != null) chips.push(`<span class="chip">${esc(ui.odometer)} <strong>${fmtInt(lv.odometer_km)} km</strong></span>`);
    if (lv.outside_temp != null) chips.push(`<span class="chip">${esc(ui.outside)} <strong>${fmt1(lv.outside_temp)}°C</strong></span>`);
    if (lv.inside_temp != null) chips.push(`<span class="chip">${esc(ui.cabin)} <strong>${fmt1(lv.inside_temp)}°C</strong></span>`);
    if (lv.locked != null) chips.push(`<span class="chip ${lv.locked ? 'good' : 'warn'}">${esc(lv.locked ? ui.locked : ui.unlocked)}</span>`);
    if (lv.sentry_mode) chips.push(`<span class="chip info">${esc(ui.sentryOn)}</span>`);
    if (lv.is_climate_on) chips.push(`<span class="chip info">${esc(ui.climateOn)}</span>`);
    if (lv.plugged_in) chips.push(`<span class="chip good">${esc(ui.pluggedIn)}</span>`);
    if (lv.doors_open || lv.trunk_open || lv.frunk_open) chips.push(`<span class="chip warn">${esc(ui.doorsOpen)}</span>`);
    if (lv.state === 'driving' && lv.speed_kmh != null) {
      chips.push(`<span class="chip info">${esc(ui.speed)} <strong>${lv.speed_kmh} ${ui.speedUnit}</strong> · ${esc(ui.power)} <strong>${lv.power_kw ?? 0} kW</strong></span>`);
    }
    if (lv.state === 'charging' && lv.charger_power_kw != null) {
      chips.push(`<span class="chip good">${esc(ui.chargePower)} <strong>${lv.charger_power_kw} kW</strong>${lv.time_to_full_charge ? ` · ${esc(ui.remaining)} ${fmt1(lv.time_to_full_charge)} ${ui.hrUnit}` : ''}</span>`);
    }

    const limitPct = lv.charge_limit_soc != null ? Math.min(100, Math.max(0, lv.charge_limit_soc)) : null;

    content.innerHTML = `
      <div class="grid-hero">
        <div class="hero-card">
          <div class="hero-top">
            <div>
              <div class="hero-car-name">${esc(car?.name || 'Tesla')}</div>
              <div class="hero-car-meta">${esc(modelText || ui.vehicleSummary)}</div>
            </div>
            <div class="state-badge ${esc(lv.state)}" id="heroStateBadge">
              <span class="status-dot ${esc(lv.state)}"></span>
              <span>${esc(stateLabel(lv.state))}</span>
              ${lv.since ? `<span style="opacity:.65;font-weight:400">· ${esc(fmtRelative(lv.since))}</span>` : ''}
            </div>
          </div>

          <div>
            <div class="battery-hero">
              <div>
                <div class="soc-big num" id="heroSoc">${lv.battery_level != null ? lv.battery_level : '—'}<span class="soc-unit">%</span></div>
                <div class="kpi-hint" style="margin-top:6px">
                  ${limitPct != null ? esc(ui.chargeLimit(limitPct)) : esc(ui.currentBattery)}
                  ${lv.usable_battery_level != null && lv.usable_battery_level !== lv.battery_level ? esc(ui.usablePct(lv.usable_battery_level)) : ''}
                </div>
              </div>
              <div class="range-big">
                <div class="range-val num" id="heroRange">${lv.range_km != null ? `${fmtInt(lv.range_km)} km` : '—'}</div>
                <div class="range-lbl">${esc(ui.estRange)}</div>
              </div>
            </div>
            <div class="bat-bar-track" style="margin-top:14px">
              <div class="bat-bar-fill" id="heroBatBar" style="width:${soc}%;background:${batColor(lv.battery_level)}"></div>
              ${limitPct != null ? `<div class="bat-limit-mark" style="left:${limitPct}%"></div>` : ''}
            </div>
          </div>

          <div class="chips-row" id="heroChips">${chips.join('')}</div>
        </div>

        <div class="card" style="display:flex;flex-direction:column;justify-content:space-between">
          <div class="card-header" style="margin-bottom:10px">
            <div>
              <div class="card-title">${esc(ui.lastLocTpms)}</div>
              <div class="card-sub">${esc(lv.location_name || (lv.latitude ? `${lv.latitude.toFixed(4)}, ${lv.longitude.toFixed(4)}` : ui.noLocation))}</div>
            </div>
            ${lv.elevation != null ? `<span class="chip">${esc(ui.altitudeM(fmtInt(lv.elevation)))}</span>` : ''}
          </div>
          <div class="map-box" id="overviewMap" style="height:175px"></div>
          <div class="tpms-grid">
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.fl)}</span><span class="tpms-val" id="tpmsFl">${fmtPsi(lv.tpms_fl)}</span></div>
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.fr)}</span><span class="tpms-val" id="tpmsFr">${fmtPsi(lv.tpms_fr)}</span></div>
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.rl)}</span><span class="tpms-val" id="tpmsRl">${fmtPsi(lv.tpms_rl)}</span></div>
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.rr)}</span><span class="tpms-val" id="tpmsRr">${fmtPsi(lv.tpms_rr)}</span></div>
          </div>
        </div>
      </div>

      <div class="grid-4" style="margin-bottom:16px">
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiTotalDist)}</div>
          <div class="kpi-value">${fmtInt(k.total_distance_km)} km</div>
          <div class="kpi-hint">${esc(ui.kpiDrivesCount(fmtInt(k.total_drives), fmtInt(k.last_30d_km)))}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiAvgCons)}</div>
          <div class="kpi-value">${k.avg_consumption_wh_km != null ? `${fmtInt(k.avg_consumption_wh_km)} Wh/km` : '—'}</div>
          <div class="kpi-hint">${k.avg_consumption_wh_km != null ? esc(ui.kpiPer100(fmt1(k.avg_consumption_wh_km / 10))) : esc(ui.kpiNetCons)}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiBatHealth)}</div>
          <div class="kpi-value" style="color:${k.battery_health_pct >= 90 ? 'var(--green)' : 'var(--amber)'}">${k.battery_health_pct != null ? `${fmt1(k.battery_health_pct)}%` : '—'}</div>
          <div class="kpi-hint">${k.estimated_capacity_kwh != null ? esc(ui.kpiBatSub(fmt1(k.estimated_capacity_kwh), fmtInt(k.full_range_km))) : esc(ui.kpiBatNeedMore)}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiTotalCharge)}</div>
          <div class="kpi-value">${fmtInt(k.total_energy_added_kwh)} kWh</div>
          <div class="kpi-hint">${esc(ui.kpiChargeSub(fmtInt(k.total_charges), k.charging_efficiency_pct != null ? fmt1(k.charging_efficiency_pct) : null))}</div>
        </div>
      </div>

      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.soc7dTitle)}</div>
            <div class="card-sub">${esc(ui.soc7dSub)}</div>
          </div>
        </div>
        ${data.soc_history_7d.length > 0
          ? '<div class="chart-wrap sm"><canvas id="soc7dChart"></canvas></div>'
          : `<div class="empty-state" style="padding:28px 16px">${esc(ui.soc7dEmpty)}</div>`}
      </div>

      <div class="grid-2">
        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.recentDrives)}</div>
              <div class="card-sub">${esc(ui.recentDrivesSub)}</div>
            </div>
            <button class="link-btn" id="gotoDrivesBtn">${esc(ui.viewAll)}</button>
          </div>
          <div class="data-list" id="recentDrivesList"></div>
        </div>

        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.recentCharges)}</div>
              <div class="card-sub">${esc(ui.recentChargesSub)}</div>
            </div>
            <button class="link-btn" id="gotoChargesBtn">${esc(ui.viewAll)}</button>
          </div>
          <div class="data-list" id="recentChargesList"></div>
        </div>
      </div>
    `;

    if (lv.latitude != null && lv.longitude != null) {
      const map = createDarkMap('overviewMap', [lv.latitude, lv.longitude], 14);
      if (map) {
        window.L.circleMarker([lv.latitude, lv.longitude], {
          radius: 8, color: '#FFFFFF', weight: 2.5,
          fillColor: lv.state === 'driving' ? '#38BDF8' : '#10B981', fillOpacity: 1,
        }).addTo(map);
        state.maps.push(map);
      }
    }

    if (data.soc_history_7d.length > 0 && window.Chart) {
      const ctx = document.getElementById('soc7dChart').getContext('2d');
      const grad = ctx.createLinearGradient(0, 0, 0, 200);
      grad.addColorStop(0, 'rgba(16, 185, 129, 0.28)');
      grad.addColorStop(1, 'rgba(16, 185, 129, 0.0)');
      state.charts.push(
        new Chart(ctx, {
          type: 'line',
          data: {
            labels: data.soc_history_7d.map((p) => `${fmtDate(p.t).slice(0, 5)} ${fmtTime(p.t)}`),
            datasets: [{
              label: ui.colBat,
              data: data.soc_history_7d.map((p) => p.soc),
              borderColor: '#10B981',
              backgroundColor: grad,
              fill: true,
              tension: 0.28,
              pointRadius: 2.5,
              pointBackgroundColor: '#10B981',
              pointHoverRadius: 6,
              borderWidth: 2,
            }],
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            interaction: { mode: 'index', intersect: false, axis: 'x' },
            plugins: {
              legend: { display: false },
              tooltip: {
                callbacks: {
                  title: (items) => fmtDateTime(data.soc_history_7d[items[0].dataIndex].t),
                  label: (item) => {
                    const p = data.soc_history_7d[item.dataIndex];
                    return ui.ttBatteryRange(p.soc, p.range_km != null ? fmtInt(p.range_km) : null);
                  },
                },
              },
            },
            scales: {
              y: { min: 0, max: 100, ticks: { callback: (v) => `${v}%` } },
              x: { ticks: { maxTicksLimit: 8 }, grid: { display: false } },
            },
          },
        })
      );
    }

    const rdEl = document.getElementById('recentDrivesList');
    rdEl.innerHTML = data.recent_drives.length
      ? data.recent_drives.map((d) => `
          <div class="row-item" style="grid-template-columns:1fr auto" data-drive-id="${d.id}">
            <div class="route-cell">
              <div class="route-line">${esc(fmtLoc(d.start_address))} → ${esc(fmtLoc(d.end_address))}</div>
              <div class="route-sub">${fmtDateTime(d.start_date)} · ${fmtDuration(d.duration_min)}${d.consumption_wh_km != null ? ` · ${fmtInt(d.consumption_wh_km)} Wh/km` : ''}</div>
            </div>
            <div class="cell-right">
              <div class="cell-strong">${fmt1(d.distance_km)} km</div>
              <div class="cell-muted">${d.start_battery != null ? `${d.start_battery}% → ${d.end_battery}%` : ''}</div>
            </div>
          </div>
        `).join('')
      : `<div class="empty-state">${esc(ui.noDrives)}</div>`;

    rdEl.querySelectorAll('[data-drive-id]').forEach((row) =>
      row.addEventListener('click', () => openDriveDetail(Number(row.dataset.driveId)))
    );

    const rcEl = document.getElementById('recentChargesList');
    rcEl.innerHTML = data.recent_charges.length
      ? data.recent_charges.map((c) => `
          <div class="row-item" style="grid-template-columns:1fr auto" data-charge-id="${c.id}">
            <div class="route-cell">
              <div class="route-line">
                <span class="badge ${c.charge_type === 'DC' ? 'badge-dc' : 'badge-ac'}" style="margin-right:6px">${esc(c.charge_type)}</span>
                ${esc(fmtLoc(c.location))}
              </div>
              <div class="route-sub">${fmtDateTime(c.start_date)} · ${fmtDuration(c.duration_min)}${c.avg_power_kw != null ? ` · ${fmt1(c.avg_power_kw)} kW` : ''}</div>
            </div>
            <div class="cell-right">
              <div class="cell-strong" style="color:var(--green)">+${fmt1(c.energy_added_kwh)} kWh</div>
              <div class="cell-muted">${c.start_battery != null ? `${c.start_battery}% → ${c.end_battery}%` : ''}</div>
            </div>
          </div>
        `).join('')
      : `<div class="empty-state">${esc(ui.noCharges)}</div>`;

    rcEl.querySelectorAll('[data-charge-id]').forEach((row) =>
      row.addEventListener('click', () => openChargeDetail(Number(row.dataset.chargeId)))
    );

    document.getElementById('gotoDrivesBtn')?.addEventListener('click', () => switchTab('drives'));
    document.getElementById('gotoChargesBtn')?.addEventListener('click', () => switchTab('charges'));
  }

  // ==================== TAB 2: DRIVES ====================
  async function renderDrives(append = false) {
    const ui = t();
    const content = document.getElementById('mainContent');
    if (!append) {
      state.drivesOffset = 0;
      state.drivesItems = [];
      content.innerHTML = `<div class="loading-state">${esc(ui.loadingDrives)}</div>`;
    }

    const params = new URLSearchParams({
      car_id: String(state.carId),
      limit: '50',
      offset: String(state.drivesOffset),
    });
    if (state.drivesDays > 0) params.set('days', String(state.drivesDays));
    if (state.drivesQuery.trim()) params.set('q', state.drivesQuery.trim());

    const data = await api(`/api/drives?${params.toString()}`);
    state.drivesItems = append ? state.drivesItems.concat(data.drives) : data.drives;
    const s = data.summary;

    const periodKeys = [7, 30, 90, 365, 0];

    content.innerHTML = `
      <div class="page-head">
        <div>
          <h1 class="page-title">${esc(ui.drivesTitle)}</h1>
          <p class="page-desc">${esc(ui.drivesDesc)}</p>
        </div>
        <div class="filter-bar">
          <div class="seg-group" id="drivesPeriod">
            ${periodKeys.map((d) => `<button class="seg-btn ${state.drivesDays === d ? 'active' : ''}" data-days="${d}">${esc(ui.periods[d])}</button>`).join('')}
          </div>
          <input class="search-input" id="drivesSearch" type="search" placeholder="${esc(ui.searchPlaceholder)}" value="${esc(state.drivesQuery)}">
        </div>
      </div>

      <div class="grid-4" style="margin-bottom:18px">
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiTotalDist)}</div>
          <div class="kpi-value">${fmt1(s.total_km)} km</div>
          <div class="kpi-hint">${fmtInt(s.count)} ${state.lang === 'tr' ? 'sürüş' : 'drives'} · ${fmtDuration(s.total_min)}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiAvgCons)}</div>
          <div class="kpi-value">${s.avg_wh_per_km != null ? `${fmtInt(s.avg_wh_per_km)} Wh/km` : '—'}</div>
          <div class="kpi-hint">${esc(ui.drivesEnergySub(fmt1(s.energy_kwh)))}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.avgSpeed)}</div>
          <div class="kpi-value">${s.avg_speed_kmh != null ? `${fmtInt(s.avg_speed_kmh)} ${ui.speedUnit}` : '—'}</div>
          <div class="kpi-hint">${esc(ui.avgSpeedSub)}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.maxSpeed)}</div>
          <div class="kpi-value">${s.max_speed_kmh != null ? `${s.max_speed_kmh} ${ui.speedUnit}` : '—'}</div>
          <div class="kpi-hint">${esc(ui.maxSpeedSub)}</div>
        </div>
      </div>

      <div class="card">
        <div class="list-head drive-row">
          <div>${esc(ui.colDate)}</div>
          <div>${esc(ui.colRoute)}</div>
          <div class="cell-right">${esc(ui.colDist)}</div>
          <div class="cell-right">${esc(ui.colDur)}</div>
          <div class="cell-right">${esc(ui.colBat)}</div>
          <div class="cell-right">${esc(ui.colCons)}</div>
        </div>
        <div class="data-list" id="drivesList">
          ${state.drivesItems.length ? state.drivesItems.map((d) => `
            <div class="row-item drive-row" data-drive-id="${d.id}">
              <div>
                <div class="date-main">${fmtDate(d.start_date)}</div>
                <div class="date-sub">${fmtTime(d.start_date)}</div>
              </div>
              <div class="route-cell">
                <div class="route-line">${esc(fmtLoc(d.start_address))}</div>
                <div class="route-sub">→ ${esc(fmtLoc(d.end_address))}</div>
              </div>
              <div class="cell-right">
                <div class="cell-strong">${fmt1(d.distance_km)} km</div>
                <div class="cell-muted">${d.max_speed_kmh != null ? `max ${d.max_speed_kmh}` : ''}</div>
              </div>
              <div class="cell-right">
                <div class="cell-strong">${fmtDuration(d.duration_min)}</div>
                <div class="cell-muted">${d.outside_temp != null ? `${fmt1(d.outside_temp)}°C` : ''}</div>
              </div>
              <div class="cell-right">
                <div class="soc-delta">${d.start_battery != null ? `${d.start_battery}%` : '—'} <span class="soc-arrow">→</span> ${d.end_battery != null ? `${d.end_battery}%` : '—'}</div>
                <div class="cell-muted">${d.start_battery != null && d.end_battery != null ? `${d.end_battery - d.start_battery}%` : ''}</div>
              </div>
              <div class="cell-right">
                <div class="cell-strong">${d.consumption_wh_km != null ? `${fmtInt(d.consumption_wh_km)} Wh` : '—'}</div>
                <div class="cell-muted">${d.energy_kwh != null ? `${fmt1(d.energy_kwh)} kWh` : ''}</div>
              </div>
            </div>
          `).join('') : `<div class="empty-state">${esc(ui.noDrivesMatch)}${state.drivesDays > 0 ? `<br><button class="load-more-btn" id="showAllDrivesBtn" style="max-width:240px;margin:14px auto 0">${esc(ui.showAllTime)}</button>` : ''}</div>`}
        </div>
        ${data.drives.length >= 50 ? `<button class="load-more-btn" id="loadMoreDrives">${esc(ui.loadMoreDrives)}</button>` : ''}
      </div>
    `;

    document.querySelectorAll('#drivesPeriod .seg-btn').forEach((b) => {
      b.addEventListener('click', () => {
        state.drivesDays = Number(b.dataset.days);
        renderDrives(false);
      });
    });

    document.getElementById('showAllDrivesBtn')?.addEventListener('click', () => {
      state.drivesDays = 0;
      state.drivesQuery = '';
      renderDrives(false);
    });

    let searchTimer;
    const searchEl = document.getElementById('drivesSearch');
    if (searchEl && state.drivesQuery) {
      searchEl.focus();
      searchEl.setSelectionRange(searchEl.value.length, searchEl.value.length);
    }
    searchEl?.addEventListener('input', (e) => {
      clearTimeout(searchTimer);
      searchTimer = setTimeout(() => {
        state.drivesQuery = e.target.value;
        renderDrives(false);
      }, 360);
    });

    document.querySelectorAll('#drivesList [data-drive-id]').forEach((row) =>
      row.addEventListener('click', () => openDriveDetail(Number(row.dataset.driveId)))
    );

    document.getElementById('loadMoreDrives')?.addEventListener('click', () => {
      state.drivesOffset += 50;
      renderDrives(true);
    });
  }

  // ==================== DRIVE DETAIL MODAL ====================
  async function openDriveDetail(driveId) {
    const ui = t();
    openDrawer(ui.driveDetailEyebrow, ui.loading);
    const body = document.getElementById('drawerBody');
    body.innerHTML = `<div class="loading-state">${esc(ui.loadingDriveDetail)}</div>`;

    try {
      const data = await api(`/api/drives/${driveId}`);
      const d = data.drive;
      document.getElementById('drawerEyebrow').textContent = ui.driveNumber(d.id, fmtDateTime(d.start_date));
      document.getElementById('drawerTitle').textContent = `${fmtLoc(d.start_address)} → ${fmtLoc(d.end_address)}`;

      body.innerHTML = `
        <div class="modal-hero-grid">
          <div class="map-box" id="driveDetailMap" style="height:100%;min-height:310px"></div>

          <div class="stack" style="gap:12px;justify-content:space-between">
            <div class="modal-kpi-2x2">
              <div class="kpi-card">
                <div class="kpi-label">${esc(ui.distDur)}</div>
                <div class="kpi-value" style="font-size:21px">${fmt1(d.distance_km)} km</div>
                <div class="kpi-hint">${fmtDuration(d.duration_min)}</div>
              </div>
              <div class="kpi-card">
                <div class="kpi-label">${esc(ui.batUsage)}</div>
                <div class="kpi-value" style="font-size:21px">${d.start_battery != null ? `${d.start_battery}% → ${d.end_battery}%` : '—'}</div>
                <div class="kpi-hint">${d.energy_kwh != null ? esc(ui.energyUsed(fmt2(d.energy_kwh))) : ''}</div>
              </div>
              <div class="kpi-card">
                <div class="kpi-label">${esc(ui.efficiency)}</div>
                <div class="kpi-value" style="font-size:21px">${d.consumption_wh_km != null ? `${fmtInt(d.consumption_wh_km)} Wh/km` : '—'}</div>
                <div class="kpi-hint">${data.regen_kwh != null ? esc(ui.regenHint(fmt2(data.regen_kwh))) : esc(ui.kpiNetCons)}</div>
              </div>
              <div class="kpi-card">
                <div class="kpi-label">${esc(ui.speedAvgMax)}</div>
                <div class="kpi-value" style="font-size:21px">${d.avg_speed_kmh != null ? fmtInt(d.avg_speed_kmh) : '—'} / ${d.max_speed_kmh ?? '—'}</div>
                <div class="kpi-hint">${esc(ui.maxPowerHint(d.max_power_kw ?? '—'))}</div>
              </div>
            </div>

            <div class="chips-row">
              ${data.start_km != null ? `<span class="chip">${esc(ui.odometer)} <strong>${fmtInt(data.start_km)} → ${fmtInt(data.end_km)} km</strong></span>` : ''}
              ${d.outside_temp != null ? `<span class="chip">${esc(ui.outsideTemp)} <strong>${fmt1(d.outside_temp)}°C</strong></span>` : ''}
              ${data.inside_temp_avg != null ? `<span class="chip">${esc(ui.cabinAvg)} <strong>${fmt1(data.inside_temp_avg)}°C</strong></span>` : ''}
              ${d.ascent_m != null ? `<span class="chip">${ui.ascentDescent(d.ascent_m, d.descent_m ?? 0)}</span>` : ''}
            </div>
          </div>
        </div>

        <div class="card">
          <div class="card-header" style="flex-wrap:wrap;gap:10px">
            <div>
              <div class="card-title">${esc(ui.speedPowerTitle)}</div>
              <div class="chart-legend-row" style="margin-top:5px">
                <span class="legend-key"><span class="legend-line" style="background:#38BDF8"></span>${esc(ui.legendSpeed)}</span>
                <span class="legend-key"><span class="legend-swatch" style="background:rgba(245,158,11,0.75)"></span>${esc(ui.legendPowerPos)}</span>
                <span class="legend-key"><span class="legend-swatch" style="background:rgba(16,185,129,0.8)"></span>${esc(ui.legendPowerNeg)}</span>
              </div>
            </div>
            <div style="display:flex;align-items:center;gap:8px;flex-wrap:wrap">
              <div class="live-readout" id="driveHoverReadout">${esc(ui.hoverChartHint)}</div>
              <div class="seg-group" id="spModeToggle">
                <button class="seg-btn active" data-sp="both">${esc(ui.modeBoth)}</button>
                <button class="seg-btn" data-sp="speed">${esc(ui.modeSpeed)}</button>
                <button class="seg-btn" data-sp="power">${esc(ui.modePower)}</button>
              </div>
            </div>
          </div>
          <div class="chart-wrap xl"><canvas id="driveSpeedPowerChart"></canvas></div>
        </div>

        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.socElevTitle)}</div>
              <div class="card-sub">${esc(ui.socElevSub)}</div>
            </div>
          </div>
          <div class="chart-wrap sm"><canvas id="driveSocElevChart"></canvas></div>
        </div>
      `;

      let hoverMarker = null;
      let driveMap = null;
      if (data.points.length > 0 && window.L) {
        const coords = data.points.map((p) => [p.lat, p.lng]);
        driveMap = createDarkMap('driveDetailMap', coords[0], 13);
        if (driveMap) {
          const poly = window.L.polyline(coords, { color: '#38BDF8', weight: 3.5, opacity: 0.95 }).addTo(driveMap);
          window.L.circleMarker(coords[0], { radius: 7, color: '#000', weight: 2, fillColor: '#10B981', fillOpacity: 1 })
            .bindTooltip(ui.pinStart).addTo(driveMap);
          window.L.circleMarker(coords[coords.length - 1], { radius: 7, color: '#000', weight: 2, fillColor: '#FFFFFF', fillOpacity: 1 })
            .bindTooltip(ui.pinEnd).addTo(driveMap);
          hoverMarker = window.L.circleMarker(coords[0], {
            radius: 7, color: '#FFFFFF', weight: 2.5, fillColor: '#F59E0B', fillOpacity: 1,
          });
          driveMap.fitBounds(poly.getBounds(), { padding: [26, 26] });
          setTimeout(() => { driveMap.invalidateSize(); driveMap.fitBounds(poly.getBounds(), { padding: [26, 26] }); }, 280);
          state.drawerMaps.push(driveMap);
        }
      }

      if (data.points.length > 0 && window.Chart) {
        const pts = bucketDrivePoints(data.points, 115);
        const labels = pts.map((p) => fmtTime(p.t));
        const readoutEl = document.getElementById('driveHoverReadout');

        const syncHoverPoint = (idx) => {
          if (idx == null || !pts[idx]) {
            if (hoverMarker && driveMap && driveMap.hasLayer(hoverMarker)) driveMap.removeLayer(hoverMarker);
            if (readoutEl) readoutEl.textContent = ui.hoverChartHint;
            return;
          }
          const pt = pts[idx];
          if (hoverMarker && driveMap && pt.lat != null && pt.lng != null) {
            hoverMarker.setLatLng([pt.lat, pt.lng]);
            if (!driveMap.hasLayer(hoverMarker)) hoverMarker.addTo(driveMap);
          }
          if (readoutEl) {
            const pwr = pt.power;
            const pwrTxt = pwr == null ? '—' : pwr < 0 ? `<span style="color:var(--green)">${pwr} kW</span>` : `<span style="color:var(--amber)">+${pwr} kW</span>`;
            readoutEl.innerHTML = `${fmtTime(pt.t)} · <strong>${pt.speed ?? 0} ${ui.speedUnit}</strong> · ${pwrTxt}${pt.soc != null ? ` · ${pt.soc}%` : ''}`;
          }
        };

        const powerColors = pts.map((p) =>
          (p.power ?? 0) < 0 ? 'rgba(16, 185, 129, 0.48)' : 'rgba(245, 158, 11, 0.42)'
        );
        const powerHoverColors = pts.map((p) =>
          (p.power ?? 0) < 0 ? 'rgba(16, 185, 129, 0.92)' : 'rgba(245, 158, 11, 0.90)'
        );

        const maxSpd = Math.max(40, ...pts.map((p) => p.speed ?? 0));
        const maxPwr = Math.max(30, ...pts.map((p) => p.power ?? 0));
        const minPwr = Math.min(-20, ...pts.map((p) => p.power ?? 0));

        const ctx1 = document.getElementById('driveSpeedPowerChart').getContext('2d');
        const spChart = new Chart(ctx1, {
          type: 'bar',
          data: {
            labels,
            datasets: [
              {
                type: 'line',
                label: ui.speed,
                data: pts.map((p) => p.speed),
                borderColor: '#38BDF8',
                backgroundColor: 'rgba(56,189,248,0.06)',
                fill: false,
                tension: 0.35,
                pointRadius: 0,
                pointHoverRadius: 6,
                pointBackgroundColor: '#38BDF8',
                borderWidth: 2.5,
                yAxisID: 'y',
                order: 1,
              },
              {
                type: 'bar',
                label: ui.power,
                data: pts.map((p) => p.power),
                backgroundColor: powerColors,
                hoverBackgroundColor: powerHoverColors,
                borderRadius: 2,
                borderSkipped: false,
                barPercentage: 0.88,
                categoryPercentage: 0.92,
                yAxisID: 'y1',
                order: 2,
              },
            ],
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            interaction: { mode: 'index', intersect: false, axis: 'x' },
            onHover: (_ev, elems) => syncHoverPoint(elems.length ? elems[0].index : null),
            plugins: {
              legend: { display: false },
              tmCrosshair: { zeroLineAxis: 'y1' },
              tooltip: {
                callbacks: {
                  title: (items) => `${ui.timePrefix} ${fmtTime(pts[items[0].dataIndex].t)}`,
                  label: (item) => {
                    const v = item.parsed.y;
                    if (v == null) return null;
                    if (item.dataset.yAxisID === 'y') return ui.ttSpeed(v);
                    if (v < 0) return ui.ttRegen(v);
                    if (v > 0) return ui.ttDrivePower(v);
                    return ui.ttZeroPower;
                  },
                },
              },
            },
            scales: {
              y: {
                position: 'left',
                beginAtZero: true,
                suggestedMax: Math.ceil((maxSpd + 10) / 10) * 10,
                ticks: { color: '#7DD3FC', callback: (v) => `${v} ${ui.speedUnit}` },
              },
              y1: {
                position: 'right',
                suggestedMin: Math.floor((minPwr - 10) / 10) * 10,
                suggestedMax: Math.ceil((maxPwr + 15) / 10) * 10,
                grid: { drawOnChartArea: false },
                ticks: { color: '#A1A1AA', callback: (v) => `${v > 0 ? '+' : ''}${v} kW` },
              },
              x: { ticks: { maxTicksLimit: 10 }, grid: { display: false } },
            },
          },
        });
        state.drawerCharts.push(spChart);
        document.getElementById('driveSpeedPowerChart')?.addEventListener('mouseleave', () => syncHoverPoint(null));

        document.querySelectorAll('#spModeToggle .seg-btn').forEach((btn) => {
          btn.addEventListener('click', () => {
            document.querySelectorAll('#spModeToggle .seg-btn').forEach((b) => b.classList.remove('active'));
            btn.classList.add('active');
            const m = btn.dataset.sp;
            spChart.setDatasetVisibility(0, m === 'both' || m === 'speed');
            spChart.setDatasetVisibility(1, m === 'both' || m === 'power');
            spChart.update();
          });
        });

        const ctx2 = document.getElementById('driveSocElevChart').getContext('2d');
        const seChart = new Chart(ctx2, {
          type: 'line',
          data: {
            labels,
            datasets: [
              {
                label: ui.colBat,
                data: pts.map((p) => p.soc),
                borderColor: '#10B981',
                pointBackgroundColor: '#10B981',
                tension: 0.25,
                pointRadius: 0,
                pointHoverRadius: 6,
                borderWidth: 2.2,
                yAxisID: 'y',
              },
              {
                label: state.lang === 'tr' ? 'Rakım' : 'Elevation',
                data: pts.map((p) => p.elevation),
                borderColor: '#A78BFA',
                pointBackgroundColor: '#A78BFA',
                backgroundColor: 'rgba(167,139,250,0.12)',
                fill: true,
                tension: 0.35,
                pointRadius: 0,
                pointHoverRadius: 5,
                borderWidth: 1.6,
                yAxisID: 'y1',
              },
            ],
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            interaction: { mode: 'index', intersect: false, axis: 'x' },
            onHover: (_ev, elems) => syncHoverPoint(elems.length ? elems[0].index : null),
            plugins: {
              tooltip: {
                callbacks: {
                  title: (items) => `${ui.timePrefix} ${fmtTime(pts[items[0].dataIndex].t)}`,
                  label: (item) => {
                    const v = item.parsed.y;
                    if (v == null) return null;
                    return item.dataset.yAxisID === 'y' ? ui.ttBattery(v) : ui.ttElevation(fmtInt(v));
                  },
                },
              },
            },
            scales: {
              y: { position: 'left', ticks: { color: '#6EE7B7', callback: (v) => `${v}%` } },
              y1: { position: 'right', grid: { drawOnChartArea: false }, ticks: { color: '#C4B5FD', callback: (v) => `${v} m` } },
              x: { ticks: { maxTicksLimit: 10 }, grid: { display: false } },
            },
          },
        });
        state.drawerCharts.push(seChart);
        document.getElementById('driveSocElevChart')?.addEventListener('mouseleave', () => syncHoverPoint(null));
      }
    } catch (e) {
      body.innerHTML = `<div class="empty-state">${esc(ui.driveDetailErr)}: ${esc(e.message)}</div>`;
    }
  }

  // ==================== TAB 3: CHARGES ====================
  async function renderCharges(append = false) {
    const ui = t();
    const content = document.getElementById('mainContent');
    if (!append) {
      state.chargesOffset = 0;
      state.chargesItems = [];
      content.innerHTML = `<div class="loading-state">${esc(ui.loadingCharges)}</div>`;
    }

    const params = new URLSearchParams({
      car_id: String(state.carId),
      type: state.chargesType,
      limit: '50',
      offset: String(state.chargesOffset),
    });
    if (state.chargesDays > 0) params.set('days', String(state.chargesDays));

    const data = await api(`/api/charges?${params.toString()}`);
    state.chargesItems = append ? state.chargesItems.concat(data.charges) : data.charges;
    const s = data.summary;
    const totalAcDc = s.ac_kwh + s.dc_kwh;
    const acPct = totalAcDc > 0 ? (s.ac_kwh / totalAcDc) * 100 : 0;
    const dcPct = totalAcDc > 0 ? (s.dc_kwh / totalAcDc) * 100 : 0;

    const periodKeys = [30, 90, 365, 0];
    const typeBtns = [['all', ui.allTypes], ['AC', 'AC'], ['DC', 'DC']];

    content.innerHTML = `
      <div class="page-head">
        <div>
          <h1 class="page-title">${esc(ui.chargesTitle)}</h1>
          <p class="page-desc">${esc(ui.chargesDesc)}</p>
        </div>
        <div class="filter-bar">
          <div class="seg-group" id="chargesPeriod">
            ${periodKeys.map((d) => `<button class="seg-btn ${state.chargesDays === d ? 'active' : ''}" data-days="${d}">${esc(ui.periods[d])}</button>`).join('')}
          </div>
          <div class="seg-group" id="chargesType">
            ${typeBtns.map(([tp, lbl]) => `<button class="seg-btn ${state.chargesType === tp ? 'active' : ''}" data-type="${tp}">${esc(lbl)}</button>`).join('')}
          </div>
        </div>
      </div>

      <div class="grid-4" style="margin-bottom:16px">
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.energyAdded)}</div>
          <div class="kpi-value" style="color:var(--green)">${fmt1(s.added_kwh)} kWh</div>
          <div class="kpi-hint">${esc(ui.chargesDurSub(fmtInt(s.count), fmtDuration(s.total_duration_min)))}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.energyGrid)}</div>
          <div class="kpi-value">${fmt1(s.used_kwh)} kWh</div>
          <div class="kpi-hint">${s.efficiency_pct != null ? esc(ui.chargeEffHint(fmt1(s.efficiency_pct))) : esc(ui.measuredEnergy)}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.acdcRatio)}</div>
          <div class="kpi-value">${fmtInt(acPct)}% / ${fmtInt(dcPct)}%</div>
          <div class="acdc-bar"><div class="acdc-ac" style="width:${acPct}%"></div><div class="acdc-dc" style="width:${dcPct}%"></div></div>
          <div class="kpi-hint">AC: ${fmtInt(s.ac_kwh)} kWh (${s.ac_count}) · DC: ${fmtInt(s.dc_kwh)} kWh (${s.dc_count})</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.totalCost)}</div>
          <div class="kpi-value">${s.total_cost > 0 ? fmt1(s.total_cost) : '—'}</div>
          <div class="kpi-hint">${s.avg_cost_per_kwh != null ? esc(ui.avgCostKwh(fmt2(s.avg_cost_per_kwh))) : esc(ui.noCostHint)}</div>
        </div>
      </div>

      <div class="card">
        <div class="list-head charge-row">
          <div>${esc(ui.colDate)}</div>
          <div>${esc(ui.colLoc)}</div>
          <div>${esc(ui.colType)}</div>
          <div class="cell-right">${esc(ui.colBat)}</div>
          <div class="cell-right">${esc(ui.colEnergy)}</div>
          <div class="cell-right">${esc(ui.colDurPower)}</div>
        </div>
        <div class="data-list" id="chargesList">
          ${state.chargesItems.length ? state.chargesItems.map((c) => `
            <div class="row-item charge-row" data-charge-id="${c.id}">
              <div>
                <div class="date-main">${fmtDate(c.start_date)}</div>
                <div class="date-sub">${fmtTime(c.start_date)}</div>
              </div>
              <div class="route-cell">
                <div class="route-line">${esc(fmtLoc(c.location))}</div>
                <div class="route-sub">${c.range_added_km != null ? esc(ui.rangeAdded(fmtInt(c.range_added_km))) : ''}${c.cost != null ? ` · ${fmt1(c.cost)}` : ''}</div>
              </div>
              <div><span class="badge ${c.charge_type === 'DC' ? 'badge-dc' : 'badge-ac'}">${esc(c.charge_type)}</span></div>
              <div class="cell-right">
                <div class="soc-delta">${c.start_battery != null ? `${c.start_battery}%` : '—'} <span class="soc-arrow">→</span> ${c.end_battery != null ? `${c.end_battery}%` : '—'}</div>
                <div class="cell-muted">${c.outside_temp != null ? `${fmt1(c.outside_temp)}°C` : ''}</div>
              </div>
              <div class="cell-right">
                <div class="cell-strong" style="color:var(--green)">+${fmt1(c.energy_added_kwh)} kWh</div>
                <div class="cell-muted">${c.efficiency_pct != null ? esc(ui.effShort(fmtInt(c.efficiency_pct))) : ''}</div>
              </div>
              <div class="cell-right">
                <div class="cell-strong">${fmtDuration(c.duration_min)}</div>
                <div class="cell-muted">${c.avg_power_kw != null ? `${fmt1(c.avg_power_kw)} kW` : ''}</div>
              </div>
            </div>
          `).join('') : `<div class="empty-state">${esc(ui.noChargesMatch)}${state.chargesDays > 0 ? `<br><button class="load-more-btn" id="showAllChargesBtn" style="max-width:240px;margin:14px auto 0">${esc(ui.showAllTime)}</button>` : ''}</div>`}
        </div>
        ${data.charges.length >= 50 ? `<button class="load-more-btn" id="loadMoreCharges">${esc(ui.loadMoreCharges)}</button>` : ''}
      </div>
    `;

    document.getElementById('showAllChargesBtn')?.addEventListener('click', () => {
      state.chargesDays = 0;
      state.chargesType = 'all';
      renderCharges(false);
    });
    document.querySelectorAll('#chargesPeriod .seg-btn').forEach((b) => {
      b.addEventListener('click', () => {
        state.chargesDays = Number(b.dataset.days);
        renderCharges(false);
      });
    });
    document.querySelectorAll('#chargesType .seg-btn').forEach((b) => {
      b.addEventListener('click', () => {
        state.chargesType = b.dataset.type;
        renderCharges(false);
      });
    });
    document.querySelectorAll('#chargesList [data-charge-id]').forEach((row) =>
      row.addEventListener('click', () => openChargeDetail(Number(row.dataset.chargeId)))
    );
    document.getElementById('loadMoreCharges')?.addEventListener('click', () => {
      state.chargesOffset += 50;
      renderCharges(true);
    });
  }

  // ==================== CHARGE DETAIL MODAL ====================
  async function openChargeDetail(chargeId) {
    const ui = t();
    openDrawer(ui.chargeDetailEyebrow, ui.loading);
    const body = document.getElementById('drawerBody');
    body.innerHTML = `<div class="loading-state">${esc(ui.loadingChargeDetail)}</div>`;

    try {
      const data = await api(`/api/charges/${chargeId}`);
      const c = data.charge;
      document.getElementById('drawerEyebrow').textContent = ui.chargeNumber(c.id, c.charge_type, fmtDateTime(c.start_date));
      document.getElementById('drawerTitle').textContent = fmtLoc(c.location);

      body.innerHTML = `
        <div class="grid-4">
          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.addedUsed)}</div>
            <div class="kpi-value" style="font-size:21px;color:var(--green)">+${fmt2(c.energy_added_kwh)} kWh</div>
            <div class="kpi-hint">${esc(ui.usedHint(fmt2(c.energy_used_kwh), c.efficiency_pct != null ? fmt1(c.efficiency_pct) : null))}</div>
          </div>
          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.batLevel)}</div>
            <div class="kpi-value" style="font-size:21px">${c.start_battery ?? '—'}% → ${c.end_battery ?? '—'}%</div>
            <div class="kpi-hint">${c.range_added_km != null ? esc(ui.rangeAdded(fmtInt(c.range_added_km))) : ''}</div>
          </div>
          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.peakAvgPower)}</div>
            <div class="kpi-value" style="font-size:21px">${data.max_power_kw ?? '—'} kW</div>
            <div class="kpi-hint">${esc(ui.avgPowerDur(c.avg_power_kw != null ? `${fmt1(c.avg_power_kw)} kW` : '—', fmtDuration(c.duration_min)))}</div>
          </div>
          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.elecValues)}</div>
            <div class="kpi-value" style="font-size:21px">${data.max_voltage ?? '—'} V</div>
            <div class="kpi-hint">Max ${data.max_current ?? '—'} A${c.outside_temp != null ? ` · ${fmt1(c.outside_temp)}°C` : ''}</div>
          </div>
        </div>

        <div class="${c.latitude != null && c.longitude != null ? 'modal-charge-grid' : ''}">
          <div class="card">
            <div class="card-header">
              <div>
                <div class="card-title">${esc(ui.chargeCurveTitle)}</div>
                <div class="card-sub">${esc(ui.chargeCurveSub)}</div>
              </div>
            </div>
            <div class="chart-wrap"><canvas id="chargeCurveChart"></canvas></div>
          </div>

          ${c.latitude != null && c.longitude != null ? '<div class="map-box" id="chargeDetailMap" style="height:100%;min-height:280px"></div>' : ''}
        </div>
      `;

      if (data.points.length > 0 && window.Chart) {
        const ctx = document.getElementById('chargeCurveChart').getContext('2d');
        const grad = ctx.createLinearGradient(0, 0, 0, 260);
        grad.addColorStop(0, c.charge_type === 'DC' ? 'rgba(245,158,11,0.3)' : 'rgba(56,189,248,0.28)');
        grad.addColorStop(1, 'rgba(0,0,0,0)');
        state.drawerCharts.push(
          new Chart(ctx, {
            type: 'line',
            data: {
              labels: data.points.map((p) => fmtTime(p.t)),
              datasets: [
                {
                  label: `${ui.power} (kW)`,
                  data: data.points.map((p) => p.power_kw),
                  borderColor: c.charge_type === 'DC' ? '#F59E0B' : '#38BDF8',
                  pointBackgroundColor: c.charge_type === 'DC' ? '#F59E0B' : '#38BDF8',
                  backgroundColor: grad,
                  fill: true,
                  tension: 0.25,
                  pointRadius: 0,
                  pointHoverRadius: 6,
                  borderWidth: 2,
                  yAxisID: 'y',
                },
                {
                  label: `${ui.colBat} (%)`,
                  data: data.points.map((p) => p.soc),
                  borderColor: '#10B981',
                  pointBackgroundColor: '#10B981',
                  fill: false,
                  tension: 0.2,
                  pointRadius: 0,
                  pointHoverRadius: 6,
                  borderWidth: 2,
                  yAxisID: 'y1',
                },
              ],
            },
            options: {
              responsive: true,
              maintainAspectRatio: false,
              interaction: { mode: 'index', intersect: false, axis: 'x' },
              plugins: {
                tooltip: {
                  callbacks: {
                    title: (items) => `${ui.timePrefix} ${fmtTime(data.points[items[0].dataIndex].t)}`,
                    label: (item) => {
                      const v = item.parsed.y;
                      if (v == null) return null;
                      return item.dataset.yAxisID === 'y' ? ui.ttChargePower(v) : ui.ttBatLevel(v);
                    },
                    afterBody: (items) => {
                      const p = data.points[items[0].dataIndex];
                      const extra = [];
                      if (p.voltage != null && p.voltage > 0) extra.push(ui.ttVoltage(p.voltage));
                      if (p.current != null && p.current > 0) extra.push(ui.ttCurrent(p.current));
                      if (p.outside_temp != null) extra.push(ui.ttOutsideTemp(fmt1(p.outside_temp)));
                      return extra;
                    },
                  },
                },
              },
              scales: {
                y: { position: 'left', beginAtZero: true, ticks: { callback: (v) => `${v} kW` } },
                y1: { position: 'right', min: 0, max: 100, grid: { drawOnChartArea: false }, ticks: { callback: (v) => `${v}%` } },
                x: { ticks: { maxTicksLimit: 8 }, grid: { display: false } },
              },
            },
          })
        );
      }

      if (c.latitude != null && c.longitude != null && window.L) {
        const map = createDarkMap('chargeDetailMap', [c.latitude, c.longitude], 15);
        if (map) {
          window.L.circleMarker([c.latitude, c.longitude], {
            radius: 8, color: '#000', weight: 2,
            fillColor: c.charge_type === 'DC' ? '#F59E0B' : '#38BDF8', fillOpacity: 1,
          }).addTo(map);
          setTimeout(() => map.invalidateSize(), 260);
          state.drawerMaps.push(map);
        }
      }
    } catch (e) {
      body.innerHTML = `<div class="empty-state">${esc(ui.chargeDetailErr)}: ${esc(e.message)}</div>`;
    }
  }

  // ==================== TAB 4: BATTERY HEALTH ====================
  async function renderBattery() {
    const ui = t();
    const content = document.getElementById('mainContent');
    content.innerHTML = `<div class="loading-state">${esc(ui.loadingBattery)}</div>`;
    const data = await api(`/api/battery?car_id=${state.carId}`);
    const s = data.summary;
    const health = s.health_pct ?? 0;
    const deg = s.degradation_pct ?? 0;
    const circ = 2 * Math.PI * 84;
    const dashOffset = circ * (1 - Math.min(100, Math.max(0, health)) / 100);
    const ringColor = health >= 90 ? '#10B981' : health >= 80 ? '#F59E0B' : '#EF4444';

    const acdcTotal = data.ac_energy_kwh + data.dc_energy_kwh;
    const acPct = acdcTotal > 0 ? (data.ac_energy_kwh / acdcTotal) * 100 : 0;
    const dcPct = acdcTotal > 0 ? (data.dc_energy_kwh / acdcTotal) * 100 : 0;

    content.innerHTML = `
      <div class="page-head">
        <div>
          <h1 class="page-title">${esc(ui.batteryTitle)}</h1>
          <p class="page-desc">${esc(ui.batteryDesc)}</p>
        </div>
        ${s.lfp_battery ? `<span class="chip good">${esc(ui.lfpBadge)}</span>` : `<span class="chip">${esc(ui.nmcBadge)}</span>`}
      </div>

      <div class="card" style="margin-bottom:16px">
        <div class="health-hero">
          <div class="ring-wrap">
            <svg viewBox="0 0 200 200">
              <circle cx="100" cy="100" r="84" fill="none" stroke="#18181B" stroke-width="14"/>
              <circle cx="100" cy="100" r="84" fill="none" stroke="${ringColor}" stroke-width="14"
                stroke-linecap="round" stroke-dasharray="${circ}" stroke-dashoffset="${dashOffset}"/>
            </svg>
            <div class="ring-center">
              <div class="ring-pct" style="color:${ringColor}">${s.health_pct != null ? `${fmt1(health)}%` : '—'}</div>
              <div class="ring-lbl">${esc(ui.kpiBatHealth)}</div>
            </div>
          </div>

          <div class="stack">
            <div class="plain-note">
              ${s.health_pct != null
                ? ui.batSummaryText(fmt1(health), fmt1(deg), fmtInt(s.current_range_100_km))
                : esc(ui.batSummaryEmpty)}
            </div>

            <div class="grid-3">
              <div class="kpi-card" style="background:#000">
                <div class="kpi-label">${esc(ui.curNewCap)}</div>
                <div class="kpi-value" style="font-size:21px">${fmt1(s.current_capacity_kwh)} / ${fmt1(s.usable_new_kwh)} kWh</div>
                <div class="kpi-hint">${s.capacity_diff_kwh != null ? esc(ui.diffKwh(fmt1(s.capacity_diff_kwh))) : esc(ui.usableCap)}</div>
              </div>
              <div class="kpi-card" style="background:#000">
                <div class="kpi-label">${esc(ui.range100)}</div>
                <div class="kpi-value" style="font-size:21px">${fmtInt(s.current_range_100_km)} / ${fmtInt(s.max_range_new_km)} km</div>
                <div class="kpi-hint">${s.range_lost_km != null ? esc(ui.rangeDiff(fmtInt(s.range_lost_km))) : ''}</div>
              </div>
              <div class="kpi-card" style="background:#000">
                <div class="kpi-label">${esc(ui.storedEnergy)}</div>
                <div class="kpi-value" style="font-size:21px">${s.current_stored_kwh != null ? `${fmt1(s.current_stored_kwh)} kWh` : '—'}</div>
                <div class="kpi-hint">${s.current_soc != null ? esc(ui.storedSub(s.current_soc, fmtInt(s.rated_efficiency_wh_km))) : ''}</div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div class="grid-4" style="margin-bottom:16px">
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.chargeCycles)}</div>
          <div class="kpi-value">${data.charging_cycles != null ? fmtInt(data.charging_cycles) : '—'}</div>
          <div class="kpi-hint">${esc(ui.totalSessions(fmtInt(data.total_charges)))}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.acdcEnergy)}</div>
          <div class="kpi-value">${fmtInt(acPct)}% AC</div>
          <div class="acdc-bar"><div class="acdc-ac" style="width:${acPct}%"></div><div class="acdc-dc" style="width:${dcPct}%"></div></div>
          <div class="kpi-hint">AC ${fmtInt(data.ac_energy_kwh)} · DC ${fmtInt(data.dc_energy_kwh)} kWh</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.chargeEfficiency)}</div>
          <div class="kpi-value">${data.charging_efficiency_pct != null ? `${fmt1(data.charging_efficiency_pct)}%` : '—'}</div>
          <div class="kpi-hint">${fmtInt(data.total_energy_added_kwh)} / ${fmtInt(data.total_energy_used_kwh)} kWh</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.odometer)}</div>
          <div class="kpi-value">${fmtInt(data.odometer_km)} km</div>
          <div class="kpi-hint">${esc(ui.loggedKm(fmtInt(data.logged_km)))}</div>
        </div>
      </div>

      <div class="card">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.capTrendTitle)}</div>
            <div class="card-sub">${esc(ui.capTrendSub)}</div>
          </div>
        </div>
        ${data.history.length > 0
          ? '<div class="chart-wrap lg"><canvas id="batteryTrendChart"></canvas></div>'
          : `<div class="empty-state">${esc(ui.capTrendEmpty)}</div>`}
      </div>
    `;

    if (data.history.length > 0 && window.Chart) {
      const ctx = document.getElementById('batteryTrendChart').getContext('2d');
      const grad = ctx.createLinearGradient(0, 0, 0, 300);
      grad.addColorStop(0, 'rgba(16,185,129,0.22)');
      grad.addColorStop(1, 'rgba(16,185,129,0)');
      state.charts.push(
        new Chart(ctx, {
          type: 'line',
          data: {
            labels: data.history.map((h) => h.date),
            datasets: [{
              label: 'kWh',
              data: data.history.map((h) => Number(h.kwh.toFixed(2))),
              borderColor: '#10B981',
              pointBackgroundColor: '#10B981',
              backgroundColor: grad,
              fill: true,
              tension: 0.3,
              pointRadius: 2.5,
              pointHoverRadius: 6,
              borderWidth: 2,
            }],
          },
          options: {
            responsive: true,
            maintainAspectRatio: false,
            interaction: { mode: 'index', intersect: false, axis: 'x' },
            plugins: {
              legend: { display: false },
              tooltip: {
                callbacks: {
                  title: (items) => {
                    const h = data.history[items[0].dataIndex];
                    return `${h.date}  ·  ${fmtInt(h.odometer_km)} km`;
                  },
                  label: (item) => {
                    const h = data.history[item.dataIndex];
                    return ui.ttCapacity(fmt2(h.kwh), h.pct_of_new != null ? fmt1(h.pct_of_new) : null);
                  },
                },
              },
            },
            scales: {
              y: { ticks: { callback: (v) => `${v} kWh` } },
              x: { ticks: { maxTicksLimit: 8 }, grid: { display: false } },
            },
          },
        })
      );
    }
  }

  // ==================== TAB 5: STATS & ANALYTICS ====================
  async function renderStats() {
    const ui = t();
    const content = document.getElementById('mainContent');
    content.innerHTML = `<div class="loading-state">${esc(ui.loadingStats)}</div>`;
    const params = new URLSearchParams({ car_id: String(state.carId) });
    if (state.statsDays > 0) params.set('days', String(state.statsDays));

    const data = await api(`/api/stats?${params.toString()}`);
    const periodKeys = [90, 365, 0];

    content.innerHTML = `
      <div class="page-head">
        <div>
          <h1 class="page-title">${esc(ui.statsTitle)}</h1>
          <p class="page-desc">${esc(ui.statsDesc)}</p>
        </div>
        <div class="seg-group" id="statsPeriod">
          ${periodKeys.map((d) => `<button class="seg-btn ${state.statsDays === d ? 'active' : ''}" data-days="${d}">${esc(ui.periodsStats[d])}</button>`).join('')}
        </div>
      </div>

      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.monthlyTitle)}</div>
            <div class="card-sub">${esc(ui.monthlySub)}</div>
          </div>
        </div>
        ${data.monthly.length > 0 ? '<div class="chart-wrap"><canvas id="monthlyChart"></canvas></div>' : `<div class="empty-state">${esc(ui.noData)}</div>`}
      </div>

      <div class="grid-2" style="margin-bottom:16px">
        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.tempEffTitle)}</div>
              <div class="card-sub">${esc(ui.tempEffSub)}</div>
            </div>
          </div>
          ${data.temp_efficiency.length > 0 ? '<div class="chart-wrap sm"><canvas id="tempEffChart"></canvas></div>' : `<div class="empty-state">${esc(ui.noData)}</div>`}
        </div>

        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.speedEffTitle)}</div>
              <div class="card-sub">${esc(ui.speedEffSub)}</div>
            </div>
          </div>
          ${data.speed_efficiency.length > 0 ? '<div class="chart-wrap sm"><canvas id="speedEffChart"></canvas></div>' : `<div class="empty-state">${esc(ui.noData)}</div>`}
        </div>
      </div>

      <div class="grid-2" style="margin-bottom:16px">
        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.stateDistTitle)}</div>
              <div class="card-sub">${esc(ui.stateDistSub)}</div>
            </div>
          </div>
          <div class="data-list">
            ${data.states.map((st) => `
              <div class="row-item static" style="grid-template-columns:130px 1fr 90px">
                <div style="display:flex;align-items:center;gap:8px">
                  <span class="status-dot ${esc(st.state)}"></span>
                  <span style="font-size:13.5px;font-weight:500">${esc(stateLabel(st.state))}</span>
                </div>
                <div class="bat-bar-track" style="height:8px">
                  <div class="bat-bar-fill" style="width:${Math.min(100, st.pct)}%;background:${st.state === 'asleep' ? '#A78BFA' : st.state === 'online' ? '#10B981' : '#52525B'}"></div>
                </div>
                <div class="cell-right">
                  <div class="cell-strong">${fmt1(st.pct)}%</div>
                  <div class="cell-muted">${fmtInt(st.hours)} ${ui.hrUnit}</div>
                </div>
              </div>
            `).join('') || `<div class="empty-state">${esc(ui.noData)}</div>`}
          </div>
        </div>

        <div class="card">
          <div class="card-header">
            <div>
              <div class="card-title">${esc(ui.topLocTitle)}</div>
              <div class="card-sub">${esc(ui.topLocSub)}</div>
            </div>
          </div>
          <div class="data-list" style="max-height:280px;overflow-y:auto">
            ${data.top_locations.slice(0, 10).map((loc, idx) => `
              <div class="row-item static loc-row">
                <div class="cell-muted num" style="font-weight:600">#${idx + 1}</div>
                <div class="route-line">${esc(loc.name)}</div>
                <div class="cell-right cell-strong">${esc(ui.visitsCount(fmtInt(loc.visits)))}</div>
              </div>
            `).join('') || `<div class="empty-state">${esc(ui.noLocData)}</div>`}
          </div>
        </div>
      </div>

      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.drainTitle)}</div>
            <div class="card-sub">${esc(ui.drainSub)}</div>
          </div>
        </div>
        <div class="list-head drain-row">
          <div>${esc(ui.colParkPeriod)}</div>
          <div class="cell-right">${esc(ui.colDur)}</div>
          <div class="cell-right">${esc(ui.colSleepRate)}</div>
          <div class="cell-right">${esc(ui.colBatLoss)}</div>
          <div class="cell-right">${esc(ui.colEnergy)}</div>
          <div class="cell-right">${esc(ui.colAvgPow)}</div>
        </div>
        <div class="data-list">
          ${data.vampire_drain.length ? data.vampire_drain.map((v) => `
            <div class="row-item static drain-row">
              <div>
                <div class="date-main">${fmtDate(v.start_date)} ${fmtTime(v.start_date)}</div>
                <div class="date-sub">→ ${fmtDate(v.end_date)} ${fmtTime(v.end_date)}</div>
              </div>
              <div class="cell-right cell-strong">${fmt1(v.duration_hours)} ${ui.hrUnit}</div>
              <div class="cell-right">
                <span style="color:${v.sleep_pct >= 80 ? 'var(--green)' : 'var(--amber)'};font-weight:600">${fmtInt(v.sleep_pct)}%</span>
              </div>
              <div class="cell-right cell-strong" style="color:${v.soc_diff >= 3 ? 'var(--red)' : 'var(--text)'}">-${v.soc_diff}%</div>
              <div class="cell-right">${v.energy_lost_kwh != null ? `${fmt2(v.energy_lost_kwh)} kWh` : '—'}</div>
              <div class="cell-right cell-muted">${v.avg_power_w != null ? `${fmtInt(v.avg_power_w)} W` : '—'}</div>
            </div>
          `).join('') : `<div class="empty-state">${esc(ui.noDrainData)}</div>`}
        </div>
      </div>

      <div class="card">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.updatesTitle)}</div>
            <div class="card-sub">${esc(ui.updatesSub)}</div>
          </div>
        </div>
        <div class="data-list">
          ${data.updates.length ? data.updates.map((u) => `
            <div class="row-item static update-row">
              <div class="date-main">${fmtDate(u.start_date)}</div>
              <div><span class="badge badge-ver">v${esc(u.version)}</span></div>
              <div class="cell-right cell-muted">${u.duration_min != null && u.duration_min > 0 ? `${u.duration_min} ${ui.minUnit}` : '—'}</div>
            </div>
          `).join('') : `<div class="empty-state">${esc(ui.noUpdates)}</div>`}
        </div>
      </div>
    `;

    document.querySelectorAll('#statsPeriod .seg-btn').forEach((b) => {
      b.addEventListener('click', () => {
        state.statsDays = Number(b.dataset.days);
        renderStats();
      });
    });

    if (window.Chart) {
      if (data.monthly.length > 0) {
        const ctx = document.getElementById('monthlyChart').getContext('2d');
        state.charts.push(
          new Chart(ctx, {
            type: 'bar',
            data: {
              labels: data.monthly.map((m) => m.month),
              datasets: [
                {
                  label: ui.dsDist,
                  data: data.monthly.map((m) => Math.round(m.distance_km)),
                  backgroundColor: 'rgba(255,255,255,0.85)',
                  borderRadius: 6,
                  yAxisID: 'y',
                },
                {
                  label: ui.dsCharge,
                  data: data.monthly.map((m) => Math.round(m.charge_kwh)),
                  backgroundColor: 'rgba(16,185,129,0.65)',
                  borderRadius: 6,
                  yAxisID: 'y1',
                },
              ],
            },
            options: {
              responsive: true,
              maintainAspectRatio: false,
              interaction: { mode: 'index', intersect: false, axis: 'x' },
              plugins: {
                tooltip: {
                  callbacks: {
                    label: (item) => {
                      const m = data.monthly[item.dataIndex];
                      if (item.datasetIndex === 0) return ui.ttMonthlyDist(fmtInt(m.distance_km), fmtInt(m.drives));
                      return ui.ttMonthlyCharge(fmtInt(m.charge_kwh), fmtInt(m.charges));
                    },
                    afterBody: (items) => {
                      const m = data.monthly[items[0].dataIndex];
                      return m.wh_per_km != null ? [ui.ttAvgCons(fmtInt(m.wh_per_km))] : [];
                    },
                  },
                },
              },
              scales: {
                y: { position: 'left', ticks: { callback: (v) => `${v} km` } },
                y1: { position: 'right', grid: { drawOnChartArea: false }, ticks: { callback: (v) => `${v} kWh` } },
                x: { grid: { display: false } },
              },
            },
          })
        );
      }

      if (data.temp_efficiency.length > 0) {
        const ctx = document.getElementById('tempEffChart').getContext('2d');
        state.charts.push(
          new Chart(ctx, {
            type: 'line',
            data: {
              labels: data.temp_efficiency.map((x) => `${x.temp_c}°C`),
              datasets: [{
                label: 'Wh/km',
                data: data.temp_efficiency.map((x) => Math.round(x.wh_per_km)),
                borderColor: '#38BDF8',
                pointBackgroundColor: '#38BDF8',
                backgroundColor: 'rgba(56,189,248,0.14)',
                fill: true,
                tension: 0.35,
                pointRadius: 4,
                pointHoverRadius: 7,
                borderWidth: 2,
              }],
            },
            options: {
              responsive: true,
              maintainAspectRatio: false,
              interaction: { mode: 'index', intersect: false, axis: 'x' },
              plugins: {
                legend: { display: false },
                tooltip: {
                  callbacks: {
                    title: (items) => ui.ttOutsideTitle(data.temp_efficiency[items[0].dataIndex].temp_c),
                    label: (item) => {
                      const x = data.temp_efficiency[item.dataIndex];
                      return ui.ttConsDetail(fmtInt(x.wh_per_km), fmt1(x.wh_per_km / 10));
                    },
                    afterLabel: (item) => {
                      const x = data.temp_efficiency[item.dataIndex];
                      return ui.ttTempMeta(fmtInt(x.total_km), fmtInt(x.avg_speed_kmh));
                    },
                  },
                },
              },
              scales: {
                y: { ticks: { callback: (v) => `${v} Wh/km` } },
                x: { grid: { display: false } },
              },
            },
          })
        );
      }

      if (data.speed_efficiency.length > 0) {
        const ctx = document.getElementById('speedEffChart').getContext('2d');
        state.charts.push(
          new Chart(ctx, {
            type: 'bar',
            data: {
              labels: data.speed_efficiency.map((s) => `${s.speed_bucket}-${s.speed_bucket + 20} ${ui.speedUnit}`),
              datasets: [{
                label: 'Wh/km',
                data: data.speed_efficiency.map((s) => Math.round(s.wh_per_km)),
                backgroundColor: 'rgba(245,158,11,0.75)',
                hoverBackgroundColor: 'rgba(245,158,11,0.95)',
                borderRadius: 6,
              }],
            },
            options: {
              responsive: true,
              maintainAspectRatio: false,
              interaction: { mode: 'index', intersect: false, axis: 'x' },
              plugins: {
                legend: { display: false },
                tooltip: {
                  callbacks: {
                    title: (items) => {
                      const s = data.speed_efficiency[items[0].dataIndex];
                      return ui.ttSpeedRange(s.speed_bucket, s.speed_bucket + 20);
                    },
                    label: (item) => {
                      const s = data.speed_efficiency[item.dataIndex];
                      return ui.ttConsDetail(fmtInt(s.wh_per_km), fmt1(s.wh_per_km / 10));
                    },
                    afterLabel: (item) => {
                      const s = data.speed_efficiency[item.dataIndex];
                      return ui.ttSpeedMeta(fmtInt(s.total_km), fmtInt(s.drives));
                    },
                  },
                },
              },
              scales: {
                y: { ticks: { callback: (v) => `${v} Wh/km` } },
                x: { grid: { display: false } },
              },
            },
          })
        );
      }
    }
  }

  // ==================== TAB 6: TRIPS, HEATMAP & 365-DAY CALENDAR ====================
  function buildActivityCalendarHtml(cal, ui) {
    const map = new Map();
    let maxKm = 1;
    for (const d of cal.days || []) {
      map.set(d.date, d);
      if (d.distance_km > maxKm) maxKm = d.distance_km;
    }

    const today = new Date();
    today.setHours(0, 0, 0, 0);
    const start = new Date(today);
    start.setDate(start.getDate() - 364);
    // Align start backward to Monday (Mon=0..Sun=6)
    const dow = (start.getDay() + 6) % 7;
    start.setDate(start.getDate() - dow);

    const cells = [];
    const monthHeaders = [];
    let lastMonth = -1;
    let colIdx = 0;

    for (let cur = new Date(start); cur <= today; cur.setDate(cur.getDate() + 1)) {
      const row = (cur.getDay() + 6) % 7;
      if (row === 0) {
        const m = cur.getMonth();
        if (m !== lastMonth) {
          monthHeaders.push({ col: colIdx, label: ui.monthsShort[m] });
          lastMonth = m;
        }
        colIdx += 1;
      }
      const iso = `${cur.getFullYear()}-${String(cur.getMonth() + 1).padStart(2, '0')}-${String(cur.getDate()).padStart(2, '0')}`;
      const rec = map.get(iso);
      const km = rec ? rec.distance_km : 0;
      let lvl = 0;
      if (km > 0.2) {
        const ratio = km / Math.max(maxKm, 40);
        if (ratio >= 0.65 || km >= 180) lvl = 4;
        else if (ratio >= 0.35 || km >= 90) lvl = 3;
        else if (ratio >= 0.14 || km >= 35) lvl = 2;
        else lvl = 1;
      }
      cells.push(`<div class="cal-cell ${lvl ? `lvl-${lvl}` : ''}" data-cal-date="${iso}" data-cal-km="${km.toFixed(1)}" data-cal-drives="${rec ? rec.drives : 0}" data-cal-kwh="${rec ? rec.energy_kwh.toFixed(1) : '0.0'}" title="${iso}: ${fmt1(km)} km"></div>`);
    }

    const monthRow = Array.from({ length: colIdx }, (_, i) => {
      const hit = monthHeaders.find((mh) => mh.col === i);
      return `<span>${hit ? esc(hit.label) : ''}</span>`;
    }).join('');

    return `
      <div class="cal-outer">
        <div class="cal-months">${monthRow}</div>
        <div class="cal-body">
          <div class="cal-days-lbl">
            ${ui.calDaysShort.map((d) => `<span>${esc(d)}</span>`).join('')}
          </div>
          <div class="cal-grid" id="calGrid">${cells.join('')}</div>
        </div>
      </div>
      <div class="cal-footer">
        <div class="live-readout" id="calReadout">${esc(ui.calHoverHint)}</div>
        <div class="cal-scale">
          <span>${esc(ui.calLess)}</span>
          <span class="swatch" style="background:#111114;border:1px solid rgba(255,255,255,0.08)"></span>
          <span class="swatch" style="background:#064E3B"></span>
          <span class="swatch" style="background:#059669"></span>
          <span class="swatch" style="background:#10B981"></span>
          <span class="swatch" style="background:#34D399"></span>
          <span>${esc(ui.calMore)}</span>
        </div>
      </div>
    `;
  }

  async function renderTrips() {
    const ui = t();
    const content = document.getElementById('mainContent');
    content.innerHTML = `<div class="loading-state">${esc(ui.loadingTrips)}</div>`;

    const params = new URLSearchParams({ car_id: String(state.carId) });
    if (state.tripsDays > 0) params.set('days', String(state.tripsDays));
    const data = await api(`/api/trips?${params.toString()}`);
    const cal = data.calendar;
    const hm = data.heatmap;
    const trips = data.trips || [];
    const periodKeys = [90, 365, 0];

    content.innerHTML = `
      <div class="page-head">
        <div>
          <h1 class="page-title">${esc(ui.tripsTitle)}</h1>
          <p class="page-desc">${esc(ui.tripsDesc)}</p>
        </div>
        <div class="seg-group" id="tripsPeriod">
          ${periodKeys.map((d) => `<button class="seg-btn ${state.tripsDays === d ? 'active' : ''}" data-days="${d}">${esc(ui.periodsStats[d])}</button>`).join('')}
        </div>
      </div>

      <div class="grid-4" style="margin-bottom:16px">
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.calTotal365)}</div>
          <div class="kpi-value">${fmtInt(cal.total_km_365d)} km</div>
          <div class="kpi-hint">${esc(ui.calDrives365(fmtInt(cal.total_drives_365d)))}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.calActiveDays)}</div>
          <div class="kpi-value">${fmtInt(cal.active_days)} / 365</div>
          <div class="kpi-hint">${esc(ui.calActiveSub(fmtInt(cal.longest_streak)))}${cal.current_streak > 0 ? ` · ${esc(ui.calStreakNow(fmtInt(cal.current_streak)))}` : ''}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.calHours365)}</div>
          <div class="kpi-value">${fmt1(cal.total_hours_365d)} ${ui.hrUnit}</div>
          <div class="kpi-hint">${esc(ui.calHoursSub)}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.calBusiest)}</div>
          <div class="kpi-value">${cal.busiest_km > 0 ? `${fmtInt(cal.busiest_km)} km` : '—'}</div>
          <div class="kpi-hint">${cal.busiest_date ? esc(cal.busiest_date) : '—'}</div>
        </div>
      </div>

      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.calTitle)}</div>
            <div class="card-sub">${esc(ui.calSub)}</div>
          </div>
        </div>
        ${buildActivityCalendarHtml(cal, ui)}
      </div>

      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.heatmapTitle)}</div>
            <div class="card-sub">${esc(ui.heatmapSub)}</div>
          </div>
          <div class="chart-legend-row">
            <span class="chip">${esc(ui.heatmapSamples(fmtInt(hm.total_samples)))}</span>
            <span class="legend-key"><span class="legend-swatch" style="background:#38BDF8"></span>${esc(ui.heatmapLow)}</span>
            <span class="legend-key"><span class="legend-swatch" style="background:#10B981"></span></span>
            <span class="legend-key"><span class="legend-swatch" style="background:#F59E0B"></span></span>
            <span class="legend-key"><span class="legend-swatch" style="background:#EF4444"></span>${esc(ui.heatmapHigh)}</span>
          </div>
        </div>
        ${hm.points && hm.points.length > 0
          ? '<div class="map-box tall" id="heatmapBox"></div>'
          : `<div class="empty-state">${esc(ui.noData)}</div>`}
      </div>

      <div class="card">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.groupedTripsTitle)}</div>
            <div class="card-sub">${esc(ui.groupedTripsSub)}</div>
          </div>
          <span class="chip">${trips.length}</span>
        </div>
        <div class="list-head trip-row">
          <div>${esc(ui.colDate)}</div>
          <div>${esc(ui.colRoute)}</div>
          <div class="cell-right">${esc(ui.colDist)}</div>
          <div class="cell-right">${esc(ui.tripTotalDur)}</div>
          <div class="cell-right">${esc(ui.colBat)}</div>
          <div class="cell-right">${esc(ui.colCons)}</div>
        </div>
        <div class="data-list" id="tripsList">
          ${trips.length ? trips.map((tr, i) => `
            <div class="row-item trip-row" data-trip-idx="${i}">
              <div>
                <div class="date-main">${fmtDate(tr.start_date)}</div>
                <div class="date-sub">${fmtTime(tr.start_date)} → ${fmtTime(tr.end_date)}</div>
              </div>
              <div class="route-cell">
                <div class="route-line">${esc(fmtLoc(tr.start_address))} → ${esc(fmtLoc(tr.end_address))}</div>
                <div class="trip-badges">
                  <span class="trip-pill">${esc(ui.tripLegsBadge(tr.drive_count))}</span>
                  ${tr.charge_count > 0 ? `<span class="trip-pill chg">⚡ ${esc(ui.tripChgBadge(tr.charge_count))} (+${fmt1(tr.energy_charged_kwh)} kWh)</span>` : ''}
                </div>
              </div>
              <div class="cell-right cell-strong">${fmt1(tr.total_distance_km)} km</div>
              <div class="cell-right">
                <div class="cell-strong">${fmtDuration(tr.total_duration_min)}</div>
                <div class="cell-muted">${esc(ui.tripDriveChgDur(fmtDuration(tr.drive_duration_min), tr.charge_duration_min > 0 ? fmtDuration(tr.charge_duration_min) : 0))}</div>
              </div>
              <div class="cell-right">
                <div class="soc-delta">${tr.start_battery ?? '—'}% <span class="soc-arrow">→</span> ${tr.end_battery ?? '—'}%</div>
                <div class="cell-muted">${fmt1(tr.energy_used_kwh)} kWh</div>
              </div>
              <div class="cell-right cell-strong">${tr.wh_per_km != null ? `${fmtInt(tr.wh_per_km)} Wh/km` : '—'}</div>
            </div>
          `).join('') : `<div class="empty-state">${esc(ui.noTripsData)}</div>`}
        </div>
      </div>
    `;

    document.querySelectorAll('#tripsPeriod .seg-btn').forEach((b) => {
      b.addEventListener('click', () => {
        state.tripsDays = Number(b.dataset.days);
        renderTrips();
      });
    });

    const calGrid = document.getElementById('calGrid');
    const calReadout = document.getElementById('calReadout');
    if (calGrid && calReadout) {
      calGrid.addEventListener('mouseover', (ev) => {
        const cell = ev.target.closest('.cal-cell[data-cal-date]');
        if (!cell) return;
        const km = parseFloat(cell.dataset.calKm || '0');
        const drv = parseInt(cell.dataset.calDrives || '0', 10);
        const kwh = parseFloat(cell.dataset.calKwh || '0');
        calReadout.textContent = km > 0.1
          ? ui.calDayReadout(cell.dataset.calDate, fmt1(km), drv, fmt1(kwh))
          : ui.calNoDriveDay(cell.dataset.calDate);
      });
    }

    document.querySelectorAll('#tripsList [data-trip-idx]').forEach((el) => {
      el.addEventListener('click', () => {
        const tr = trips[Number(el.dataset.tripIdx)];
        if (tr) openTripDetail(tr);
      });
    });

    if (hm.points && hm.points.length > 0 && window.L) {
      const cLat = hm.center_lat ?? hm.points[0].lat;
      const cLng = hm.center_lng ?? hm.points[0].lng;
      const map = createDarkMap('heatmapBox', [cLat, cLng], 10);
      if (map) {
        const renderer = window.L.canvas({ padding: 0.5 });
        const bounds = [];
        // Draw lowest density first so hotspots glow on top
        const ordered = [...hm.points].sort((a, b) => a.weight - b.weight);
        for (const p of ordered) {
          const w = p.weight;
          const color = w >= 0.78 ? '#EF4444' : w >= 0.52 ? '#F59E0B' : w >= 0.28 ? '#10B981' : '#38BDF8';
          const radius = 3.5 + w * 9.5;
          window.L.circleMarker([p.lat, p.lng], {
            renderer,
            radius,
            stroke: false,
            fillColor: color,
            fillOpacity: 0.16 + w * 0.42,
            interactive: false,
          }).addTo(map);
          if (w >= 0.25 || bounds.length < 40) bounds.push([p.lat, p.lng]);
        }
        if (bounds.length >= 2) {
          map.fitBounds(bounds, { padding: [26, 26], maxZoom: 13 });
        }
        state.maps.push(map);
      }
    }
  }

  function openTripDetail(tr) {
    const ui = t();
    openDrawer(ui.tripDetailTitle(tr.trip_index, fmtDate(tr.start_date)), `${fmtLoc(tr.start_address)} → ${fmtLoc(tr.end_address)}`);
    const body = document.getElementById('drawerBody');
    body.innerHTML = `
      <div class="grid-4">
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.kpiTotalDist)}</div>
          <div class="kpi-value" style="font-size:21px">${fmt1(tr.total_distance_km)} km</div>
          <div class="kpi-hint">${esc(ui.tripLegsBadge(tr.drive_count))}${tr.charge_count > 0 ? ` · ${esc(ui.tripChgBadge(tr.charge_count))}` : ''}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.tripTotalDur)}</div>
          <div class="kpi-value" style="font-size:21px">${fmtDuration(tr.total_duration_min)}</div>
          <div class="kpi-hint">${esc(ui.tripDriveChgDur(fmtDuration(tr.drive_duration_min), tr.charge_duration_min > 0 ? fmtDuration(tr.charge_duration_min) : 0))}</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.efficiency)}</div>
          <div class="kpi-value" style="font-size:21px">${tr.wh_per_km != null ? `${fmtInt(tr.wh_per_km)} Wh/km` : '—'}</div>
          <div class="kpi-hint">${fmt1(tr.energy_used_kwh)} kWh</div>
        </div>
        <div class="kpi-card">
          <div class="kpi-label">${esc(ui.batUsage)}</div>
          <div class="kpi-value" style="font-size:21px">${tr.start_battery ?? '—'}% → ${tr.end_battery ?? '—'}%</div>
          <div class="kpi-hint">${tr.energy_charged_kwh > 0 ? esc(ui.tripChargeAdded(fmt1(tr.energy_charged_kwh))) : ''}</div>
        </div>
      </div>

      <div class="card">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.tripTimelineTitle)}</div>
            <div class="card-sub">${esc(ui.tripTimelineSub)}</div>
          </div>
        </div>
        <div class="trip-timeline">
          ${tr.legs.map((leg, idx) => `
            <div class="trip-leg ${leg.kind === 'charge' ? 'is-charge' : ''}" data-leg-kind="${esc(leg.kind)}" data-leg-id="${leg.id}">
              <div class="trip-leg-dot">${leg.kind === 'charge' ? '⚡' : idx + 1}</div>
              <div class="route-cell">
                <div class="route-line">${esc(leg.title)}</div>
                <div class="route-sub">${fmtDate(leg.start_date)} ${fmtTime(leg.start_date)} → ${fmtTime(leg.end_date)}${leg.charge_type ? ` · ${esc(leg.charge_type)}` : ''}</div>
              </div>
              <div class="cell-right cell-strong">${leg.kind === 'charge' ? `+${fmt1(leg.energy_kwh)} kWh` : `${fmt1(leg.distance_km)} km`}</div>
              <div class="cell-right cell-muted">${fmtDuration(leg.duration_min)}</div>
              <div class="cell-right">
                <div class="soc-delta">${leg.start_battery ?? '—'}% <span class="soc-arrow">→</span> ${leg.end_battery ?? '—'}%</div>
                ${leg.wh_per_km != null ? `<div class="cell-muted">${fmtInt(leg.wh_per_km)} Wh/km</div>` : ''}
              </div>
            </div>
          `).join('')}
        </div>
      </div>
    `;

    body.querySelectorAll('[data-leg-id]').forEach((el) => {
      el.addEventListener('click', () => {
        const id = Number(el.dataset.legId);
        if (el.dataset.legKind === 'charge') openChargeDetail(id);
        else openDriveDetail(id);
      });
    });
  }

  // ==================== TAB 7: DEEP INSIGHTS (#2 Terrain, #3 Drain, #4 TPMS, #7 Firmware & Real Range) ====================
  async function renderInsights() {
    const ui = t();
    const content = document.getElementById('mainContent');
    content.innerHTML = `<div class="loading-state">${esc(ui.loadingInsights)}</div>`;

    const params = new URLSearchParams({ car_id: String(state.carId) });
    if (state.insightsDays > 0) params.set('days', String(state.insightsDays));
    const data = await api(`/api/insights?${params.toString()}`);
    const rr = data.real_range;
    const periodKeys = [30, 90, 365, 0];

    const maxRangeBar = Math.max(rr.real_range_100_km || 0, rr.rated_range_100_km || 0, 100);
    const realPctBar = rr.real_range_100_km != null ? Math.min(100, (rr.real_range_100_km / maxRangeBar) * 100) : 0;
    const ratedPctBar = rr.rated_range_100_km != null ? Math.min(100, (rr.rated_range_100_km / maxRangeBar) * 100) : 0;
    const diffKm = (rr.real_range_100_km != null && rr.rated_range_100_km != null)
      ? Math.round(rr.real_range_100_km - rr.rated_range_100_km)
      : null;

    const wheelName = (w) => ({ fl: ui.fl, fr: ui.fr, rl: ui.rl, rr: ui.rr }[w] || w.toUpperCase());
    let tpmsBannerHtml = '';
    if (data.tpms_history.length > 0) {
      if (data.tpms_alert) {
        const a = data.tpms_alert;
        const msg = a.reason === 'low'
          ? ui.tpmsWarnLow(wheelName(a.wheel), fmt1(a.psi))
          : ui.tpmsWarnImbalance(wheelName(a.wheel), fmt1(a.psi), fmt1(a.peers_avg_psi), fmt1(a.delta_psi));
        tpmsBannerHtml = `<div class="alert-banner"><span>⚠</span><span>${esc(msg)}</span></div>`;
      } else {
        tpmsBannerHtml = `<div class="alert-banner ok"><span>✓</span><span>${esc(ui.tpmsOkMsg)}</span></div>`;
      }
    }

    content.innerHTML = `
      <div class="page-head">
        <div>
          <h1 class="page-title">${esc(ui.insightsTitle)}</h1>
          <p class="page-desc">${esc(ui.insightsDesc)}</p>
        </div>
        <div class="seg-group" id="insightsPeriod">
          ${periodKeys.map((d) => `<button class="seg-btn ${state.insightsDays === d ? 'active' : ''}" data-days="${d}">${esc(ui.periodsInsights[d])}</button>`).join('')}
        </div>
      </div>

      <!-- #7 Real-World Range -->
      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.realRangeTitle)}</div>
            <div class="card-sub">${esc(ui.realRangeSub)}</div>
          </div>
          ${diffKm != null ? `<span class="chip ${diffKm >= 0 ? 'good' : 'warn'}">${esc(diffKm >= 0 ? ui.realRangeDiffPos(diffKm) : ui.realRangeDiffNeg(diffKm))}</span>` : ''}
        </div>
        <div class="range-compare-grid">
          <div class="grid-2">
            <div class="kpi-card" style="background:#000">
              <div class="kpi-label">${esc(ui.realRange100)}</div>
              <div class="kpi-value" style="color:var(--green)">${rr.real_range_100_km != null ? `${fmtInt(rr.real_range_100_km)} km` : '—'}</div>
              <div class="kpi-hint">${rr.recent_wh_per_km != null ? `${fmtInt(rr.recent_wh_per_km)} Wh/km · ${fmt1(rr.current_capacity_kwh)} kWh` : esc(ui.noData)}</div>
            </div>
            <div class="kpi-card" style="background:#000">
              <div class="kpi-label">${esc(ui.realRangeNow)}</div>
              <div class="kpi-value" style="color:var(--blue)">${rr.real_range_now_km != null ? `${fmtInt(rr.real_range_now_km)} km` : '—'}</div>
              <div class="kpi-hint">${rr.current_soc != null ? `%${rr.current_soc} · ${esc(ui.ratedRangeNow)}: ${fmtInt(rr.rated_range_now_km)} km` : ''}</div>
            </div>
          </div>
          <div>
            <div class="range-bar-row">
              <div class="range-bar-meta"><span>${esc(ui.realRange100)}</span><strong>${rr.real_range_100_km != null ? `${fmtInt(rr.real_range_100_km)} km` : '—'}</strong></div>
              <div class="bat-bar-track" style="height:10px"><div class="bat-bar-fill" style="width:${realPctBar}%;background:var(--green)"></div></div>
            </div>
            <div class="range-bar-row" style="margin-bottom:12px">
              <div class="range-bar-meta"><span>${esc(ui.ratedRange100)}</span><strong>${rr.rated_range_100_km != null ? `${fmtInt(rr.rated_range_100_km)} km` : '—'}</strong></div>
              <div class="bat-bar-track" style="height:10px"><div class="bat-bar-fill" style="width:${ratedPctBar}%;background:#52525B"></div></div>
            </div>
            ${rr.recent_wh_per_km != null ? `<div class="plain-note">${ui.realRangeExplain(fmtInt(rr.sample_km), fmtInt(rr.recent_wh_per_km), fmtInt(rr.rated_wh_per_km))}</div>` : ''}
          </div>
        </div>
      </div>

      <!-- #4 TPMS 4-Wheel PSI History -->
      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.tpmsHistTitle)}</div>
            <div class="card-sub">${esc(ui.tpmsHistSub)}</div>
          </div>
          <div class="chart-legend-row">
            <span class="legend-key"><span class="legend-line" style="background:#38BDF8"></span>${esc(ui.fl)}</span>
            <span class="legend-key"><span class="legend-line" style="background:#10B981"></span>${esc(ui.fr)}</span>
            <span class="legend-key"><span class="legend-line" style="background:#F59E0B"></span>${esc(ui.rl)}</span>
            <span class="legend-key"><span class="legend-line" style="background:#A78BFA"></span>${esc(ui.rr)}</span>
          </div>
        </div>
        ${tpmsBannerHtml}
        ${data.tpms_history.length > 0
          ? '<div class="chart-wrap"><canvas id="tpmsTrendChart"></canvas></div>'
          : `<div class="empty-state">${esc(ui.tpmsEmpty)}</div>`}
      </div>

      <!-- #2 Terrain & Grade Efficiency -->
      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.terrainTitle)}</div>
            <div class="card-sub">${esc(ui.terrainSub)}</div>
          </div>
        </div>
        ${data.terrain_efficiency.length > 0 ? `
          <div class="grid-3" style="margin-bottom:16px">
            ${data.terrain_efficiency.map((tb) => {
              const color = tb.bucket === 'uphill' ? 'var(--amber)' : tb.bucket === 'downhill' ? 'var(--green)' : 'var(--blue)';
              return `
                <div class="kpi-card" style="background:#000">
                  <div class="kpi-label">${esc(ui.terrainLabels[tb.bucket] || tb.bucket)}</div>
                  <div class="kpi-value" style="color:${color}">${fmtInt(tb.wh_per_km)} Wh/km</div>
                  <div class="kpi-hint">${esc(ui.terrainMeta(fmtInt(tb.total_km), fmtInt(tb.drives), fmtInt(tb.avg_speed_kmh)))}</div>
                  <div class="kpi-hint">${esc(ui.terrainElevMeta(fmtInt(tb.total_ascent_m), fmtInt(tb.total_descent_m)))}</div>
                </div>
              `;
            }).join('')}
          </div>
          <div class="chart-wrap sm"><canvas id="terrainChart"></canvas></div>
        ` : `<div class="empty-state">${esc(ui.noData)}</div>`}
      </div>

      <!-- #3 Park, Sleep & Sentry Drain Breakdown -->
      <div class="card" style="margin-bottom:16px">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.drainBreakTitle)}</div>
            <div class="card-sub">${esc(ui.drainBreakSub)}</div>
          </div>
          <span class="chip">${fmtInt(data.drain.total_sessions)} · ${fmt1(data.drain.total_kwh)} kWh</span>
        </div>
        <div class="grid-3" style="margin-bottom:16px">
          ${data.drain.buckets.map((b) => {
            const color = b.mode === 'asleep' ? 'var(--purple)' : b.mode === 'mixed' ? 'var(--blue)' : 'var(--amber)';
            return `
              <div class="kpi-card" style="background:#000">
                <div class="kpi-label">${esc(ui.drainModes[b.mode] || b.mode)}</div>
                <div class="kpi-value" style="font-size:22px;color:${color}">${b.sessions > 0 ? esc(ui.drainPctDay(fmt1(b.avg_pct_per_day))) : '—'}</div>
                <div class="kpi-hint">${esc(ui.drainSessionMeta(fmtInt(b.sessions), fmtInt(b.total_hours), fmt1(b.total_kwh), fmtInt(b.avg_power_w)))}</div>
                <div class="kpi-hint">${esc(ui.drainModeHint[b.mode] || '')}</div>
              </div>
            `;
          }).join('')}
        </div>
        ${data.drain.events.length > 0 ? `
          <div class="list-head drain-row">
            <div>${esc(ui.colParkPeriod)}</div>
            <div>${esc(ui.colDrainMode)}</div>
            <div class="cell-right">${esc(ui.colDur)}</div>
            <div class="cell-right">${esc(ui.colBatLoss)}</div>
            <div class="cell-right">${esc(ui.colDrainRate)}</div>
            <div class="cell-right">${esc(ui.colAvgPow)}</div>
          </div>
          <div class="data-list">
            ${data.drain.events.slice(0, 12).map((ev) => `
              <div class="row-item static drain-row">
                <div>
                  <div class="date-main">${fmtDate(ev.start_date)} ${fmtTime(ev.start_date)}</div>
                  <div class="date-sub">→ ${fmtDate(ev.end_date)} ${fmtTime(ev.end_date)}</div>
                </div>
                <div><span class="drain-mode-badge ${esc(ev.mode)}">${esc(ui.drainModes[ev.mode] || ev.mode)}</span></div>
                <div class="cell-right cell-strong">${fmt1(ev.duration_hours)} ${ui.hrUnit}</div>
                <div class="cell-right cell-strong" style="color:${ev.soc_diff >= 3 ? 'var(--red)' : 'var(--text)'}">-${ev.soc_diff}%</div>
                <div class="cell-right cell-muted">-${fmt1(ev.pct_per_day)}%/g</div>
                <div class="cell-right cell-muted">${ev.avg_power_w != null ? `${fmtInt(ev.avg_power_w)} W` : '—'}</div>
              </div>
            `).join('')}
          </div>
        ` : `<div class="empty-state">${esc(ui.noDrainData)}</div>`}
      </div>

      <!-- #7 Software Update History + Consumption per Firmware -->
      <div class="card">
        <div class="card-header">
          <div>
            <div class="card-title">${esc(ui.fwEffTitle)}</div>
            <div class="card-sub">${esc(ui.fwEffSub)}</div>
          </div>
        </div>
        ${data.firmware_stats.length > 0 ? `
          <div class="list-head fw-row">
            <div>${esc(ui.colFwVer)}</div>
            <div>${esc(ui.colFwDate)}</div>
            <div class="cell-right">${esc(ui.colFwDist)}</div>
            <div class="cell-right">${esc(ui.colFwEff)}</div>
            <div class="cell-right">${esc(ui.colFwTemp)}</div>
            <div class="cell-right">${esc(ui.colFwDur)}</div>
          </div>
          <div class="data-list">
            ${data.firmware_stats.map((fw) => `
              <div class="row-item static fw-row">
                <div><span class="badge badge-ver">v${esc(fw.version)}</span></div>
                <div class="date-main">${fmtDate(fw.start_date)}</div>
                <div class="cell-right cell-strong">${fmtInt(fw.distance_km)} km</div>
                <div class="cell-right cell-strong" style="color:${fw.wh_per_km != null && fw.wh_per_km <= 165 ? 'var(--green)' : 'var(--text)'}">${fw.wh_per_km != null ? `${fmtInt(fw.wh_per_km)} Wh/km` : '—'}</div>
                <div class="cell-right cell-muted">${fw.avg_temp_c != null ? `${fmt1(fw.avg_temp_c)}°C` : '—'}</div>
                <div class="cell-right cell-muted">${fw.duration_min != null && fw.duration_min > 0 ? `${fw.duration_min} ${ui.minUnit}` : '—'}</div>
              </div>
            `).join('')}
          </div>
        ` : `<div class="empty-state">${esc(ui.noUpdates)}</div>`}
      </div>
    `;

    document.querySelectorAll('#insightsPeriod .seg-btn').forEach((b) => {
      b.addEventListener('click', () => {
        state.insightsDays = Number(b.dataset.days);
        renderInsights();
      });
    });

    if (window.Chart) {
      if (data.tpms_history.length > 0) {
        const ctx = document.getElementById('tpmsTrendChart').getContext('2d');
        state.charts.push(
          new Chart(ctx, {
            type: 'line',
            data: {
              labels: data.tpms_history.map((p) => p.date),
              datasets: [
                { label: ui.fl, data: data.tpms_history.map((p) => p.fl_psi), borderColor: '#38BDF8', tension: 0.25, pointRadius: 1.5, pointHoverRadius: 5, borderWidth: 2, spanGaps: true },
                { label: ui.fr, data: data.tpms_history.map((p) => p.fr_psi), borderColor: '#10B981', tension: 0.25, pointRadius: 1.5, pointHoverRadius: 5, borderWidth: 2, spanGaps: true },
                { label: ui.rl, data: data.tpms_history.map((p) => p.rl_psi), borderColor: '#F59E0B', tension: 0.25, pointRadius: 1.5, pointHoverRadius: 5, borderWidth: 2, spanGaps: true },
                { label: ui.rr, data: data.tpms_history.map((p) => p.rr_psi), borderColor: '#A78BFA', tension: 0.25, pointRadius: 1.5, pointHoverRadius: 5, borderWidth: 2, spanGaps: true },
              ],
            },
            options: {
              responsive: true,
              maintainAspectRatio: false,
              interaction: { mode: 'index', intersect: false, axis: 'x' },
              plugins: {
                legend: { display: false },
                tooltip: {
                  callbacks: {
                    label: (item) => `${item.dataset.label}: ${fmt1(item.parsed.y)} psi`,
                    afterBody: (items) => {
                      const pt = data.tpms_history[items[0].dataIndex];
                      return pt.outside_temp != null ? [ui.ttOutsideTemp(fmt1(pt.outside_temp))] : [];
                    },
                  },
                },
              },
              scales: {
                y: { ticks: { callback: (v) => `${v} psi` } },
                x: { ticks: { maxTicksLimit: 8 }, grid: { display: false } },
              },
            },
          })
        );
      }

      if (data.terrain_efficiency.length > 0) {
        const ctx = document.getElementById('terrainChart').getContext('2d');
        state.charts.push(
          new Chart(ctx, {
            type: 'bar',
            data: {
              labels: data.terrain_efficiency.map((tb) => ui.terrainLabels[tb.bucket] || tb.bucket),
              datasets: [{
                label: 'Wh/km',
                data: data.terrain_efficiency.map((tb) => Math.round(tb.wh_per_km)),
                backgroundColor: data.terrain_efficiency.map((tb) =>
                  tb.bucket === 'uphill' ? 'rgba(245,158,11,0.82)' : tb.bucket === 'downhill' ? 'rgba(16,185,129,0.82)' : 'rgba(56,189,248,0.82)'
                ),
                borderRadius: 8,
                barPercentage: 0.55,
              }],
            },
            options: {
              responsive: true,
              maintainAspectRatio: false,
              plugins: {
                legend: { display: false },
                tooltip: {
                  callbacks: {
                    label: (item) => {
                      const tb = data.terrain_efficiency[item.dataIndex];
                      return ui.ttConsDetail(fmtInt(tb.wh_per_km), fmt1(tb.wh_per_km / 10));
                    },
                    afterLabel: (item) => {
                      const tb = data.terrain_efficiency[item.dataIndex];
                      return ui.terrainMeta(fmtInt(tb.total_km), fmtInt(tb.drives), fmtInt(tb.avg_speed_kmh));
                    },
                  },
                },
              },
              scales: {
                y: { ticks: { callback: (v) => `${v} Wh/km` } },
                x: { grid: { display: false } },
              },
            },
          })
        );
      }
    }
  }

  // ==================== TAB 8: LIVE DRIVE / KIOSK COCKPIT (#8b) ====================
  function updateLivePowerMeter(kw) {
    const fill = document.getElementById('livePowerFill');
    const hint = document.getElementById('livePowerHint');
    const val = document.getElementById('livePowerVal');
    const ui = t();
    const p = kw == null || isNaN(kw) ? 0 : Math.round(kw);
    if (val) {
      val.innerHTML = `${p > 0 ? `+${p}` : p}<span class="live-gauge-unit">kW</span>`;
      val.style.color = p < 0 ? 'var(--green)' : p > 120 ? 'var(--amber)' : 'var(--text)';
    }
    if (hint) {
      hint.textContent = p < 0 ? ui.liveRegenLbl : p > 0 ? ui.liveDrawLbl : ui.liveIdleLbl;
    }
    if (fill) {
      if (p < 0) {
        const w = Math.min(50, (Math.abs(p) / 85) * 50);
        fill.style.left = `${50 - w}%`;
        fill.style.width = `${w}%`;
        fill.style.background = '#10B981';
      } else {
        const w = Math.min(50, (p / 250) * 50);
        fill.style.left = '50%';
        fill.style.width = `${w}%`;
        fill.style.background = p > 120 ? '#F59E0B' : '#38BDF8';
      }
    }
  }

  function updateLiveGear(gear) {
    const g = (gear || 'P').toUpperCase();
    document.querySelectorAll('#liveGearStrip .gear-item').forEach((el) => {
      el.classList.toggle('active', el.dataset.gear === g);
    });
  }

  async function renderLive() {
    const ui = t();
    const content = document.getElementById('mainContent');
    content.innerHTML = `<div class="loading-state">${esc(ui.loadingLive)}</div>`;

    const data = await api(`/api/live?car_id=${state.carId}`);
    const lv = data.live;
    const drv = data.active_drive;
    const gear = (data.shift_state || (lv.state === 'driving' ? 'D' : 'P')).toUpperCase();
    const mqttOn = Boolean(state.bootstrap?.db_stats?.mqtt_connected);

    content.innerHTML = `
      <div class="live-shell" id="liveCockpit">
        <div class="page-head" style="margin-bottom:4px">
          <div>
            <h1 class="page-title">${esc(ui.liveTitle)}</h1>
            <p class="page-desc">${esc(ui.liveDesc)}</p>
          </div>
          <div class="filter-bar">
            <span class="state-badge ${esc(lv.state)}" id="liveStateBadge">
              <span class="status-dot ${esc(lv.state)}"></span>
              <span>${esc(stateLabel(lv.state))}</span>
            </span>
            <div class="gear-strip" id="liveGearStrip">
              ${['P', 'R', 'N', 'D'].map((g) => `<span class="gear-item ${gear === g ? 'active' : ''}" data-gear="${g}">${g}</span>`).join('')}
            </div>
            <span class="chip ${mqttOn ? 'good' : ''}"><span class="live-dot ${mqttOn ? 'on' : ''}"></span><span>${esc(mqttOn ? ui.liveMqttOn : ui.liveMqttOff)}</span></span>
            <button class="ghost-btn" id="liveFsBtn" type="button">⛶ ${esc(ui.liveFullscreen)}</button>
          </div>
        </div>

        <div class="card" style="padding:12px">
          <div class="card-header" style="margin:0 4px 10px">
            <div class="card-sub" id="liveLocLabel" style="margin:0;color:var(--text)">${esc(lv.location_name || (lv.latitude ? `${lv.latitude.toFixed(4)}, ${lv.longitude.toFixed(4)}` : ui.noLocation))}</div>
            ${drv ? `<span class="chip ${drv.is_ongoing ? 'info' : ''}">${esc(drv.is_ongoing ? ui.liveOngoingBadge : ui.liveLastDriveBadge)}</span>` : ''}
          </div>
          ${lv.latitude != null && lv.longitude != null
            ? '<div class="map-box live-map-box" id="liveMapBox"></div>'
            : `<div class="empty-state">${esc(ui.noLocation)}</div>`}
        </div>

        <div class="grid-4">
          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.liveSpeed)}</div>
            <div class="live-gauge-val" id="liveSpeedVal">${fmtInt(lv.speed_kmh ?? 0)}<span class="live-gauge-unit">${esc(ui.speedUnit)}</span></div>
            <div class="kpi-hint">${lv.elevation != null ? esc(ui.altitudeM(fmtInt(lv.elevation))) : ''}</div>
          </div>

          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.livePower)}</div>
            <div class="live-gauge-val" id="livePowerVal">${fmtInt(lv.power_kw ?? 0)}<span class="live-gauge-unit">kW</span></div>
            <div class="power-meter-track">
              <div class="power-meter-zero"></div>
              <div class="power-meter-fill" id="livePowerFill"></div>
            </div>
            <div class="kpi-hint" id="livePowerHint" style="margin-top:6px">—</div>
          </div>

          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.liveBatCard)}</div>
            <div class="live-gauge-val" id="liveSocVal" style="color:${batColor(lv.battery_level)}">${lv.battery_level ?? '—'}<span class="live-gauge-unit">%</span></div>
            <div class="kpi-hint" id="liveRangeSub">
              ${data.real_range_now_km != null ? esc(ui.liveRealEst(fmtInt(data.real_range_now_km))) : ''}
              ${lv.range_km != null ? ` · ${esc(ui.liveRatedEst(fmtInt(lv.range_km)))}` : ''}
            </div>
          </div>

          <div class="kpi-card">
            <div class="kpi-label">${esc(ui.liveTripCard)}</div>
            <div class="live-gauge-val" style="font-size:34px;padding-top:6px">${drv ? `${fmt1(drv.distance_km)}<span class="live-gauge-unit">km</span>` : '—'}</div>
            <div class="kpi-hint">${drv ? `${fmtDuration(drv.duration_min)}${drv.start_address ? ` · ${esc(drv.start_address)}` : ''}` : esc(ui.liveNoTrip)}</div>
          </div>
        </div>

        <div class="card">
          <div class="card-header" style="margin-bottom:12px">
            <div class="card-title">${esc(ui.liveEnvTitle)}</div>
            <div class="chips-row">
              <span class="chip">${esc(ui.outside)}: <strong id="liveOutsideTemp">${lv.outside_temp != null ? `${fmt1(lv.outside_temp)}°C` : '—'}</strong></span>
              <span class="chip">${esc(ui.cabin)}: <strong id="liveInsideTemp">${lv.inside_temp != null ? `${fmt1(lv.inside_temp)}°C` : '—'}</strong></span>
              ${lv.is_climate_on ? `<span class="chip info">${esc(ui.climateOn)}</span>` : ''}
              ${lv.sentry_mode ? `<span class="chip warn">${esc(ui.sentryOn)}</span>` : ''}
              ${lv.locked != null ? `<span class="chip ${lv.locked ? 'good' : 'warn'}">${esc(lv.locked ? ui.locked : ui.unlocked)}</span>` : ''}
            </div>
          </div>
          <div class="grid-4">
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.fl)}</span><span class="tpms-val" id="liveTpmsFl">${fmtPsi(lv.tpms_fl)}</span></div>
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.fr)}</span><span class="tpms-val" id="liveTpmsFr">${fmtPsi(lv.tpms_fr)}</span></div>
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.rl)}</span><span class="tpms-val" id="liveTpmsRl">${fmtPsi(lv.tpms_rl)}</span></div>
            <div class="tpms-cell"><span class="tpms-pos">${esc(ui.rr)}</span><span class="tpms-val" id="liveTpmsRr">${fmtPsi(lv.tpms_rr)}</span></div>
          </div>
        </div>
      </div>
    `;

    updateLivePowerMeter(lv.power_kw ?? 0);

    const fsBtn = document.getElementById('liveFsBtn');
    const cockpit = document.getElementById('liveCockpit');
    if (fsBtn && cockpit) {
      fsBtn.addEventListener('click', async () => {
        try {
          if (!document.fullscreenElement) {
            await cockpit.requestFullscreen();
            fsBtn.textContent = `✕ ${ui.liveExitFullscreen}`;
          } else {
            await document.exitFullscreen();
            fsBtn.textContent = `⛶ ${ui.liveFullscreen}`;
          }
          setTimeout(() => { state.liveCtx?.map?.invalidateSize(); }, 250);
        } catch {}
      });
    }

    if (lv.latitude != null && lv.longitude != null && window.L) {
      const map = createDarkMap('liveMapBox', [lv.latitude, lv.longitude], 15);
      if (map) {
        const pathPts = (drv && drv.path && drv.path.length >= 2) ? drv.path : [[lv.latitude, lv.longitude]];
        const poly = window.L.polyline(pathPts, { color: '#38BDF8', weight: 3.5, opacity: 0.9 }).addTo(map);
        const icon = window.L.divIcon({ className: 'live-pulse-marker', iconSize: [16, 16], iconAnchor: [8, 8] });
        const marker = window.L.marker([lv.latitude, lv.longitude], { icon }).addTo(map);
        if (pathPts.length >= 2 && (!drv || !drv.is_ongoing)) {
          map.fitBounds(poly.getBounds(), { padding: [26, 26], maxZoom: 15 });
        }
        state.maps.push(map);
        state.liveCtx = {
          map,
          marker,
          poly,
          lat: lv.latitude,
          lng: lv.longitude,
          realRange100: data.real_range_100_km,
        };
      }
    }
  }

  // ==================== MODAL HELPERS ====================
  function openDrawer(eyebrow, title) {
    destroyDrawerVisuals();
    document.getElementById('drawerEyebrow').textContent = eyebrow;
    document.getElementById('drawerTitle').textContent = title;
    document.getElementById('drawerBackdrop').classList.add('open');
    document.getElementById('detailDrawer').classList.add('open');
    document.getElementById('detailDrawer').setAttribute('aria-hidden', 'false');
    document.body.style.overflow = 'hidden';
  }
  function closeDrawer() {
    document.getElementById('drawerBackdrop').classList.remove('open');
    document.getElementById('detailDrawer').classList.remove('open');
    document.getElementById('detailDrawer').setAttribute('aria-hidden', 'true');
    document.body.style.overflow = '';
    setTimeout(destroyDrawerVisuals, 260);
  }

  // ==================== NAVIGATION & LIVE STREAM ====================
  function switchTab(tab) {
    state.tab = tab;
    document.querySelectorAll('[data-tab]').forEach((el) => {
      el.classList.toggle('active', el.dataset.tab === tab);
    });
    loadCurrentTab();
  }

  async function loadCurrentTab() {
    if (!state.carId) return;
    destroyMainVisuals();
    try {
      if (state.tab === 'overview') await renderOverview();
      else if (state.tab === 'drives') await renderDrives(false);
      else if (state.tab === 'charges') await renderCharges(false);
      else if (state.tab === 'battery') await renderBattery();
      else if (state.tab === 'stats') await renderStats();
      else if (state.tab === 'trips') await renderTrips();
      else if (state.tab === 'insights') await renderInsights();
      else if (state.tab === 'live') await renderLive();
    } catch (e) {
      document.getElementById('mainContent').innerHTML =
        `<div class="empty-state">${esc(t().loadError)}: ${esc(e.message)}</div>`;
    }
  }

  function connectStream() {
    if (state.sse) state.sse.close();
    const sse = new EventSource('/api/stream');
    state.sse = sse;

    sse.addEventListener('telemetry', (ev) => {
      try {
        const upd = JSON.parse(ev.data);
        const car = state.bootstrap?.cars.find((c) => c.id === upd.car_id);
        if (car) {
          if (upd.field === 'state') car.state = upd.value;
          if (upd.field === 'battery_level') {
            const n = parseInt(upd.value, 10);
            if (!isNaN(n)) car.battery_level = n;
          }
          renderCarSwitcher();
        }
        if (state.tab === 'overview' && upd.car_id === state.carId) {
          if (upd.field === 'battery_level') {
            const n = parseInt(upd.value, 10);
            if (!isNaN(n)) {
              const socEl = document.getElementById('heroSoc');
              const barEl = document.getElementById('heroBatBar');
              if (socEl) socEl.innerHTML = `${n}<span class="soc-unit">%</span>`;
              if (barEl) { barEl.style.width = `${n}%`; barEl.style.background = batColor(n); }
            }
          }
          if (upd.field === 'rated_battery_range_km' || upd.field === 'ideal_battery_range_km') {
            const pref = state.bootstrap?.settings.preferred_range === 'ideal' ? 'ideal_battery_range_km' : 'rated_battery_range_km';
            if (upd.field === pref) {
              const f = parseFloat(upd.value);
              const rngEl = document.getElementById('heroRange');
              if (!isNaN(f) && rngEl) rngEl.textContent = `${fmtInt(f)} km`;
            }
          }
          if (upd.field === 'state') {
            const badge = document.getElementById('heroStateBadge');
            if (badge) {
              badge.className = `state-badge ${esc(upd.value)}`;
              badge.innerHTML = `<span class="status-dot ${esc(upd.value)}"></span><span>${esc(stateLabel(upd.value))}</span>`;
            }
          }
          const tpmsMap = {
            tpms_pressure_fl: 'tpmsFl',
            tpms_pressure_fr: 'tpmsFr',
            tpms_pressure_rl: 'tpmsRl',
            tpms_pressure_rr: 'tpmsRr',
          };
          if (tpmsMap[upd.field]) {
            const f = parseFloat(upd.value);
            const el = document.getElementById(tpmsMap[upd.field]);
            if (!isNaN(f) && el) el.textContent = fmtPsi(f);
          }
        }
        if (state.tab === 'live' && upd.car_id === state.carId) {
          const ui = t();
          if (upd.field === 'speed') {
            const n = parseInt(upd.value, 10);
            const el = document.getElementById('liveSpeedVal');
            if (!isNaN(n) && el) el.innerHTML = `${fmtInt(n)}<span class="live-gauge-unit">${esc(ui.speedUnit)}</span>`;
          }
          if (upd.field === 'power') {
            const n = parseInt(upd.value, 10);
            if (!isNaN(n)) updateLivePowerMeter(n);
          }
          if (upd.field === 'shift_state') {
            updateLiveGear(upd.value);
          }
          if (upd.field === 'state') {
            const badge = document.getElementById('liveStateBadge');
            if (badge) {
              badge.className = `state-badge ${esc(upd.value)}`;
              badge.innerHTML = `<span class="status-dot ${esc(upd.value)}"></span><span>${esc(stateLabel(upd.value))}</span>`;
            }
          }
          if (upd.field === 'battery_level') {
            const n = parseInt(upd.value, 10);
            const el = document.getElementById('liveSocVal');
            if (!isNaN(n) && el) {
              el.innerHTML = `${n}<span class="live-gauge-unit">%</span>`;
              el.style.color = batColor(n);
              if (state.liveCtx?.realRange100) {
                const sub = document.getElementById('liveRangeSub');
                if (sub) sub.textContent = ui.liveRealEst(fmtInt(state.liveCtx.realRange100 * n / 100));
              }
            }
          }
          if (upd.field === 'outside_temp') {
            const f = parseFloat(upd.value);
            const el = document.getElementById('liveOutsideTemp');
            if (!isNaN(f) && el) el.textContent = `${fmt1(f)}°C`;
          }
          if (upd.field === 'inside_temp') {
            const f = parseFloat(upd.value);
            const el = document.getElementById('liveInsideTemp');
            if (!isNaN(f) && el) el.textContent = `${fmt1(f)}°C`;
          }
          const liveTpmsMap = {
            tpms_pressure_fl: 'liveTpmsFl',
            tpms_pressure_fr: 'liveTpmsFr',
            tpms_pressure_rl: 'liveTpmsRl',
            tpms_pressure_rr: 'liveTpmsRr',
          };
          if (liveTpmsMap[upd.field]) {
            const f = parseFloat(upd.value);
            const el = document.getElementById(liveTpmsMap[upd.field]);
            if (!isNaN(f) && el) el.textContent = fmtPsi(f);
          }
          if ((upd.field === 'latitude' || upd.field === 'longitude') && state.liveCtx) {
            const f = parseFloat(upd.value);
            if (!isNaN(f)) {
              if (upd.field === 'latitude') state.liveCtx.lat = f;
              else state.liveCtx.lng = f;
              if (state.liveCtx.lat != null && state.liveCtx.lng != null) {
                const pt = [state.liveCtx.lat, state.liveCtx.lng];
                state.liveCtx.marker.setLatLng(pt);
                state.liveCtx.poly.addLatLng(pt);
                state.liveCtx.map.panTo(pt, { animate: true });
              }
            }
          }
        }
      } catch {}
    });
  }

  async function doLogout() {
    await fetch('/api/logout', { method: 'POST', credentials: 'same-origin' });
    window.location.href = '/login';
  }

  async function init() {
    applyStaticI18n();

    document.querySelectorAll('#langSwitch .lang-btn').forEach((btn) => {
      btn.addEventListener('click', () => {
        const next = btn.dataset.lang;
        if (next !== state.lang) {
          state.lang = next;
          localStorage.setItem('tm_lang', next);
          applyStaticI18n();
          renderCarSwitcher();
          loadCurrentTab();
        }
      });
    });

    document.querySelectorAll('[data-tab]').forEach((btn) =>
      btn.addEventListener('click', () => switchTab(btn.dataset.tab))
    );
    document.getElementById('drawerClose')?.addEventListener('click', closeDrawer);
    document.getElementById('drawerBackdrop')?.addEventListener('click', closeDrawer);
    document.addEventListener('keydown', (e) => { if (e.key === 'Escape') closeDrawer(); });
    document.getElementById('logoutBtnDesktop')?.addEventListener('click', doLogout);
    document.getElementById('logoutBtnMobile')?.addEventListener('click', doLogout);

    document.getElementById('refreshBtn')?.addEventListener('click', async () => {
      const btn = document.getElementById('refreshBtn');
      btn.classList.add('spinning');
      try {
        state.bootstrap = await api('/api/bootstrap');
        renderCarSwitcher();
        await loadCurrentTab();
      } finally {
        setTimeout(() => btn.classList.remove('spinning'), 300);
      }
    });

    try {
      state.bootstrap = await api('/api/bootstrap');
      const saved = Number(localStorage.getItem('tm_car_id'));
      const valid = state.bootstrap.cars.find((c) => c.id === saved);
      state.carId = valid ? valid.id : state.bootstrap.cars[0]?.id;

      renderCarSwitcher();
      connectStream();
      await loadCurrentTab();
    } catch (e) {
      document.getElementById('mainContent').innerHTML =
        `<div class="empty-state">${esc(t().initError)}: ${esc(e.message)}</div>`;
    }
  }

  init();
})();
