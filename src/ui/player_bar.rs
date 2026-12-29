//! Точный 1-в-1 плеер-бар Яндекс Музыки `5.84.1` (`PlayerBarDesktopWithBackgroundProgressBar` +
//! `BaseSonataControlsDesktop` + `ChangeVolume`):
//! - Высота `80px` (`5rem`), радиус бара `12px` (`--ym-radius-size-l`), обложка `64×64` (`4rem`, радиус `6px`),
//!   внутренний отступ `8px` (`--ym-spacer-size-xs`).
//! - Группировка центра 1-в-1: `[Дизлайк 24px] — 20px — [Шаффл 24px] — 20px — ([Назад 20px] — 4px — [Play 40px->42px] — 4px — [Вперёд 20px]) — 20px — [Повтор 24px] — 20px — [Лайк 24px]`.
//! - Фоновый прогрессбар `rgba(255,255,255,0.08)` без резкой вертикальной обводки + плавная верхняя полоска-слайдер при наведении на бар.
//! - Регулятор громкости `ChangeVolume`: всплывает вверх по наведению на динамик, клик по динамику — Mute/Unmute, колесо мыши крутит громкость.
//! - На обложке при наведении появляется кнопка полноэкранного режима; клик по `...` открывает меню трека.

use crate::app::{Page, RightDrawer, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::{cover_box, format_secs, icon};
use gpui::prelude::FluentBuilder;
use gpui::{
    BoxShadow, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, ScrollEvent, StatefulInteractiveElement, Styled, canvas, div,
    point, px, relative,
};
use std::time::{Duration, Instant};
use yamusic_core::data::images::Ask;
use yamusic_core::player::{Cmd, Repeat, Source};

pub fn render_player_bar(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let track = app.state.track.as_ref();
    let duration = app.state.duration.max(0.0);
    let position = app
        .seeking_progress
        .map(|f| f * duration)
        .unwrap_or(app.anim_smooth_pos);
    let frac = if duration > 0.0 {
        (position / duration).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let ms = &app.mod_settings;
    let (target_bar_bg, progress_bg) = if ms.disable_per_track_colors {
        theme::player_bar_tint(None)
    } else {
        let rgb = track.and_then(|t| {
            t.color.or_else(|| {
                let cov = t.cover_url(200)?;
                let hex = crate::ui::sample_cover_tint(app, Some(cov.as_str()), 200);
                if hex == 0x3a3a3a {
                    None
                } else {
                    Some([
                        ((hex >> 16) & 0xff) as u8,
                        ((hex >> 8) & 0xff) as u8,
                        (hex & 0xff) as u8,
                    ])
                }
            })
        });
        theme::player_bar_tint(rgb)
    };
    let bar_bg = if app.anim_player_bg_init {
        gpui::Rgba {
            r: (app.anim_player_bg[0] / 255.0).clamp(0.0, 1.0),
            g: (app.anim_player_bg[1] / 255.0).clamp(0.0, 1.0),
            b: (app.anim_player_bg[2] / 255.0).clamp(0.0, 1.0),
            a: 1.0,
        }
    } else {
        target_bar_bg
    };

    let is_liked = track.is_some_and(|t| app.player.is_liked(&t.id));
    let like_popping = app
        .like_pop_until
        .is_some_and(|until| Instant::now() < until);
    let is_disliked = app.state.disliked
        || track.is_some_and(|t| {
            app.pending_dislike
                .as_ref()
                .is_some_and(|(tid, _)| tid == &t.id)
        });
    let track_clone_like = track.cloned();
    let track_clone_dislike = track.cloned();
    let artist_list: Vec<_> = track.map(|t| t.artist_list.clone()).unwrap_or_default();

    let seek_bounds_cell = app.seek_bar_bounds.clone();
    let vol_bounds_cell = app.volume_bar_bounds.clone();
    let volume = app.state.volume.clamp(0.0, 1.0);
    let vol_t = app.anim_vol_pop.clamp(0.0, 1.0);
    let volume_visible = vol_t > 0.01;
    let tl_t = app.anim_timeline_hover.clamp(0.0, 1.0);

    // Точные цвета токенов 5.84.1 (`00dc84ae3c2bcf0b.css`):
    let col_enabled = ca(0xffffff, 0x80); // hsla(0,0%,100%,0.5)
    let col_disabled = ca(0xffffff, 0x22); // hsla(0,0%,100%,0.13)
    let col_active = c(theme::TEXT_WHITE);
    let col_bright = c(0xe6e6e6);
    let is_wave = matches!(app.state.source, Source::Wave | Source::Seed { .. });
    let has_track = track.is_some();
    let has_lyrics = track.is_some_and(|t| t.lyrics);
    let can_prev = has_track && (app.tracks_played_in_session > 0 || position >= 3.0);
    let can_next = has_track;
    let can_shuffle = has_track && !is_wave;
    let can_repeat = has_track && (!is_wave || ms.show_repeat_button_on_vibe);
    let hov_btn = app.hovered_player_btn;

    let quality_badge: Option<String> = if app.state.format.is_empty() {
        None
    } else if ms.show_codec_instead_of_quality {
        let fmt = app.state.format.to_uppercase();
        Some(if fmt.contains("FLAC") {
            "FLAC".to_string()
        } else if fmt.contains("HE-AAC") {
            "HE-AAC".to_string()
        } else if fmt.contains("AAC") {
            "AAC".to_string()
        } else if fmt.contains("MP3") {
            "MP3".to_string()
        } else {
            fmt
        })
    } else {
        let fmt = app.state.format.to_uppercase();
        Some(if fmt.contains("FLAC") || fmt.contains("LOSSLESS") {
            "HQ+".to_string()
        } else if fmt.contains("320") || fmt.contains("256") || fmt.contains("HQ") {
            "HQ".to_string()
        } else if fmt.contains("192") || fmt.contains("128") {
            "NQ".to_string()
        } else {
            "LQ".to_string()
        })
    };

    let play_fill_color = if ms.white_play_button {
        if hov_btn == Some("play") {
            c(theme::TEXT_WHITE)
        } else {
            c(0xe6e6e6)
        }
    } else if hov_btn == Some("play") {
        c(0xffe14d)
    } else {
        c(theme::YELLOW)
    };

    let show_slider = tl_t > 0.01 && duration > 0.0;
    let hover_frac = app.seeking_progress.or(app.seek_hover_frac);
    let allow_tooltips = !app.eq_modal_open && !volume_visible && !app.track_menu_open;
    let render_tooltip = |title: String, subtitle: Option<String>| {
        div()
            .absolute()
            .bottom(px(36.0))
            .px(px(10.0))
            .py(px(6.0))
            .rounded(px(8.0))
            .bg(c(0x1f1f1f))
            .border_1()
            .border_color(ca(0xffffff, 0x18))
            .shadow(vec![BoxShadow {
                color: ca(0x000000, 0x66).into(),
                offset: point(px(0.0), px(4.0)),
                blur_radius: px(12.0),
                spread_radius: px(0.0),
                inset: false,
            }])
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_color(c(0xe6e6e6))
                    .child(title),
            )
            .when_some(subtitle, |col, sub| {
                col.child(
                    div()
                        .whitespace_nowrap()
                        .text_size(px(11.0))
                        .text_color(ca(0xffffff, 0x80))
                        .child(sub),
                )
            })
    };
    let track_for_title = track.cloned();

    div()
        .id("player-bar-root")
        .relative()
        .h(px(theme::PLAYER_BAR_HEIGHT))
        .w_full()
        .flex_none()
        .rounded(px(12.0)) // `--ym-radius-size-l: 0.75rem`
        .bg(bar_bg)
        .border_1()
        .border_color(ca(0xffffff, 0x0d))
        .on_hover(cx.listener(|this, hovered, _, cx| {
            this.player_bar_hovered = *hovered;
            if !*hovered {
                this.player_controls_zones = 0;
                this.hovered_player_btn = None;
                this.timeline_slider_hovered = false;
                if this.seeking_progress.is_none() {
                    this.seek_hover_frac = None;
                }
            }
            cx.notify();
        }))
        .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
            if this.dragging_volume {
                if let Some(b) = this.volume_bar_bounds.get() {
                    let h = f32::from(b.size.height).max(1.0);
                    let y = 1.0 - (f32::from(ev.position.y - b.origin.y) / h).clamp(0.0, 1.0);
                    this.set_volume_live(y);
                    cx.notify();
                }
            } else if let Some(b) = this.seek_bar_bounds.get() {
                let w = f32::from(b.size.width).max(1.0);
                let x = (f32::from(ev.position.x - b.origin.x) / w).clamp(0.0, 1.0);
                if this.seeking_progress.is_some() {
                    this.seeking_progress = Some(x);
                    cx.notify();
                } else if this.timeline_slider_hovered && this.state.duration > 0.0 {
                    this.seek_hover_frac = Some(x);
                    cx.notify();
                }
            }
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                let mut changed = false;
                if let Some(x) = this.seeking_progress.take() {
                    let secs = x * this.state.duration;
                    this.player.seek(secs);
                    changed = true;
                }
                if this.dragging_volume {
                    this.dragging_volume = false;
                    this.config.save();
                    changed = true;
                }
                if changed {
                    cx.notify();
                }
            }),
        )
        .on_mouse_up_out(
            MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                let mut changed = false;
                if let Some(x) = this.seeking_progress.take() {
                    let secs = x * this.state.duration;
                    this.player.seek(secs);
                    changed = true;
                }
                if this.dragging_volume {
                    this.dragging_volume = false;
                    this.config.save();
                    changed = true;
                }
                if changed {
                    cx.notify();
                }
            }),
        )
        // Внутренний слой `playerBar` (overflow_hidden, radius 12px): фоновый прогресс + клик по телу открывает «О треке» (2× клик -> полноэкранный режим), 1-в-1 с `G` в 7443.js!
        .child(
            div()
                .id("player-bg-scrub")
                .absolute()
                .inset_0()
                .rounded(px(11.0))
                .overflow_hidden()
                .when(has_track, |el| el.cursor_pointer())
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, _, cx| {
                        if this.player_controls_zones != 0
                            || this.hovered_player_btn.is_some()
                            || this.player_cover_hovered
                            || this.timeline_slider_hovered
                        {
                            return;
                        }
                        this.volume_popover_open = false;
                        this.track_menu_open = false;
                        if let Some(trk) = this.state.track.clone() {
                            let now = Instant::now();
                            let is_double = this
                                .last_bar_click_at
                                .is_some_and(|prev| now.duration_since(prev) <= Duration::from_millis(320));
                            if is_double {
                                this.last_bar_click_at = None;
                                if this.drawer == RightDrawer::TrackInfo {
                                    this.drawer = RightDrawer::None;
                                }
                                this.open_fullscreen_cover();
                            } else {
                                this.last_bar_click_at = Some(now);
                                if this.drawer == RightDrawer::TrackInfo
                                    && this
                                        .track_info_track
                                        .as_ref()
                                        .is_some_and(|cur| cur.id == trk.id)
                                {
                                    this.drawer = RightDrawer::None;
                                } else {
                                    this.open_track_info(trk);
                                }
                            }
                            cx.notify();
                        }
                    }),
                )
                // Фоновая заливка прогресса (чистая, без резкой белой обводки — 1-в-1 со скрином 5.84.1!)
                .when(frac > 0.002, |el| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .bottom_0()
                            .w(relative(frac))
                            .bg(progress_bg),
                    )
                })
                // При наведении на тело бара (вне верхней линии) — тонкая нейтральная 2px полоска сверху (1-в-1 с media_1798530414026!)
                .when(app.player_bar_hovered && !show_slider && duration > 0.0, |el| {
                    el.child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .h(px(2.0))
                            .bg(ca(0xffffff, 0x0e))
                            .child(
                                div()
                                    .h_full()
                                    .w(relative(frac))
                                    .bg(ca(0xffffff, 0x26)),
                            ),
                    )
                }),
        )
        // ФИКСИРОВАННЫЕ КАПСУЛЫ ВРЕМЕНИ (`Timecode_root_start` слева `00:10`, `Timecode_root_end` справа `03:18`) — 1-в-1 с media_1798530422672!
        .when(show_slider && vol_t < 0.05, |el| {
            let shown_pos = hover_frac.map(|f| f * duration).unwrap_or(position);
            let y_top = -42.0 + (1.0 - tl_t) * 6.0;
            el.child(
                div()
                    .absolute()
                    .top(px(y_top))
                    .left(px(12.0))
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(10.0))
                    .opacity(tl_t)
                    .bg(c(0x1c1c1c))
                    .border_1()
                    .border_color(ca(0xffffff, 0x16))
                    .shadow(vec![BoxShadow {
                        color: ca(0x000000, 0x66).into(),
                        offset: point(px(0.0), px(4.0)),
                        blur_radius: px(12.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }])
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(c(0xe6e6e6))
                    .child(format_secs(shown_pos)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(y_top))
                    .right(px(12.0))
                    .px(px(10.0))
                    .py(px(6.0))
                    .rounded(px(10.0))
                    .opacity(tl_t)
                    .bg(c(0x1c1c1c))
                    .border_1()
                    .border_color(ca(0xffffff, 0x16))
                    .shadow(vec![BoxShadow {
                        color: ca(0x000000, 0x66).into(),
                        offset: point(px(0.0), px(4.0)),
                        blur_radius: px(12.0),
                        spread_radius: px(0.0),
                        inset: false,
                    }])
                    .text_size(px(13.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(c(0xe6e6e6))
                    .child(format_secs(duration)),
            )
        })
        // Единый ряд `PlayerBarDesktopWithBackgroundProgressBar_player` (`padding-inline: 8px`)
        .child(
            div()
                .relative()
                .size_full()
                .px(px(8.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                // ЛЕВО: `info` -> `coverContainer` (64×64, radius 6px) + `description` (14px + `...`)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .pr(px(16.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .child(
                            div()
                                .id("player-left-controls")
                                .max_w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0)) // `infoCard gap: --ym-spacer-size-xs: 0.5rem` (1-в-1 с 5.84.1)
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_hover(cx.listener(|this, hovered, _, cx| {
                                    if *hovered {
                                        this.player_controls_zones |= 1;
                                    } else {
                                        this.player_controls_zones &= !1;
                                    }
                                    cx.notify();
                                }))
                                .child(
                            div()
                                .relative()
                                .size(px(theme::PLAYER_COVER_SIZE))
                                .flex_none()
                                .when(
                                    allow_tooltips && app.player_cover_hovered && track.is_some(),
                                    |wrap| {
                                        wrap.child(
                                            div()
                                                .absolute()
                                                .bottom(px(72.0))
                                                .left_0()
                                                .px(px(10.0))
                                                .py(px(6.0))
                                                .rounded(px(8.0))
                                                .bg(c(0x1f1f1f))
                                                .border_1()
                                                .border_color(ca(0xffffff, 0x18))
                                                .shadow(vec![BoxShadow {
                                                    color: ca(0x000000, 0x66).into(),
                                                    offset: point(px(0.0), px(4.0)),
                                                    blur_radius: px(12.0),
                                                    spread_radius: px(0.0),
                                                    inset: false,
                                                }])
                                                .whitespace_nowrap()
                                                .text_size(px(12.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(c(0xe6e6e6))
                                                .child("На весь экран"),
                                        )
                                    },
                                )
                                .child(
                                    div()
                                        .id("player-cover-click")
                                        .relative()
                                        .size(px(theme::PLAYER_COVER_SIZE))
                                        .rounded(px(6.0)) // `Paper radius="s": 0.375rem`
                                        .overflow_hidden()
                                        .cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.player_cover_hovered = *hovered;
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.open_fullscreen_cover();
                                            cx.notify();
                                        }))
                                        .child(cover_box(
                                            app,
                                            track.and_then(|t| t.cover.as_deref()),
                                            theme::PLAYER_COVER_SIZE,
                                            px(6.0),
                                            Ask::Never,
                                        ))
                                        // Кнопка полноэкранного режима 1-в-1 с 5.84.1 (`media_1798529059855_32a087c6.png`:
                                        // крупный круг `46×46` `#2c2c2c` + крупная иконка `fullscreen_xs` `24px`)
                                        .when(app.player_cover_hovered && track.is_some(), |el| {
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .inset_0()
                                                    .bg(ca(0x000000, 0x38))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .size(px(46.0))
                                                            .rounded(px(23.0))
                                                            .bg(ca(0x282828, 0xe4))
                                                            .hover(|s| s.bg(ca(0x363636, 0xf0)))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(icon(
                                                                "fullscreen_xs",
                                                                24.0,
                                                                c(theme::TEXT_WHITE),
                                                            )),
                                                    ),
                                            )
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .min_w_0()
                                        .child(
                                            div()
                                                .id("player-track-title")
                                                .min_w_0()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(4.0))
                                                .when(track_for_title.is_some(), |el| {
                                                    el.cursor_pointer().hover(|s| s.underline())
                                                })
                                                .when_some(track_for_title, |el, trk| {
                                                    el.on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.track_menu_open = false;
                                                            this.open_track_info(trk.clone());
                                                            cx.notify();
                                                        },
                                                    ))
                                                })
                                                .child(
                                                    div()
                                                        .min_w_0()
                                                        .text_size(px(theme::TEXT_LABEL_M))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(c(0xe6e6e6))
                                                        .truncate()
                                                        .child(
                                                            track
                                                                .map(|t| t.title.clone())
                                                                .unwrap_or_else(|| {
                                                                    "Моя волна".into()
                                                                }),
                                                        ),
                                                )
                                                .when_some(
                                                    track
                                                        .map(|t| t.version.clone())
                                                        .filter(|v| !v.is_empty()),
                                                    |el, ver| {
                                                        el.child(
                                                            div()
                                                                .text_size(px(theme::TEXT_LABEL_M))
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(col_enabled)
                                                                .truncate()
                                                                .child(ver),
                                                        )
                                                    },
                                                ),
                                        )
                                        .when(track.is_some_and(|t| t.explicit), |el| {
                                            el.child(icon(
                                                "exclamation_xxs",
                                                15.0,
                                                ca(0xffffff, 0x80),
                                            ))
                                        })
                                        .when(track.is_some(), |el| {
                                            el.child(
                                                div()
                                                    .id("player-track-more")
                                                    .size(px(22.0))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .flex_none()
                                                    .cursor_pointer()
                                                    .on_hover(cx.listener(|this, hovered, _, cx| {
                                                        this.hovered_player_btn = if *hovered {
                                                            Some("more")
                                                        } else if this.hovered_player_btn
                                                            == Some("more")
                                                        {
                                                            None
                                                        } else {
                                                            this.hovered_player_btn
                                                        };
                                                        cx.notify();
                                                    }))
                                                    .on_mouse_down(
                                                        MouseButton::Left,
                                                        |_, _, cx| cx.stop_propagation(),
                                                    )
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.volume_popover_open = false;
                                                        this.row_menu_track = None;
                                                        this.track_menu_submenu = None;
                                                        this.track_menu_open =
                                                            !this.track_menu_open;
                                                        cx.notify();
                                                    }))
                                                    .child(icon(
                                                        "more_xxs",
                                                        18.0,
                                                        if app.track_menu_open
                                                            || hov_btn == Some("more")
                                                        {
                                                            col_active
                                                        } else {
                                                            col_enabled
                                                        },
                                                    )),
                                            )
                                        }),
                                )
                                .child(
                                    div()
                                        .id("player-artist-link")
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_size(px(theme::TEXT_LABEL_M))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(ca(0xffffff, 0x8c))
                                        .when(!artist_list.is_empty(), |el| {
                                            let last = artist_list.len().saturating_sub(1);
                                            el.children(artist_list.into_iter().enumerate().map(
                                                |(i, artist)| {
                                                    let aid = artist.id;
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .flex_none()
                                                        .child(
                                                            div()
                                                                .id(("player-art", i))
                                                                .cursor_pointer()
                                                                .hover(|s| {
                                                                    s.text_color(c(0xe6e6e6))
                                                                })
                                                                .on_click(cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        cx.stop_propagation();
                                                                        this.track_menu_open =
                                                                            false;
                                                                        this.navigate(
                                                                            Page::Artist {
                                                                                id: aid.clone(),
                                                                            },
                                                                        );
                                                                        cx.notify();
                                                                    },
                                                                ))
                                                                .child(artist.name),
                                                        )
                                                        .when(i < last, |row| row.child(", "))
                                                },
                                            ))
                                        })
                                        .when(track.is_none(), |el| el.child("Нажмите ▶")),
                                ),
                        ),
                        ),
                )
                // ЦЕНТР: `sonata` 1-в-1 (`BaseSonataControlsDesktop`, 4760.js + 6bd1ef0d70f1ed98.css)
                // Все иконочные кнопки — `variant="text"` (без серого кружка, светлеет сама иконка!),
                // `Prev`/`Next` — `previous_xxs`/`next_xxs` вплотную к `play_filled_l`/`pause_filled_l` (`gap: 4px`)!
                .child({
                    let dislike_btn = div()
                        .id("player-dislike")
                        .relative()
                        .size(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(has_track, |el| el.cursor_pointer())
                        .on_hover(cx.listener(|this, hovered, _, cx| {
                            this.hovered_player_btn = if *hovered {
                                Some("dislike")
                            } else if this.hovered_player_btn == Some("dislike") {
                                None
                            } else {
                                this.hovered_player_btn
                            };
                            cx.notify();
                        }))
                        .when_some(track_clone_dislike, |el, trk| {
                            el.on_click(cx.listener(move |this, _, _, cx| {
                                let now = Instant::now();
                                let is_pending = this
                                    .pending_dislike
                                    .as_ref()
                                    .is_some_and(|(id, _)| id == &trk.id);
                                if is_pending || this.state.disliked {
                                    this.pending_dislike = None;
                                    this.player.send(Cmd::DislikeTrack(trk.clone(), None));
                                    this.notify_track_dislike(&trk, false);
                                } else {
                                    this.player.send(Cmd::DislikeTrack(trk.clone(), None));
                                    this.notify_track_dislike(&trk, true);
                                    this.pending_dislike = Some((
                                        trk.id.clone(),
                                        now + Duration::from_millis(1100),
                                    ));
                                }
                                cx.notify();
                            }))
                        })
                        .when(allow_tooltips && has_track && hov_btn == Some("dislike"), |el| {
                            el.child(render_tooltip(
                                if is_disliked {
                                    "Убрать дизлайк".into()
                                } else {
                                    "Не нравится".into()
                                },
                                None,
                            ))
                        })
                        .child(icon(
                            if is_disliked {
                                "disliked_xs"
                            } else {
                                "dislike_xs"
                            },
                            24.0,
                            if !has_track {
                                col_disabled
                            } else if is_disliked || hov_btn == Some("dislike") {
                                col_active
                            } else {
                                col_enabled
                            },
                        ));

                    let like_btn = div()
                        .id("player-like")
                        .relative()
                        .size(px(28.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .when(has_track, |el| el.cursor_pointer())
                        .on_hover(cx.listener(|this, hovered, _, cx| {
                            this.hovered_player_btn = if *hovered {
                                Some("like")
                            } else if this.hovered_player_btn == Some("like") {
                                None
                            } else {
                                this.hovered_player_btn
                            };
                            cx.notify();
                        }))
                        .when_some(track_clone_like, |el, trk| {
                            el.on_click(cx.listener(move |this, _, _, cx| {
                                let was_liked = this.player.is_liked(&trk.id);
                                this.player
                                    .send(Cmd::LikeTrack(trk.clone(), None));
                                this.notify_track_like(&trk, !was_liked);
                                if !was_liked {
                                    this.like_pop_until =
                                        Some(Instant::now() + Duration::from_millis(220));
                                    this.vibe.send(crate::vibe::Msg::Like);
                                }
                                cx.notify();
                            }))
                        })
                        .when(allow_tooltips && has_track && hov_btn == Some("like"), |el| {
                            el.child(render_tooltip(
                                if is_liked {
                                    "Удалить из «Мне нравится»".into()
                                } else {
                                    "Нравится".into()
                                },
                                None,
                            ))
                        })
                        .child(icon(
                            if is_liked { "liked_xs" } else { "like_xs" },
                            if like_popping { 27.0 } else { 24.0 },
                            if !has_track {
                                col_disabled
                            } else if is_liked || hov_btn == Some("like") {
                                col_active
                            } else {
                                col_enabled
                            },
                        ));

                    let (left_vote, right_vote) = if ms.show_dislike_button {
                        (dislike_btn, like_btn)
                    } else {
                        (like_btn, dislike_btn)
                    };

                    div()
                        .id("player-center-controls")
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(16.0))
                        .flex_none()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_hover(cx.listener(|this, hovered, _, cx| {
                            if *hovered {
                                this.player_controls_zones |= 2;
                            } else {
                                this.player_controls_zones &= !2;
                            }
                            cx.notify();
                        }))
                        .child(left_vote)
                        // Шаффл (`24px`, `xs`; отключён в Моей волне как в 5.84.1)
                        .child(
                            div()
                                .id("btn-shuffle")
                                .size(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(can_shuffle, |el| {
                                    el.cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.hovered_player_btn = if *hovered {
                                                Some("shuffle")
                                            } else if this.hovered_player_btn == Some("shuffle") {
                                                None
                                            } else {
                                                this.hovered_player_btn
                                            };
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_shuffle();
                                            cx.notify();
                                        }))
                                })
                                .child(icon(
                                    "shuffle_xs",
                                    24.0,
                                    if !can_shuffle {
                                        col_disabled
                                    } else if app.state.shuffle || hov_btn == Some("shuffle") {
                                        col_active
                                    } else {
                                        col_enabled
                                    },
                                )),
                        )
                        // Плотная тройка `sonataButtons`: `[Prev 20px] — 4px — [Play/Pause 40px] — 4px — [Next 20px]`
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                // Назад (`previous_xxs` `20px`, приглушена когда нет предыдущего трека!)
                                .child(
                                    div()
                                        .id("btn-prev")
                                        .size(px(28.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(can_prev, |el| {
                                            el.cursor_pointer()
                                                .on_hover(cx.listener(|this, hovered, _, cx| {
                                                    this.hovered_player_btn = if *hovered {
                                                        Some("prev")
                                                    } else if this.hovered_player_btn
                                                        == Some("prev")
                                                    {
                                                        None
                                                    } else {
                                                        this.hovered_player_btn
                                                    };
                                                    cx.notify();
                                                }))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.player.send(Cmd::Prev);
                                                    cx.notify();
                                                }))
                                        })
                                        .child(icon(
                                            "previous_xxs",
                                            if can_prev && hov_btn == Some("prev") {
                                                21.0
                                            } else {
                                                20.0
                                            },
                                            if !can_prev {
                                                col_disabled
                                            } else if hov_btn == Some("prev") {
                                                col_active
                                            } else {
                                                col_bright
                                            },
                                        )),
                                )
                                // Play/Pause (`play_filled_l` / `pause_filled_l` 40px -> 42px при наведении — 1-в-1 вырезка из 5.84.1!)
                                .child(
                                    div()
                                        .id("btn-play-pause")
                                        .size(px(42.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.hovered_player_btn = if *hovered {
                                                Some("play")
                                            } else if this.hovered_player_btn == Some("play") {
                                                None
                                            } else {
                                                this.hovered_player_btn
                                            };
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if this.state.track.is_none() {
                                                this.toggle_wave();
                                            } else {
                                                this.player.send(Cmd::PlayPause);
                                            }
                                            cx.notify();
                                        }))
                                        .child(icon(
                                            if app.state.playing {
                                                "pause_filled_l"
                                            } else {
                                                "play_filled_l"
                                            },
                                            if hov_btn == Some("play") { 42.0 } else { 40.0 },
                                            play_fill_color,
                                        )),
                                )
                                // Вперёд (`next_xxs` `20px`)
                                .child(
                                    div()
                                        .id("btn-next")
                                        .size(px(28.0))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(can_next, |el| {
                                            el.cursor_pointer()
                                                .on_hover(cx.listener(|this, hovered, _, cx| {
                                                    this.hovered_player_btn = if *hovered {
                                                        Some("next")
                                                    } else if this.hovered_player_btn
                                                        == Some("next")
                                                    {
                                                        None
                                                    } else {
                                                        this.hovered_player_btn
                                                    };
                                                    cx.notify();
                                                }))
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.player.send(Cmd::Next);
                                                    cx.notify();
                                                }))
                                        })
                                        .child(icon(
                                            "next_xxs",
                                            if can_next && hov_btn == Some("next") {
                                                21.0
                                            } else {
                                                20.0
                                            },
                                            if !can_next {
                                                col_disabled
                                            } else if hov_btn == Some("next") {
                                                col_active
                                            } else {
                                                col_bright
                                            },
                                        )),
                                ),
                        )
                        // Повтор (`24px`, `xs`, уважает `show_repeat_button_on_vibe`)
                        .child(
                            div()
                                .id("btn-repeat")
                                .relative()
                                .size(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(can_repeat, |el| {
                                    el.cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.hovered_player_btn = if *hovered {
                                                Some("repeat")
                                            } else if this.hovered_player_btn == Some("repeat") {
                                                None
                                            } else {
                                                this.hovered_player_btn
                                            };
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.cycle_repeat();
                                            cx.notify();
                                        }))
                                })
                                .when(allow_tooltips && can_repeat && hov_btn == Some("repeat"), |el| {
                                    el.child(render_tooltip(
                                        match app.state.repeat {
                                            Repeat::Off => "Повтор".into(),
                                            Repeat::All => "Повтор списка воспроизведения".into(),
                                            Repeat::One => "Повтор трека".into(),
                                        },
                                        None,
                                    ))
                                })
                                .child(icon(
                                    if app.state.repeat == Repeat::One {
                                        "repeat_one_xs"
                                    } else {
                                        "repeat_xs"
                                    },
                                    24.0,
                                    if !can_repeat {
                                        col_disabled
                                    } else if app.state.repeat != Repeat::Off
                                        || hov_btn == Some("repeat")
                                    {
                                        col_active
                                    } else {
                                        col_enabled
                                    },
                                )),
                        )
                        .child(right_vote)
                })
                // ПРАВО: `meta` (`gap: 16px`, `padding-inline-end: 8px`, компактные `28×28` text-кнопки без серого кружка!)
                .child(
                    div()
                        .flex_1()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .pr(px(8.0))
                        .child(
                            div()
                                .id("player-right-controls")
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(14.0))
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .on_hover(cx.listener(|this, hovered, _, cx| {
                                    if *hovered {
                                        this.player_controls_zones |= 4;
                                    } else {
                                        this.player_controls_zones &= !4;
                                    }
                                    cx.notify();
                                }))
                        .when(ms.always_show_timestamps && duration > 0.0, |el| {
                            el.child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(col_enabled)
                                    .child(format!(
                                        "{} / {}",
                                        format_secs(position),
                                        format_secs(duration)
                                    )),
                            )
                        })
                        // Текст песни (`24px`, реально `disabled` когда у трека нет текста — 1-в-1 с 7443.js!)
                        .child(
                            div()
                                .id("btn-lyrics")
                                .relative()
                                .size(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(has_lyrics, |el| {
                                    el.cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.hovered_player_btn = if *hovered {
                                                Some("lyrics")
                                            } else if this.hovered_player_btn == Some("lyrics") {
                                                None
                                            } else {
                                                this.hovered_player_btn
                                            };
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_lyrics_fullscreen();
                                            cx.notify();
                                        }))
                                })
                                .when(allow_tooltips && has_lyrics && hov_btn == Some("lyrics"), |el| {
                                    el.child(render_tooltip("Текст".into(), None))
                                })
                                .child(icon(
                                    "syncLyrics_xs",
                                    24.0,
                                    if !has_lyrics {
                                        col_disabled
                                    } else if app.lyrics_fullscreen || hov_btn == Some("lyrics") {
                                        col_active
                                    } else {
                                        col_enabled
                                    },
                                )),
                        )
                        // Очередь (`24px`)
                        .child(
                            div()
                                .id("btn-queue")
                                .relative()
                                .size(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(has_track, |el| {
                                    el.cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.hovered_player_btn = if *hovered {
                                                Some("queue")
                                            } else if this.hovered_player_btn == Some("queue") {
                                                None
                                            } else {
                                                this.hovered_player_btn
                                            };
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.toggle_queue_fullscreen();
                                            cx.notify();
                                        }))
                                        .on_mouse_down(
                                            MouseButton::Right,
                                            cx.listener(|this, _, _, cx| {
                                                this.queue_fullscreen = false;
                                                this.toggle_drawer(RightDrawer::Queue);
                                                cx.notify();
                                            }),
                                        )
                                })
                                .when(allow_tooltips && has_track && hov_btn == Some("queue"), |el| {
                                    el.child(render_tooltip("Очередь".into(), None))
                                })
                                .child(icon(
                                    "playQueue_xs",
                                    24.0,
                                    if !has_track {
                                        col_disabled
                                    } else if app.queue_fullscreen
                                        || app.drawer == RightDrawer::Queue
                                        || hov_btn == Some("queue")
                                    {
                                        col_active
                                    } else {
                                        col_enabled
                                    },
                                )),
                        )
                        // Скачать (`24px` 1-в-1 с 7443.js + полоска прогресса под иконкой при скачивании)
                        .child({
                            let is_downloading = track.is_some_and(|t| {
                                app.downloading_track_id.as_deref() == Some(t.id.as_str())
                            });
                            div()
                                .id("btn-download")
                                .relative()
                                .size(px(28.0))
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(px(1.0))
                                .when(has_track, |el| {
                                    el.cursor_pointer()
                                        .on_hover(cx.listener(|this, hovered, _, cx| {
                                            this.hovered_player_btn = if *hovered {
                                                Some("download")
                                            } else if this.hovered_player_btn == Some("download") {
                                                None
                                            } else {
                                                this.hovered_player_btn
                                            };
                                            cx.notify();
                                        }))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            if let Some(trk) = this.state.track.clone() {
                                                this.download_track(trk);
                                            }
                                            cx.notify();
                                        }))
                                })
                                .when(allow_tooltips && has_track && hov_btn == Some("download"), |el| {
                                    el.child(render_tooltip(
                                        "Скачать трек в файл".into(),
                                        None,
                                    ))
                                })
                                .child(icon(
                                    "download_xxs",
                                    24.0,
                                    if !has_track {
                                        col_disabled
                                    } else if is_downloading {
                                        c(theme::YELLOW)
                                    } else if hov_btn == Some("download") {
                                        col_active
                                    } else {
                                        col_enabled
                                    },
                                ))
                                .when(is_downloading, |el| {
                                    el.child(
                                        div()
                                            .w(px(18.0))
                                            .h(px(2.0))
                                            .rounded(px(1.0))
                                            .bg(c(theme::YELLOW)),
                                    )
                                })
                        })
                        // `HQ+` / кодек (`14px Bold`, `--ym-font-size-label-m`) или точная иконка `settings_xs` (`24px`) -> «Настройки звука» 5.84.1
                        .child(
                            div()
                                .id("btn-quality-badge")
                                .relative()
                                .h(px(28.0))
                                .min_w(px(28.0))
                                .px(px(2.0))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_center()
                                .text_size(px(theme::TEXT_LABEL_M))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if app.eq_modal_open || hov_btn == Some("quality") {
                                    col_active
                                } else {
                                    col_enabled
                                })
                                .on_hover(cx.listener(|this, hovered, _, cx| {
                                    this.hovered_player_btn = if *hovered {
                                        Some("quality")
                                    } else if this.hovered_player_btn == Some("quality") {
                                        None
                                    } else {
                                        this.hovered_player_btn
                                    };
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.volume_popover_open = false;
                                    this.close_track_menus();
                                    crate::ui::drawers::reset_eq_preset_dropdown();
                                    this.eq_modal_open = !this.eq_modal_open;
                                    cx.notify();
                                }))
                                .when(allow_tooltips && hov_btn == Some("quality"), |el| {
                                    let desc = if app.state.format.is_empty() {
                                        "Настройки звука и эквалайзер".to_string()
                                    } else {
                                        format!(
                                            "{}: {}",
                                            quality_badge.as_deref().unwrap_or("Аудио"),
                                            app.state.format
                                        )
                                    };
                                    el.child(render_tooltip(
                                        "Качество трека".into(),
                                        Some(desc),
                                    ))
                                })
                                .when_some(quality_badge.clone(), |el, label| el.child(label))
                                .when(quality_badge.is_none(), |el| {
                                    el.child(icon(
                                        "settings_xs",
                                        24.0,
                                        if app.eq_modal_open || hov_btn == Some("quality") {
                                            col_active
                                        } else {
                                            col_enabled
                                        },
                                    ))
                                }),
                        )
                        // КНОПКА ГРОМКОСТИ `ChangeVolume`: hover -> вертикальная капсула + осветление иконки,
                        // клик -> Mute/Unmute, колесо мыши -> громкость!
                        .child(
                            div()
                                .id("btn-volume-trigger")
                                .size(px(28.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .cursor_pointer()
                                .on_hover(cx.listener(|this, hovered, _, cx| {
                                    this.volume_btn_hovered = *hovered;
                                    cx.notify();
                                }))
                                .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
                                    cx.stop_propagation();
                                    let dy = f32::from(ev.delta.pixel_delta(px(20.0)).y);
                                    let dir = if this.mod_settings.invert_scroll_volume {
                                        -1.0
                                    } else {
                                        1.0
                                    };
                                    let mag = if ev.modifiers.shift { 0.01 } else { 0.02 };
                                    let step = if dy * dir > 0.0 { mag } else { -mag };
                                    this.set_volume(this.state.volume + step);
                                    this.config.save();
                                    cx.notify();
                                }))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.track_menu_open = false;
                                    if this.state.volume > 0.01 {
                                        this.set_volume(0.0);
                                    } else {
                                        this.set_volume(0.6);
                                    }
                                    this.config.save();
                                    cx.notify();
                                }))
                                .child(icon(
                                    if volume <= 0.01 {
                                        "volumeOff_xs"
                                    } else {
                                        "volume_xs"
                                    },
                                    24.0,
                                    if volume_visible {
                                        col_active
                                    } else {
                                        col_enabled
                                    },
                                )),
                        ),
                        ),
                ),
        )
        // ВЕРХНЯЯ ИНТЕРАКТИВНАЯ ПОЛОСКА ПЕРЕМОТКИ (`PlayerBarDesktopWithBackgroundProgressBar_slider`:
        // наведение сюда включает жёлтую 4px линию `#fed42b`, круглый жёлтый ползунок `12px` и капсулы `[00:10] ... [03:18]`!)
        .when(duration > 0.0, |el| {
            let active_f = app.seeking_progress.unwrap_or(frac).clamp(0.0, 1.0);
            el.child(
                div()
                    .id("player-timeline-hit")
                    .absolute()
                    .top(px(-5.0))
                    .left(px(6.0))
                    .right(px(6.0))
                    .h(px(14.0))
                    .cursor_pointer()
                    .flex()
                    .items_center()
                    .on_hover(cx.listener(|this, hovered, _, cx| {
                        this.timeline_slider_hovered = *hovered;
                        if !*hovered && this.seeking_progress.is_none() {
                            this.seek_hover_frac = None;
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.volume_popover_open = false;
                            this.track_menu_open = false;
                            if let Some(b) = this.seek_bar_bounds.get() {
                                let w = f32::from(b.size.width).max(1.0);
                                let x = (f32::from(ev.position.x - b.origin.x) / w).clamp(0.0, 1.0);
                                this.seeking_progress = Some(x);
                                this.player.seek(x * this.state.duration);
                                cx.notify();
                            }
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                        if let Some(b) = this.seek_bar_bounds.get() {
                            let w = f32::from(b.size.width).max(1.0);
                            let x = (f32::from(ev.position.x - b.origin.x) / w).clamp(0.0, 1.0);
                            if this.seeking_progress.is_some() {
                                this.seeking_progress = Some(x);
                                cx.notify();
                            } else {
                                this.seek_hover_frac = Some(x);
                                cx.notify();
                            }
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if let Some(x) = this.seeking_progress.take() {
                                this.player.seek(x * this.state.duration);
                                cx.notify();
                            }
                        }),
                    )
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .h(px(4.0))
                            .rounded(px(2.0))
                            .opacity(tl_t)
                            .bg(ca(0xffffff, 0x22))
                            .when_some(hover_frac.filter(|_| app.seeking_progress.is_none()), |bar, hf| {
                                bar.child(
                                    div()
                                        .absolute()
                                        .top_0()
                                        .left_0()
                                        .h_full()
                                        .rounded(px(2.0))
                                        .w(relative(hf.clamp(0.0, 1.0)))
                                        .bg(ca(0xffffff, 0x2a)),
                                )
                            })
                            .child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .left_0()
                                    .h_full()
                                    .rounded(px(2.0))
                                    .w(relative(active_f))
                                    .bg(c(theme::YELLOW)),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top(px(-4.0))
                                    .left(relative(active_f))
                                    .ml(px(-6.0))
                                    .size(px(12.0))
                                    .rounded(px(6.0))
                                    .bg(c(theme::YELLOW)),
                            ),
                    )
                    .child(
                        canvas(
                            move |bounds, _, _| {
                                seek_bounds_cell.set(Some(bounds));
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    ),
            )
        })
        // ВСПЛЫВАЮЩАЯ КАПСУЛА ГРОМКОСТИ `ChangeVolume_wrapperSlider` (1-в-1 с 5.84.1:
        // 44×216px, radius 22px, толстый 8px скруглённый трек + плавное перетаскивание 120 FPS!)
        .when(volume_visible, |el| {
            let pct = (volume * 100.0).round() as u32;
            let fill_px = if volume <= 0.004 {
                0.0
            } else {
                (volume * 164.0).max(8.0)
            };
            el.child(
                div()
                    .id("volume-popover-wrap")
                    .absolute()
                    .bottom(px(54.0 + vol_t * 10.0))
                    .right(px(10.0))
                    .pb(px(16.0))
                    .opacity(vol_t)
                    .on_scroll(|_, _, cx| cx.stop_propagation())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                        if this.dragging_volume {
                            if let Some(b) = this.volume_bar_bounds.get() {
                                let h = f32::from(b.size.height).max(1.0);
                                let y = 1.0
                                    - (f32::from(ev.position.y - b.origin.y) / h).clamp(0.0, 1.0);
                                this.set_volume_live(y);
                                cx.notify();
                            }
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            if this.dragging_volume {
                                this.dragging_volume = false;
                                this.config.save();
                                cx.notify();
                            }
                        }),
                    )
                    .on_hover(cx.listener(|this, hovered, _, cx| {
                        this.volume_pop_hovered = *hovered;
                        if *hovered {
                            this.player_controls_zones |= 8;
                        } else {
                            this.player_controls_zones &= !8;
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .id("volume-popover")
                            .w(px(44.0)) // `--width-slider: 2.75rem`
                            .h(px(216.0)) // `--height-slider: 13.5rem`
                            .py(px(12.0))
                            .rounded(px(22.0)) // `--ym-radius-size-xxl` (идеальная капсула!)
                            .bg(c(theme::BG_POPOVER))
                            .border_1()
                            .border_color(ca(0xffffff, 0x1e))
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_between()
                            .on_scroll(cx.listener(|this, ev: &ScrollEvent, _, cx| {
                                cx.stop_propagation();
                                let dy = f32::from(ev.delta.pixel_delta(px(20.0)).y);
                                let dir = if this.mod_settings.invert_scroll_volume {
                                    -1.0
                                } else {
                                    1.0
                                };
                                let mag = if ev.modifiers.shift { 0.01 } else { 0.02 };
                                let step = if dy * dir > 0.0 { mag } else { -mag };
                                this.set_volume(this.state.volume + step);
                                this.config.save();
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(12.0))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(c(theme::TEXT_SECONDARY))
                                    .child(format!("{pct}%")),
                            )
                            .child(
                                div()
                                    .id("volume-vslider")
                                    .relative()
                                    .w(px(28.0))
                                    .h(px(164.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_hover(cx.listener(|this, hovered, _, cx| {
                                        this.vol_slider_hovered = *hovered;
                                        cx.notify();
                                    }))
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                            cx.stop_propagation();
                                            this.dragging_volume = true;
                                            if let Some(b) = this.volume_bar_bounds.get() {
                                                let h = f32::from(b.size.height).max(1.0);
                                                let y = 1.0
                                                    - (f32::from(ev.position.y - b.origin.y) / h)
                                                        .clamp(0.0, 1.0);
                                                this.set_volume_live(y);
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    .on_mouse_up(
                                        MouseButton::Left,
                                        cx.listener(|this, _, _, cx| {
                                            if this.dragging_volume {
                                                this.dragging_volume = false;
                                                this.config.save();
                                                cx.notify();
                                            }
                                        }),
                                    )
                                    // Толстый 8px скруглённый трек (`0.5rem`) без круглой шайбы — 1-в-1 со скрином 5.84.1!
                                    .child(
                                        div()
                                            .relative()
                                            .w(px(8.0))
                                            .h_full()
                                            .rounded(px(4.0))
                                            .bg(ca(0xffffff, 0x24))
                                            .overflow_hidden()
                                            .when(fill_px > 0.0, |track| {
                                                track.child(
                                                    div()
                                                        .absolute()
                                                        .left_0()
                                                        .right_0()
                                                        .bottom_0()
                                                        .h(px(fill_px))
                                                        .rounded(px(4.0))
                                                        .bg(if app.vol_slider_hovered
                                                            || app.dragging_volume
                                                        {
                                                            c(theme::TEXT_WHITE)
                                                        } else {
                                                            ca(0xffffff, 0xe8)
                                                        }),
                                                )
                                            }),
                                    )
                                    .child(
                                        canvas(
                                            move |bounds, _, _| {
                                                vol_bounds_cell.set(Some(bounds));
                                            },
                                            |_, _, _, _| {},
                                        )
                                        .absolute()
                                        .inset_0(),
                                    ),
                            ),
                    ),
            )
        })
        // КОНТЕКСТНОЕ МЕНЮ ТРЕКА ПО КЛИКУ НА `...` (11 пунктов + подменю, 1-в-1 с 5.84.1, плавный fade + slide)
        .when_some(
            track
                .filter(|_| {
                    app.track_menu_open
                        || (app.anim_track_menu_pop > 0.01
                            && !crate::ui::track_menu::last_menu_was_row())
                })
                .cloned(),
            |el, trk| {
                el.child(crate::ui::track_menu::render_player_bar_track_menu(
                    app, trk, cx,
                ))
            },
        )
}
