//! Настройки мода 1-в-1 с `YandexMusicModClient` (`5.84.1`):
//! при первом запуске автоматически импортируются (только чтение) из
//! `%APPDATA%\YandexMusic\config.json` (`modFeatures.*`) и сохраняются отдельно
//! в `%APPDATA%\ym-gpui\mod_settings.json`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ModSettings {
    // --- Стандартные настройки 5.84.1 ---
    /// Офлайн-режим (слушать скачанное без интернета).
    pub offline_mode: bool,
    /// Показывать раздел «Детям» в навигации.
    pub show_kids_section: bool,

    // --- vibeAnimationEnhancement ---
    /// Целевой FPS анимации волны (`15..=144`, по умолчанию `60`).
    pub max_fps: u32,
    /// Разрешение рендера холста (`325`, `420`, `520`, `650` px).
    pub canvas_resolution: usize,
    /// Масштаб отображения волны в процентах (`60..=180`, по умолчанию `105` — 1-в-1 с 5.84.1).
    pub scale_percent: u32,
    /// Однократная миграция старого дефолта `scale_percent = 165` к точному масштабу 5.84.1 (`105`).
    #[serde(default)]
    pub scale_calibrated: bool,
    /// `intensityCoefficient` из мода (`0.5..=5.0`, у Оскара в 5.84.1: `2.5`).
    pub intensity_coefficient: f32,
    /// `useDynamicEnergy` из мода (у Оскара: `true`).
    pub use_dynamic_energy: bool,
    /// `smoothDynamicEnergy` из мода (у Оскара: `true`).
    pub smooth_dynamic_energy: bool,
    /// `smoothDynamicEnergyCoefficient` из мода (`0.05..=1.0`, у Оскара: `0.2`).
    pub smooth_dynamic_energy_coefficient: f32,
    /// `playOnAnyEntity` из мода (у Оскара: `true`).
    pub play_on_any_entity: bool,
    /// `disableRendering` из мода (у Оскара: `false`).
    pub disable_rendering: bool,
    /// `autoLaunchOnAppStartup`: запускать последний трек при старте приложения.
    pub auto_launch_on_app_startup: bool,
    /// `enableEndlessMusic`: запускать волну после окончания очереди.
    pub enable_endless_music: bool,

    // --- playerBarEnhancement ---
    /// `whitePlayButton`: белая кнопка Play/Pause (`true`) или жёлтая (`false`).
    pub white_play_button: bool,
    /// `showDislikeButton`: поменять местами Дизлайк и Лайк.
    pub show_dislike_button: bool,
    /// `showRepeatButtonOnVibe`: показывать кнопку повтора в Моей Волне.
    pub show_repeat_button_on_vibe: bool,
    /// `disablePerTrackColors`: отключить окраску плеер-бара в цвет обложки.
    pub disable_per_track_colors: bool,
    /// `showCodecInsteadOfQualityMark`: показывать `FLAC` / `MP3 320` вместо `HQ+`.
    pub show_codec_instead_of_quality: bool,
    /// `alwaysShowPlayerTimestamps`: всегда показывать текущее время и длительность в плеер-баре.
    pub always_show_timestamps: bool,
    /// `alwaysWideBar`: всегда расширенная панель плеера.
    pub always_wide_bar: bool,
    /// `invertSliderOnScrollDelta`: инвертировать направление колеса мыши на громкости.
    pub invert_scroll_volume: bool,
    /// Фирменный полноэкранный плеер со свечением Моей волны за обложкой (`false` = классический 5.84.1).
    pub fullscreen_vibe_glow: bool,

    // --- discordRPC ---
    /// `statusDisplayType`: 0 = Платформа, 1 = Артист, 2 = Трек.
    pub discord_status_display_type: u8,
    /// Локализация платформы в статусе: `false` = Английский, `true` = Русский.
    pub discord_platform_ru: bool,
    /// `showAlbum`: отображать название альбома в статусе.
    pub discord_show_album: bool,
    /// `showVersion`: отображать версию трека в статусе.
    pub discord_show_version: bool,
    /// `showSmallIcon`: отображать маленькую иконку статуса (Playing / Paused).
    pub discord_show_small_icon: bool,
    /// `showButtons`: отображать кнопки-ссылки в статусе.
    pub discord_show_buttons: bool,
    /// `overrideDeepLinksExperiment`: использовать веб-ссылку вместо глубокой ссылки.
    pub discord_override_deep_links: bool,
    /// `showGitHubButton`: отображать кнопку на GitHub мода.
    pub discord_show_github_button: bool,
    /// `afkTimeout`: таймер бездействия в минутах (`0..=60`, `0` — выкл.).
    pub discord_afk_timeout_mins: u32,
    /// `reconnectInterval`: интервал повторного подключения в секундах (`0..=120`, `0` — выкл.).
    pub discord_reconnect_interval_secs: u32,

    // --- windowBehavior ---
    /// `startupPage`: `"/"`, `"/search"`, `"/non-music"`, `"/collection"`.
    pub startup_page: String,
    /// `saveWindowDimensionsOnRestart`: сохранять размер окна при перезапуске.
    pub save_window_dimensions: bool,
    /// `saveWindowPositionOnRestart`: сохранять положение окна при перезапуске.
    pub save_window_position: bool,
    /// `minimizeToTrayOnWindowClose`: сворачивать в трей при закрытии.
    pub minimize_to_tray_on_close: bool,

    // --- globalShortcuts & System ---
    /// `globalShortcuts.enable`: глобальные медиа-клавиши Windows.
    pub global_shortcuts_enabled: bool,
    /// `preventDisplaySleep`: предотвращать отключение монитора при воспроизведении.
    pub prevent_display_sleep: bool,
    /// `autoLaunchOnSystemStartup`: запускать при старте Windows.
    pub auto_launch_on_system_startup: bool,
    /// `startMinimized`: запускать свёрнутым в трей.
    pub start_minimized: bool,

    // --- downloader ---
    /// `useMP3`: скачивать только в MP3 (иначе FLAC при наличии).
    pub downloader_use_mp3: bool,
    /// `useSyncLyrics`: записывать синхронный текст трека в метаданные (если поддерживается).
    pub downloader_use_sync_lyrics: bool,
}

