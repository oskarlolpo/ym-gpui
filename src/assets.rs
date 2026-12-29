//! Загрузка оригинальных шрифтов (YSText / YSMusic Headline) и SVG-иконок из sprite.svg
//! официального клиента Яндекс Музыки (app.asar или распакованного 5.84.1) для GPUI.

use gpui::{AssetSource, Result as GpuiResult, SharedString};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use yamusic_core::data::assets::{Asar, Source, Sprite, woff_to_sfnt};

fn unpacked_dir() -> Option<PathBuf> {
    std::env::var_os("YM_UNPACKED_DIR").map(PathBuf::from)
}

/// Полный набор оригинальных начертаний Яндекс Музыки 5.84.1 (включая Thin 100).
const ALL_FONTS_5841: &[&str] = &[
    "YSText-Thin",
    "YSText-Light",
    "YSText-Regular",
    "YSText-Medium",
    "YSText-Bold",
    "YSText-Heavy",
    "YSText-Black",
    "YSMusic-HeadlineBold",
];

/// Извлечь официальные шрифты Яндекс Музыки (.woff -> SFNT) для регистрации в GPUI.
pub fn load_yandex_fonts() -> Vec<Cow<'static, [u8]>> {
    let mut out = Vec::new();
    let unpacked_fonts = unpacked_dir().map(|d| d.join("fonts"));
    let mut asar = Asar::open().map(Source::Asar);
    let mut cached = Source::cached();

    for &name in ALL_FONTS_5841 {
        let raw = unpacked_fonts
            .as_ref()
            .and_then(|dir| std::fs::read(dir.join(format!("{name}.woff"))).ok())
            .or_else(|| {
                asar.as_mut()
                    .and_then(|s| s.read(&format!("app/fonts/{name}.woff")))
            })
            .or_else(|| cached.read(&format!("app/fonts/{name}.woff")));

        if let Some(sfnt) = raw.as_deref().and_then(woff_to_sfnt) {
            out.push(Cow::Owned(sfnt));
        }
    }
    out
}

/// Провайдер SVG-иконок для GPUI: читает символы прямо из оригинального `sprite.svg` 5.84.1
/// (или из `app.asar`), с кэшем в памяти и минимальным встроенным фолбэком.
pub struct YmAssets {
    sprite_5841: Option<String>,
    sprite_asar: Option<Sprite>,
    cache: Mutex<HashMap<String, Vec<u8>>>,
}

impl YmAssets {
    pub fn load() -> Self {
        let sprite_5841 = unpacked_dir()
            .and_then(|d| std::fs::read_to_string(d.join("icons").join("sprite.svg")).ok());
        let sprite_asar = Asar::open()
            .map(Source::Asar)
            .as_mut()
            .and_then(Sprite::load);
        Self {
            sprite_5841,
            sprite_asar,
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn extract_from_raw(src: &str, id: &str) -> Option<String> {
        let needle = format!("id=\"{id}\"");
        let at = src.find(&needle)?;
        let start = src[..at].rfind('<')?;
        let head_end = start + src[start..].find('>')?;
        let head = &src[start..head_end];
        let view_box = head.split("viewBox=\"").nth(1)?.split('"').next()?;
        let close = "</symbol>";
        let end = head_end + src[head_end..].find(close)?;
        let body = &src[head_end + 1..end];
        // Убираем жёсткие var(...) и currentColor приводим к #ffffff — GPUI окрасит через text_color.
        let mut cleaned = body.replace("currentColor", "#ffffff");
        while let Some(pos) = cleaned.find("var(--") {
            let Some(close_paren) = cleaned[pos..].find(')') else {
                break;
            };
            let inner = &cleaned[pos + 4..pos + close_paren];
            let fallback = inner
                .split_once(',')
                .map(|(_, fb)| fb.trim())
                .unwrap_or("#ffffff")
                .to_string();
            cleaned.replace_range(pos..=pos + close_paren, &fallback);
        }
        let fill = if head.contains("fill=\"none\"") {
            " fill=\"none\""
        } else {
            ""
        };
        Some(format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{view_box}\"{fill}>{cleaned}</svg>"
        ))
    }

    fn resolve_icon(&self, id: &str) -> Option<Vec<u8>> {
        if let Some(cached) = self.cache.lock().unwrap().get(id).cloned() {
            return Some(cached);
        }
        // Классическая звезда Яндекс Музыки 5.84.1 без круглого фона из новых версий app.asar.
        if id == "musicLogo" {
            let bytes = fallback_svg("musicLogo")?.as_bytes().to_vec();
            self.cache
                .lock()
                .unwrap()
                .insert(id.to_string(), bytes.clone());
            return Some(bytes);
        }
        let mut vars = HashMap::new();
        vars.insert("currentColor", "#ffffff");

        let svg = self
            .sprite_5841
            .as_deref()
            .and_then(|s| Self::extract_from_raw(s, id))
            .or_else(|| self.sprite_asar.as_ref().and_then(|sp| sp.svg(id, &vars)))
            .or_else(|| fallback_svg(id).map(String::from))?;

        let bytes = svg.into_bytes();
        self.cache
            .lock()
            .unwrap()
            .insert(id.to_string(), bytes.clone());
        Some(bytes)
    }
}

impl AssetSource for YmAssets {
    fn load(&self, path: &str) -> GpuiResult<Option<Cow<'static, [u8]>>> {
        let key = path
            .strip_prefix("icons/")
            .unwrap_or(path)
            .strip_suffix(".svg")
            .unwrap_or(path);
        Ok(self.resolve_icon(key).map(Cow::Owned))
    }

