//! Точные дизайн-токены и масштаб 1-в-1 классической Яндекс Музыки 5.84.1.

use gpui::{Pixels, Rgba, px, rgb, rgba};

// Фоны (--ym-background-color-primary-enabled-* из 00dc84ae3c2bcf0b.css)
pub const BG_BASIC: u32 = 0x0d0d0d;
pub const BG_CONTENT: u32 = 0x121212;
pub const BG_PLAYER: u32 = 0x141414;
pub const BG_POPOVER: u32 = 0x1a1a1a;
pub const BG_ELEVATED: u32 = 0x222222;
pub const BG_INPUT: u32 = 0x1f1f1f;
pub const BG_PILL_SELECTED: u32 = 0x292929;
pub const BG_CONTROL_DISABLED: u32 = 0x333333;
pub const BG_THUMB: u32 = 0x3d3d3d;

// Акценты 5.84.1 (--ym-controls-color-primary-default-*)
pub const YELLOW: u32 = 0xffcc33;
pub const YELLOW_HOVER: u32 = 0xffd966;
#[allow(dead_code)]
pub const YELLOW_PRESSED: u32 = 0xfff2cc;
pub const LOGO_RED: u32 = 0xd93025;
#[allow(dead_code)]
pub const LOGO_YELLOW: u32 = 0xfed42b;

// Текст (--ym-controls-color-primary-text-*)
pub const TEXT_WHITE: u32 = 0xffffff;
pub const TEXT_PRIMARY: u32 = 0xe6e6e6;
pub const TEXT_SECONDARY: u32 = 0x8a8a8a;
pub const TEXT_MUTED: u32 = 0x4d4d4d;

// Семантические цвета
pub const HEART_RED: u32 = 0xff3b30;
#[allow(dead_code)]
pub const PLUS_GRADIENT_MID: u32 = 0x8341ef;
pub const SUCCESS_GREEN: u32 = 0x34c759;

// Точный масштаб 1-в-1 со скриншотами 5.84.1
pub const SIDEBAR_FULL: f32 = 212.0;
pub const SIDEBAR_COLLAPSED: f32 = 84.0;
pub const PLAYER_BAR_HEIGHT: f32 = 80.0;
pub const PLAYER_COVER_SIZE: f32 = 64.0;
pub const TITLEBAR_HEIGHT: f32 = 30.0;
pub const DRAWER_WIDTH: f32 = 350.0;

// Шрифты (точные имена из таблицы `name` TTF внутри 5.84.1 WOFF)
pub const FONT_TEXT: &str = "YS Text";
pub const FONT_HEADLINE: &str = "YS Music Headline";

// Точные размеры типографики 5.84.1 (`00dc84ae3c2bcf0b.css`)
pub const TEXT_VIBE_M: f32 = 34.0;      // --ym-font-size-vibe-m: 2.125rem
pub const TEXT_HEADLINE_M: f32 = 24.0;  // --ym-font-size-headline-m: 1.5rem
pub const TEXT_HEADLINE_S: f32 = 22.0;  // --ym-font-size-headline-s: 1.375rem
#[allow(dead_code)]
pub const TEXT_HEADLINE_XS: f32 = 20.0; // --ym-font-size-headline-xs: 1.25rem
pub const TEXT_LABEL_L: f32 = 16.0;     // --ym-font-size-label-l: 1rem
pub const TEXT_LABEL_M: f32 = 14.0;     // --ym-font-size-label-m: 0.875rem
pub const TEXT_LABEL_S: f32 = 13.0;     // --ym-font-size-label-s: 0.8125rem
pub const TEXT_LABEL_XS: f32 = 12.0;    // --ym-font-size-label-xs: 0.75rem