impl Default for ModSettings {
    fn default() -> Self {
        Self {
            offline_mode: false,
            show_kids_section: false,
            max_fps: 60,
            canvas_resolution: 420,
            scale_percent: 105,
            scale_calibrated: true,
            intensity_coefficient: 2.5,
            use_dynamic_energy: true,
            smooth_dynamic_energy: true,
            smooth_dynamic_energy_coefficient: 0.2,
            play_on_any_entity: true,
            disable_rendering: false,
            auto_launch_on_app_startup: false,
            enable_endless_music: true,
            white_play_button: true,
            show_dislike_button: true,
            show_repeat_button_on_vibe: true,
            disable_per_track_colors: false,
            show_codec_instead_of_quality: false,
            always_show_timestamps: false,
            always_wide_bar: false,
            invert_scroll_volume: true,
            fullscreen_vibe_glow: false,
            discord_status_display_type: 0,
            discord_platform_ru: false,
            discord_show_album: true,
            discord_show_version: true,
            discord_show_small_icon: false,
            discord_show_buttons: true,
            discord_override_deep_links: false,
            discord_show_github_button: true,
            discord_afk_timeout_mins: 15,
            discord_reconnect_interval_secs: 30,
            startup_page: "/".to_string(),
            save_window_dimensions: true,
            save_window_position: false,
            minimize_to_tray_on_close: true,
            global_shortcuts_enabled: true,
            prevent_display_sleep: true,
            auto_launch_on_system_startup: false,
            start_minimized: false,
            downloader_use_mp3: false,
            downloader_use_sync_lyrics: true,
        }
    }
}