    fn list(&self, _path: &str) -> GpuiResult<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

fn fallback_svg(id: &str) -> Option<&'static str> {
    Some(match id {
        "musicLogo" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40" fill="none"><path d="M39.759 15.5909L39.6498 14.7848L33.0533 13.2431L36.4607 8.18079L36.0581 7.63197L30.7445 10.2348L31.3313 3.15494L30.7445 2.86345L27.4462 8.54742L23.5633 0.000976562H22.8309L23.7817 8.36524L14.0711 0.624937L13.2295 0.845829L20.7041 10.2348L5.8641 5.28415L5.16805 6.05385L18.4317 13.5733L0.184248 15.115L0 16.2149L18.9821 18.2689L3.1163 31.256L3.84875 32.2465L22.6466 21.974L18.9457 39.9869H20.0808L27.337 23.0397L31.7339 36.2818L32.5028 35.6943L30.8536 22.4157L37.5594 30.008L37.9643 29.2383L32.9805 19.847L40.0524 22.3429L40.1252 21.5709L34.227 16.8388L39.759 15.5909Z" fill="#ffffff"/></svg>"##
        }
        "play_filled_m" | "play_filled_l" | "play_filled_xs" | "playVibe_s" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M8 5.14v14l11-7-11-7z"/></svg>"##
        }
        "pause_filled_m" | "pause_filled_l" | "pause_filled_xs" | "pauseVibe_s" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M6 5h4v14H6zm8 0h4v14h-4z"/></svg>"##
        }
        "next_xs" | "next_xxs" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M5 5l10 7-10 7V5zm11 0h3v14h-3V5z"/></svg>"##
        }
        "previous_xs" | "previous_xxs" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M19 5L9 12l10 7V5zM5 5h3v14H5V5z"/></svg>"##
        }
        "flag_xxs" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" fill="none"><path d="M4.5 2.75V17.25M4.5 3.75H14.75L12.75 7.5L14.75 11.25H4.5" stroke="#ffffff" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/></svg>"##
        }
        "like_xs" | "like_xxs" | "liked_xs" | "liked_xxs" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/></svg>"##
        }
        "search_m" | "search_selected_m" | "search_xs" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M15.5 14h-.79l-.28-.27A6.47 6.47 0 0 0 16 9.5 6.5 6.5 0 1 0 9.5 16c1.61 0 3.09-.59 4.23-1.57l.27.28v.79l5 4.99L20.49 19l-4.99-5zm-6 0C7.01 14 5 11.99 5 9.5S7.01 5 9.5 5 14 7.01 14 9.5 11.99 14 9.5 14z"/></svg>"##
        }
        "home_m" | "home_selected_m" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M10 20v-6h4v6h5v-8h3L12 3 2 12h3v8z"/></svg>"##
        }
        "collections_m" | "collections_selected_m" => {
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path fill="#ffffff" d="M4 6H2v14c0 1.1.9 2 2 2h14v-2H4V6zm16-4H8c-1.1 0-2 .9-2 2v12c0 1.1.9 2 2 2h12c1.1 0 2-.9 2-2V4c0-1.1-.9-2-2-2zm-2 5h-3v5.5a2.5 2.5 0 1 1-2-2.45V5h5v2z"/></svg>"##
        }
        _ => return None,
    })
}