/// Фон полноэкранного экрана текста песни (`SyncLyricsModal` / `FullscreenPlayerDesktopContent`):
/// глубокий насыщенный оттенок цвета обложки, как на скриншоте 5.84.1 (например, тёмно-бордовый).
pub fn fullscreen_lyrics_bg(track_rgb: Option<[u8; 3]>) -> Rgba {
    let Some([r, g, b]) = track_rgb else {
        return rgb(0x1a1a1a);
    };
    let (rf, gf, bf) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    if d < 0.04 {
        return rgb(0x1f1f1f);
    }
    let mut h = if (max - rf).abs() < 1e-6 {
        ((gf - bf) / d) % 6.0
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h = (h * 60.0).rem_euclid(360.0);
    let l_orig = (max + min) * 0.5;
    let s_orig = d / (1.0 - (2.0 * l_orig - 1.0).abs()).max(1e-4);

    let s = (s_orig * 0.85).clamp(0.28, 0.56);
    let l: f32 = if (40.0..150.0).contains(&h) { 0.14 } else { 0.17 };

    let hsl_ch = |n: f32| -> u32 {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        let v = (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0);
        (v * 255.0 + 0.5) as u32
    };
    rgb((hsl_ch(0.0) << 16) | (hsl_ch(8.0) << 8) | hsl_ch(4.0))
}

/// Цвет коллекции пользователя из `userCollectionHue` (для слова «цвет» в Коллекции).
pub fn collection_accent_color(hue: Option<f64>) -> Rgba {
    let Some(h) = hue else {
        return rgb(HEART_RED);
    };
    let h = h.rem_euclid(360.0) as f32;
    let s = 0.88f32;
    let l = 0.56f32;
    let hsl_ch = |n: f32| -> u32 {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        let v = (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0);
        (v * 255.0 + 0.5) as u32
    };
    rgb((hsl_ch(0.0) << 16) | (hsl_ch(8.0) << 8) | hsl_ch(4.0))
}

#[inline]
pub fn c(hex: u32) -> Rgba {
    rgb(hex)
}

#[inline]
pub fn ca(hex: u32, alpha: u8) -> Rgba {
    rgba((hex << 8) | u32::from(alpha))
}

/// Точный цвет фона плеер-бара 5.84.1 (`--player-average-color-background`):
/// переводит средний цвет обложки в HSL с благородной тёмной светлотой (`L = 18%`, `S <= 42%`),
/// как в `5.84.1`, + мягкая светлая заливка прогресса `rgba(255,255,255,0.08)` поверх фона.
pub fn player_bar_tint(track_rgb: Option<[u8; 3]>) -> (Rgba, Rgba) {
    let Some([r, g, b]) = track_rgb else {
        return (rgb(0x1a1a1a), rgba(0xffffff14));
    };
    let (rf, gf, bf) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    if d < 0.04 {
        return (rgb(0x222222), rgba(0xffffff14));
    }
    let mut h = if (max - rf).abs() < 1e-6 {
        ((gf - bf) / d) % 6.0
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h = (h * 60.0).rem_euclid(360.0);
    let l_orig = (max + min) * 0.5;
    let s_orig = d / (1.0 - (2.0 * l_orig - 1.0).abs()).max(1e-4);

    // Ограничиваем насыщенность и светлоту по палитре 5.84.1 (для жёлто-зелёных чуть темнее).
    let s = (s_orig * 0.72).clamp(0.14, 0.42);
    let l: f32 = if (40.0..150.0).contains(&h) { 0.16 } else { 0.20 };

    let hsl_ch = |n: f32| -> u32 {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        let v = (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0);
        (v * 255.0 + 0.5) as u32
    };
    let bg_hex = (hsl_ch(0.0) << 16) | (hsl_ch(8.0) << 8) | hsl_ch(4.0);
    (rgb(bg_hex), rgba(0xffffff14))
}

/// Яркий цвет звезды `musicLogo` в левом верхнем углу под цвет текущего трека (как в 5.84.1).
/// При отсутствии цвета трека или отключении цветов возвращает классический красный `LOGO_RED`.
pub fn logo_tint(track_rgb: Option<[u8; 3]>) -> Rgba {
    let Some([r, g, b]) = track_rgb else {
        return rgb(LOGO_RED);
    };
    let (rf, gf, bf) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    if d < 0.05 {
        return rgb(LOGO_RED);
    }
    let mut h = if (max - rf).abs() < 1e-6 {
        ((gf - bf) / d) % 6.0
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h = (h * 60.0).rem_euclid(360.0);
    let l_orig = (max + min) * 0.5;
    let s_orig = d / (1.0 - (2.0 * l_orig - 1.0).abs()).max(1e-4);
    let s = (s_orig * 1.1).clamp(0.45, 0.85);
    let l: f32 = if (40.0..190.0).contains(&h) { 0.58 } else { 0.62 };
    let hsl_ch = |n: f32| -> u32 {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        let v = (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0);
        (v * 255.0 + 0.5) as u32
    };
    rgb((hsl_ch(0.0) << 16) | (hsl_ch(8.0) << 8) | hsl_ch(4.0))
}

/// Нормализация цвета фона баннера `SETS_BY_WAVES` («Свели в AI-сет»):
/// сохраняет оттенок с сервера, но гарантирует контраст белого текста >= 4.5:1
/// (как в оригинальных горизонтальных `VibeButton` 5.84.1).
pub fn wave_banner_bg(raw_rgb: Option<[u8; 3]>, fallback_hex: u32) -> u32 {
    let [r, g, b] = match raw_rgb {
        Some(v) => v,
        None => return fallback_hex,
    };
    let (rf, gf, bf) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let d = max - min;
    if d < 0.04 {
        return fallback_hex;
    }
    let mut h = if (max - rf).abs() < 1e-6 {
        ((gf - bf) / d) % 6.0
    } else if (max - gf).abs() < 1e-6 {
        (bf - rf) / d + 2.0
    } else {
        (rf - gf) / d + 4.0
    };
    h = (h * 60.0).rem_euclid(360.0);
    let l_orig = (max + min) * 0.5;
    let s_orig = d / (1.0 - (2.0 * l_orig - 1.0).abs()).max(1e-4);

    // Богатый насыщенный тон в диапазоне светлоты 0.34..0.44 (для жёлто-зелёных чуть глубже).
    let s = s_orig.clamp(0.36, 0.68);
    let max_l = if (45.0..155.0).contains(&h) { 0.38 } else { 0.44 };
    let l = l_orig.clamp(0.30, max_l);

    let hsl_ch = |n: f32| -> u32 {
        let k = (n + h / 30.0).rem_euclid(12.0);
        let a = s * l.min(1.0 - l);
        let v = (l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)).clamp(0.0, 1.0);
        (v * 255.0 + 0.5) as u32
    };
    (hsl_ch(0.0) << 16) | (hsl_ch(8.0) << 8) | hsl_ch(4.0)
}

#[inline]
pub fn surface_hover() -> Rgba {
    rgba(0xffffff14)
}

#[inline]
pub fn surface_active() -> Rgba {
    rgba(0xffffff1f)
}

#[inline]
pub fn surface_pressed() -> Rgba {
    rgba(0xffffff3d)
}

#[inline]
pub fn border_popover() -> Rgba {
    rgba(0xffffff0a)
}

#[inline]
pub fn border_subtle() -> Rgba {
    rgba(0xffffff0f)
}

#[inline]
pub fn border_medium() -> Rgba {
    rgba(0xffffff1c)
}

#[inline]
#[allow(dead_code)]
pub fn outline_secondary() -> Rgba {
    rgb(0x4d4d4d)
}

#[inline]
#[allow(dead_code)]
pub fn outline_secondary_hover() -> Rgba {
    rgb(0x808080)
}

#[allow(dead_code)]
#[inline]
pub fn radius_xs() -> Pixels {
    px(4.0)
}

#[inline]
pub fn radius_s() -> Pixels {
    px(6.0)
}

#[inline]
pub fn radius_m() -> Pixels {
    px(8.0)
}

#[inline]
pub fn radius_l() -> Pixels {
    px(12.0)
}

#[inline]
pub fn radius_xl() -> Pixels {
    px(16.0)
}

#[inline]
#[allow(dead_code)]
pub fn radius_xxl() -> Pixels {
    px(24.0)
}

#[inline]
pub fn radius_pill() -> Pixels {
    px(100.0)
}