impl ModSettings {
    pub fn own_path() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(appdata).join("ym-gpui").join("mod_settings.json"))
    }

    fn yandex_mod_config_path() -> Option<PathBuf> {
        let appdata = std::env::var_os("APPDATA")?;
        Some(PathBuf::from(appdata).join("YandexMusic").join("config.json"))
    }

    /// Загрузить из `%APPDATA%\ym-gpui\mod_settings.json`, либо при первом запуске
    /// прочитать текущие настройки мода из `%APPDATA%\YandexMusic\config.json` (read-only).
    pub fn load() -> Self {
        if let Some(path) = Self::own_path() {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let text = text.trim_start_matches('\u{feff}');
                if let Ok(mut parsed) = serde_json::from_str::<ModSettings>(text) {
                    if !parsed.scale_calibrated {
                        if parsed.scale_percent >= 150 {
                            parsed.scale_percent = 105;
                        }
                        parsed.scale_calibrated = true;
                        parsed.clamp();
                        parsed.save();
                        return parsed;
                    }
                    parsed.clamp();
                    return parsed;
                }
            }
        }
        let mut s = Self::import_from_yandex_mod().unwrap_or_default();
        s.clamp();
        s.save();
        s
    }

    pub fn save(&self) {
        let Some(path) = Self::own_path() else { return };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(path, json);
        }
    }

    pub fn clamp(&mut self) {
        self.max_fps = self.max_fps.clamp(15, 144);
        self.canvas_resolution = match self.canvas_resolution {
            0..=370 => 325,
            371..=470 => 420,
            471..=580 => 520,
            _ => 650,
        };
        self.scale_percent = self.scale_percent.clamp(60, 180);
        self.intensity_coefficient = self.intensity_coefficient.clamp(0.5, 5.0);
        self.smooth_dynamic_energy_coefficient =
            self.smooth_dynamic_energy_coefficient.clamp(0.05, 1.0);
        self.discord_status_display_type = self.discord_status_display_type.min(2);
        self.discord_afk_timeout_mins = self.discord_afk_timeout_mins.min(60);
        self.discord_reconnect_interval_secs = self.discord_reconnect_interval_secs.min(120);
        if !matches!(
            self.startup_page.as_str(),
            "/" | "/search" | "/non-music" | "/collection"
        ) {
            self.startup_page = "/".to_string();
        }
    }

    /// Read-only импорт текущих настроек `YandexMusicModClient` 5.84.1 из `YandexMusic\config.json`.
    fn import_from_yandex_mod() -> Option<Self> {
        let path = Self::yandex_mod_config_path()?;
        let text = std::fs::read_to_string(path).ok()?;
        let root: serde_json::Value = serde_json::from_str(&text).ok()?;
        let mf = root.get("modFeatures")?;

        let mut s = Self::default();
        if let Some(v) = mf.get("vibeAnimationEnhancement") {
            if let Some(fps) = v.get("maxFPS").and_then(|x| x.as_u64()) {
                s.max_fps = fps as u32;
            }
            if let Some(ic) = v.get("intensityCoefficient").and_then(|x| x.as_f64()) {
                s.intensity_coefficient = ic as f32;
            }
            if let Some(b) = v.get("useDynamicEnergy").and_then(|x| x.as_bool()) {
                s.use_dynamic_energy = b;
            }
            if let Some(b) = v.get("smoothDynamicEnergy").and_then(|x| x.as_bool()) {
                s.smooth_dynamic_energy = b;
            }
            if let Some(k) = v
                .get("smoothDynamicEnergyCoefficient")
                .and_then(|x| x.as_f64())
            {
                s.smooth_dynamic_energy_coefficient = k as f32;
            }
            if let Some(b) = v.get("playOnAnyEntity").and_then(|x| x.as_bool()) {
                s.play_on_any_entity = b;
            }
            if let Some(b) = v.get("disableRendering").and_then(|x| x.as_bool()) {
                s.disable_rendering = b;
            }
            if let Some(b) = v.get("autoLaunchOnAppStartup").and_then(|x| x.as_bool()) {
                s.auto_launch_on_app_startup = b;
            }
            if let Some(b) = v.get("enableEndlessMusic").and_then(|x| x.as_bool()) {
                s.enable_endless_music = b;
            }
        }
        if let Some(pb) = mf.get("playerBarEnhancement") {
            if let Some(b) = pb.get("whitePlayButton").and_then(|x| x.as_bool()) {
                s.white_play_button = b;
            }
            if let Some(b) = pb.get("showDislikeButton").and_then(|x| x.as_bool()) {
                s.show_dislike_button = b;
            }
            if let Some(b) = pb.get("showRepeatButtonOnVibe").and_then(|x| x.as_bool()) {
                s.show_repeat_button_on_vibe = b;
            }
            if let Some(b) = pb.get("disablePerTrackColors").and_then(|x| x.as_bool()) {
                s.disable_per_track_colors = b;
            }
            if let Some(b) = pb
                .get("showCodecInsteadOfQualityMark")
                .and_then(|x| x.as_bool())
            {
                s.show_codec_instead_of_quality = b;
            }
            if let Some(b) = pb
                .get("alwaysShowPlayerTimestamps")
                .and_then(|x| x.as_bool())
            {
                s.always_show_timestamps = b;
            }
            if let Some(b) = pb.get("alwaysWideBar").and_then(|x| x.as_bool()) {
                s.always_wide_bar = b;
            }
            if let Some(b) = pb
                .get("invertSliderOnScrollDelta")
                .and_then(|x| x.as_bool())
            {
                s.invert_scroll_volume = b;
            }
        }
        if let Some(d) = mf.get("discordRPC") {
            if let Some(t) = d.get("statusDisplayType").and_then(|x| x.as_u64()) {
                s.discord_status_display_type = t as u8;
            }
            if let Some(b) = d.get("showAlbum").and_then(|x| x.as_bool()) {
                s.discord_show_album = b;
            }
            if let Some(b) = d.get("showVersion").and_then(|x| x.as_bool()) {
                s.discord_show_version = b;
            }
            if let Some(b) = d.get("showSmallIcon").and_then(|x| x.as_bool()) {
                s.discord_show_small_icon = b;
            }
            if let Some(b) = d.get("showButtons").and_then(|x| x.as_bool()) {
                s.discord_show_buttons = b;
            }
            if let Some(b) = d
                .get("overrideDeepLinksExperiment")
                .and_then(|x| x.as_bool())
            {
                s.discord_override_deep_links = b;
            }
            if let Some(b) = d.get("showGitHubButton").and_then(|x| x.as_bool()) {
                s.discord_show_github_button = b;
            }
            if let Some(m) = d.get("afkTimeout").and_then(|x| x.as_u64()) {
                s.discord_afk_timeout_mins = m as u32;
            }
            if let Some(r) = d.get("reconnectInterval").and_then(|x| x.as_u64()) {
                s.discord_reconnect_interval_secs = r as u32;
            }
        }
        if let Some(wb) = mf.get("windowBehavior") {
            if let Some(p) = wb.get("startupPage").and_then(|x| x.as_str()) {
                s.startup_page = p.to_string();
            }
            if let Some(b) = wb
                .get("saveWindowDimensionsOnRestart")
                .and_then(|x| x.as_bool())
            {
                s.save_window_dimensions = b;
            }
            if let Some(b) = wb
                .get("saveWindowPositionOnRestart")
                .and_then(|x| x.as_bool())
            {
                s.save_window_position = b;
            }
            if let Some(b) = wb
                .get("minimizeToTrayOnWindowClose")
                .and_then(|x| x.as_bool())
            {
                s.minimize_to_tray_on_close = b;
            }
            if let Some(b) = wb
                .get("autoLaunchOnSystemStartup")
                .and_then(|x| x.as_bool())
            {
                s.auto_launch_on_system_startup = b;
            }
            if let Some(b) = wb.get("startMinimized").and_then(|x| x.as_bool()) {
                s.start_minimized = b;
            }
            if let Some(b) = wb.get("preventDisplaySleep").and_then(|x| x.as_bool()) {
                s.prevent_display_sleep = b;
            }
        }
        if let Some(gs) = mf.get("globalShortcuts") {
            if let Some(b) = gs.get("enable").and_then(|x| x.as_bool()) {
                s.global_shortcuts_enabled = b;
            }
        }
        if let Some(dl) = mf.get("downloader") {
            if let Some(b) = dl.get("useMP3").and_then(|x| x.as_bool()) {
                s.downloader_use_mp3 = b;
            }
            if let Some(b) = dl.get("useSyncLyrics").and_then(|x| x.as_bool()) {
                s.downloader_use_sync_lyrics = b;
            }
        }
        Some(s)
    }
}
