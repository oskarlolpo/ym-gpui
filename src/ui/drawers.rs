//! Правые выдвижные панели (Очередь воспроизведения и Синхронный текст / Караоке),
//! модальное окно настройки «Моей волны» и полноэкранный режим Now Playing.

use crate::app::{RightDrawer, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::{cover_box, format_secs, icon};
use crate::vibe;
use gpui::prelude::FluentBuilder;
use gpui::{
    BoxShadow, Context, Corners, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    MouseMoveEvent, ParentElement, StatefulInteractiveElement, Styled, canvas, div,
    linear_color_stop, linear_gradient, point, px, relative,
};
use std::cell::Cell;
use std::sync::atomic::Ordering;
use yamusic_core::api::QUALITY;
use yamusic_core::data::images::Ask;
use yamusic_core::player::Cmd;

pub const EQ_THUMB_D: f32 = 15.0;

thread_local! {
    static EQ_PRESET_DROPDOWN_OPEN: Cell<bool> = const { Cell::new(false) };
}

pub fn reset_eq_preset_dropdown() {
    EQ_PRESET_DROPDOWN_OPEN.with(|f| f.set(false));
}

fn is_eq_preset_dropdown_open() -> bool {
    EQ_PRESET_DROPDOWN_OPEN.with(Cell::get)
}

fn set_eq_preset_dropdown_open(open: bool) {
    EQ_PRESET_DROPDOWN_OPEN.with(|f| f.set(open));
}

pub fn render_right_drawer(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let title = match app.drawer {
        RightDrawer::Queue => "Очередь",
        RightDrawer::Lyrics => "Текст песни",
        RightDrawer::TrackInfo | RightDrawer::None => "",
    };

    div()
        .w(px(theme::DRAWER_WIDTH + 10.0))
        .h_full()
        .flex_none()
        .bg(c(theme::BG_POPOVER))
        .rounded(theme::radius_xl())
        .border_1()
        .border_color(ca(0xffffff, 0x0f))
        .overflow_hidden()
        .flex()
        .flex_col()
        // Заголовок панели
        .child(
            div()
                .h(px(52.0))
                .px(px(16.0))
                .border_b_1()
                .border_color(theme::border_subtle())
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(17.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_WHITE))
                        .child(title),
                )
                .child(
                    div()
                        .id("close-drawer")
                        .size(px(28.0))
                        .rounded(px(14.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(theme::surface_hover()))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.drawer = RightDrawer::None;
                            cx.notify();
                        }))
                        .child(icon("close_xxs", 14.0, c(theme::TEXT_SECONDARY))),
                ),
        )
        // Содержимое панели
        .child(match app.drawer {
            RightDrawer::Queue => {
                crate::ui::queue::render_compact_queue_body(app, cx).into_any_element()
            }
            RightDrawer::Lyrics => render_lyrics_body(app).into_any_element(),
            RightDrawer::TrackInfo | RightDrawer::None => div().into_any_element(),
        })
}

fn render_lyrics_body(app: &YandexMusicApp) -> impl IntoElement {
    let pos = app.state.position;

    div()
        .id("drawer-lyrics-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&app.drawer_scroll)
        .p(px(18.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .when(app.lyrics_loading, |el| {
            el.child(
                div()
                    .text_size(px(14.0))
                    .text_color(c(theme::TEXT_SECONDARY))
                    .child("Загрузка текста..."),
            )
        })
        .when_some(app.lyrics_error.as_ref(), |el, err| {
            el.child(
                div()
                    .text_size(px(13.5))
                    .text_color(c(theme::TEXT_SECONDARY))
                    .child(format!("Текст недоступен: {err}")),
            )
        })
        .when_some(app.lyrics_data.as_ref(), |el, lyr| {
            if !lyr.synced.is_empty() {
                el.children(lyr.synced.iter().filter(|l| !l.text.is_empty()).map(|line| {
                    let active =
                        pos >= line.from && line.to.is_none_or(|to| pos < to);
                    let passed = line.to.is_some_and(|to| pos >= to);
                    div()
                        .text_size(if active { px(18.0) } else { px(15.0) })
                        .font_weight(if active {
                            gpui::FontWeight::BOLD
                        } else {
                            gpui::FontWeight::MEDIUM
                        })
                        .text_color(if active {
                            c(theme::TEXT_WHITE)
                        } else if passed {
                            c(theme::TEXT_MUTED)
                        } else {
                            c(theme::TEXT_SECONDARY)
                        })
                        .child(line.text.clone())
                }))
            } else if !lyr.text.is_empty() {
                el.children(lyr.text.iter().map(|line| {
                    div()
                        .text_size(px(14.5))
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child(line.clone())
                }))
            } else {
                el.child(
                    div()
                        .text_size(px(14.0))
                        .text_color(c(theme::TEXT_SECONDARY))
                        .child("Для этого трека текст отсутствует"),
                )
            }
        })
}

/// Модальное окно / поповер настройки «Моей волны» 5.84.1 (`VibeSettings_popover__VKqUc`,
/// `max-width: 25.625rem` = `410px`, `.VibeSettings_root__ufZlV`, `.RestrictionButton_button__eLMkU`).
pub fn render_wave_settings_modal(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let has_selection = !app.selected_wave_seeds.is_empty();
    let selected_count = app.selected_wave_seeds.len();

    div()
        .id("wave-settings-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .bg(ca(0x000000, 0xa8))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .on_click(cx.listener(|this, _, _, cx| {
            this.wave_settings_open = false;
            cx.notify();
        }))
        .child(
            div()
                .id("wave-settings-popover")
                .w(px(410.0))
                .max_w_full()
                .max_h(px(660.0))
                .p(px(18.0))
                .rounded(theme::radius_xl())
                .bg(c(theme::BG_POPOVER))
                .border_1()
                .border_color(theme::border_popover())
                .shadow(vec![gpui::BoxShadow {
                    color: ca(0x000000, 0xaa).into(),
                    offset: point(px(0.0), px(12.0)),
                    blur_radius: px(32.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .flex()
                .flex_col()
                .gap(px(18.0))
                .on_click(|_, _, cx| {
                    cx.stop_propagation();
                })
                // `.VibeSettings_header__OAWe2`
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .font_family(theme::FONT_HEADLINE)
                                        .text_size(px(20.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .child("Настройка волны"),
                                )
                                .when(has_selection, |el| {
                                    el.child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(c(theme::YELLOW))
                                            .child(format!(
                                                "Активно фильтров: {selected_count}"
                                            )),
                                    )
                                }),
                        )
                        // `.VibeSettings_actions__ckbMt`
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .id("wave-reset-btn")
                                        .h(px(32.0))
                                        .px(px(10.0))
                                        .rounded(theme::radius_pill())
                                        .bg(if has_selection {
                                            ca(0xffffff, 0x10)
                                        } else {
                                            ca(0xffffff, 0x05)
                                        })
                                        .when(has_selection, |el| {
                                            el.hover(|s| s.bg(ca(0xffffff, 0x1c)))
                                                .cursor_pointer()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.selected_wave_seeds.clear();
                                                    this.player.send(Cmd::TuneWave(Vec::new()));
                                                    cx.notify();
                                                }))
                                        })
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(5.0))
                                        .child(icon(
                                            "reset_xxs",
                                            14.0,
                                            if has_selection {
                                                c(theme::TEXT_WHITE)
                                            } else {
                                                ca(0xffffff, 0x38)
                                            },
                                        ))
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(if has_selection {
                                                    c(theme::TEXT_WHITE)
                                                } else {
                                                    ca(0xffffff, 0x38)
                                                })
                                                .child("Сброс"),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("close-wave-modal")
                                        .size(px(32.0))
                                        .rounded(theme::radius_pill())
                                        .bg(ca(0xffffff, 0x0a))
                                        .hover(|s| s.bg(ca(0xffffff, 0x1c)))
                                        .cursor_pointer()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.wave_settings_open = false;
                                            cx.notify();
                                        }))
                                        .child(icon("close_xxs", 14.0, c(theme::TEXT_PRIMARY))),
                                ),
                        ),
                )
                // `.VibeRestrictions_root__efJez`
                .child(
                    div()
                        .id("wave-groups-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .flex()
                        .flex_col()
                        .gap(px(20.0))
                        .when(app.wave_groups.is_empty(), |el| {
                            el.child(
                                div()
                                    .py(px(24.0))
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(icon("filter_xs", 24.0, c(theme::TEXT_MUTED)))
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child("Параметры волны ещё загружаются..."),
                                    ),
                            )
                        })
                        .children(app.wave_groups.iter().enumerate().map(|(gi, grp)| {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(c(theme::TEXT_SECONDARY))
                                        .child(grp.name.clone()),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap(px(8.0))
                                        .children(grp.options.iter().enumerate().map(|(oi, opt)| {
                                            let seed = opt.seed.clone();
                                            let is_any = opt.any;
                                            let group_seeds: Vec<String> =
                                                grp.options.iter().map(|o| o.seed.clone()).collect();
                                            let active = if is_any {
                                                !group_seeds.iter().any(|s| {
                                                    app.selected_wave_seeds.contains(s)
                                                })
                                            } else {
                                                app.selected_wave_seeds.contains(&seed)
                                            };

                                            // `.RestrictionButton_button__eLMkU` / `button_selected`:
                                            // яркий жёлтый контур — только для активного фильтра; «Любое» по умолчанию спокойное
                                            let is_custom_active = active && !is_any;
                                            div()
                                                .id(("wopt", gi * 100 + oi))
                                                .px(px(16.0))
                                                .py(px(9.0))
                                                .rounded(theme::radius_pill())
                                                .border_2()
                                                .border_color(if is_custom_active {
                                                    c(theme::YELLOW)
                                                } else if active {
                                                    ca(0xffffff, 0x45)
                                                } else {
                                                    ca(0x000000, 0x00)
                                                })
                                                .bg(if is_custom_active {
                                                    ca(theme::YELLOW, 0x1a)
                                                } else if active {
                                                    ca(0xffffff, 0x14)
                                                } else {
                                                    ca(0xffffff, 0x0a)
                                                })
                                                .hover(|s| {
                                                    if is_custom_active {
                                                        s.bg(ca(theme::YELLOW, 0x28))
                                                    } else {
                                                        s.bg(ca(0xffffff, 0x1c))
                                                    }
                                                })
                                                .cursor_pointer()
                                                .text_size(px(13.5))
                                                .font_weight(if active {
                                                    gpui::FontWeight::SEMIBOLD
                                                } else {
                                                    gpui::FontWeight::MEDIUM
                                                })
                                                .text_color(if active {
                                                    c(theme::TEXT_WHITE)
                                                } else {
                                                    c(theme::TEXT_PRIMARY)
                                                })
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.selected_wave_seeds
                                                        .retain(|s| !group_seeds.contains(s));
                                                    if !is_any && !seed.is_empty() {
                                                        this.selected_wave_seeds.push(seed.clone());
                                                    }
                                                    let seeds = this.selected_wave_seeds.clone();
                                                    this.player.send(Cmd::TuneWave(seeds));
                                                    cx.notify();
                                                }))
                                                .child(opt.name.clone())
                                        })),
                                )
                        })),
                ),
        )
}

/// Полноэкранный плеер Now Playing / Моя волна (как в 5.84.1).
pub fn render_fullscreen_vibe(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    div()
        .id("fullscreen-vibe-root")
        .relative()
        .flex_1()
        .min_h_0()
        .occlude()
        .overflow_hidden()
        .bg(c(0x121212))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        // Живое свечение «Моей волны» прямо позади обложки (включается настройкой `fullscreen_vibe_glow`)
        .when_some(app.vibe_frame.clone(), |el, frame| {
            let scale_pct = app.mod_settings.scale_percent;
            el.child(
                div().absolute().inset_0().child(
                    canvas(
                        |_, _, _| {},
                        move |bounds, _, window, _| {
                            let vp = window.viewport_size();
                            let side = vibe::canvas_side_scaled(
                                f32::from(vp.width),
                                f32::from(vp.height),
                                scale_pct,
                            );
                            let cx = f32::from(bounds.origin.x)
                                + f32::from(bounds.size.width) * 0.5;
                            let cy = f32::from(bounds.origin.y)
                                + f32::from(bounds.size.height) * 0.5
                                - 32.0;
                            if let Some((visible, image_bounds)) =
                                vibe::frame_bounds(cx, cy, side, &frame)
                            {
                                let _ = window.paint_image(
                                    visible,
                                    image_bounds,
                                    Corners::default(),
                                    frame.image,
                                    0,
                                    false,
                                );
                            }
                        },
                    )
                    .size_full(),
                ),
            )
        })
        // Единая колонка: кнопки ВНУТРИ обложки, название + артист + полоска прогресса СНАРУЖИ, без текста песни
        .child(render_fullscreen_poster_column(app, false, true, cx))
        // Круглая кнопка закрытия `v` сверху справа (1-в-1 с классическим полноэкранным плеером)
        .child(
            div()
                .id("exit-fullscreen")
                .absolute()
                .top(px(16.0))
                .right(px(24.0))
                .size(px(36.0))
                .rounded(px(18.0))
                .bg(ca(0xffffff, 0x16))
                .hover(|s| s.bg(ca(0xffffff, 0x26)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.fullscreen_vibe = false;
                    cx.notify();
                }))
                .child(icon("arrowDown_xxs", 16.0, c(theme::TEXT_WHITE))),
        )
}

/// Общая левая колонка полноэкранного плеера (`FullscreenPlayerDesktopContent`):
/// обложка `384×384` с тенью и крупными 1-в-1 кнопками (`64×64` / `46×46` / `44×44`), название (+ explicit),
/// кликабельные ссылки на каждого исполнителя и прогрессбар с ползунком `12px` и таймкодами при наведении.
pub fn render_fullscreen_poster_column(
    app: &YandexMusicApp,
    in_queue_mode: bool,
    hide_lyrics_btn: bool,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let track = app.state.track.as_ref();
    let duration = app.state.duration.max(0.0);
    let pos = app
        .lyrics_seeking
        .map(|f| f * duration)
        .unwrap_or(app.anim_smooth_pos);
    let frac = if duration > 0.0 {
        (pos / duration).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let seek_bounds = app.lyrics_seek_bounds.clone();
    let cov_hover_t = app.anim_lyrics_cover_hover.clamp(0.0, 1.0);
    let seek_hover_t = app.anim_lyrics_seek_hover.clamp(0.0, 1.0);
    let artist_list: Vec<_> = track.map(|t| t.artist_list.clone()).unwrap_or_default();
    let is_liked = track.is_some_and(|t| app.player.is_liked(&t.id));
    let trk_like = track.cloned();
    let repeat_mode = app.state.repeat;
    let is_wave = matches!(
        app.state.source,
        yamusic_core::player::Source::Wave | yamusic_core::player::Source::Seed { .. }
    );
    let can_shuffle = !is_wave;
    let can_prev = track.is_some() && (app.tracks_played_in_session > 0 || pos >= 3.0);
    let is_shuffle = app.state.shuffle;
    let menu_open_fs = (app.lyrics_fullscreen || app.queue_fullscreen || app.fullscreen_vibe)
        && app.row_menu_track.is_some();
    let lyrics_active = !in_queue_mode && app.fullscreen_lyrics_shown;
    let btn_bg = ca(0x141414, 0xd8);
    let btn_bg_hover = ca(0x282828, 0xea);
    let btn_bg_active = ca(0x282828, 0xee);

    div()
        .w(px(392.0))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .child(
            div()
                .id("lyrics-cover-toggle")
                .relative()
                .size(px(384.0))
                .rounded(px(8.0))
                .overflow_hidden()
                .shadow(vec![BoxShadow {
                    color: ca(0x000000, 0x59).into(),
                    offset: point(px(0.0), px(12.0)),
                    blur_radius: px(28.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .on_hover(cx.listener(|this, hovered, _, cx| {
                    this.lyrics_cover_hovered = *hovered;
                    cx.notify();
                }))
                .child(cover_box(
                    app,
                    track.and_then(|t| t.cover_url(400)).as_deref(),
                    384.0,
                    px(8.0),
                    Ask::Never,
                ))
                // Оверлей `FullscreenPlayerDesktopControls` 1-в-1 (`media_1798528964833_c53d0699.jpg`):
                // крупные круги `64×64` (Очередь, Play, ..., Текст, Лайк), `46×46` (Prev/Next), `44×44` (Shuffle/Repeat).
                .when(cov_hover_t > 0.01, |el| {
                    el.child(
                        div()
                            .id("lyrics-cover-controls")
                            .absolute()
                            .inset_0()
                            .rounded(px(8.0))
                            .opacity(cov_hover_t)
                            .bg(ca(0x000000, 0x56))
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .justify_between()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.player.send(Cmd::PlayPause);
                                cx.notify();
                            }))
                            // Row 1: правый верхний угол — Очередь (`64×64`, иконка `28px`)
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .justify_end()
                                    .child(
                                        div()
                                            .id("fs-ov-queue")
                                            .size(px(64.0))
                                            .rounded(px(32.0))
                                            .bg(if in_queue_mode { btn_bg_active } else { btn_bg })
                                            .hover(move |s| s.bg(btn_bg_hover))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.toggle_fullscreen_queue_panel();
                                                cx.notify();
                                            }))
                                            .child(icon(
                                                "playQueue_xs",
                                                28.0,
                                                c(theme::TEXT_WHITE),
                                            )),
                                    ),
                            )
                            // Row 2: 3-частная сетка `SonataFullscreenControlsDesktop`:
                            // `[44px Shuffle/распор]` — 16px — `[46px Prev][64px Play][46px Next]` — 16px — `[44px Repeat]`
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(16.0))
                                    // Левый слот `44px` держит Play строго по центру обложки
                                    .child(
                                        div()
                                            .w(px(44.0))
                                            .h(px(44.0))
                                            .flex_none()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .when(can_shuffle, |slot| {
                                                slot.child(
                                                    div()
                                                        .id("fs-ov-shuffle")
                                                        .size(px(44.0))
                                                        .rounded(px(22.0))
                                                        .bg(if is_shuffle {
                                                            btn_bg_active
                                                        } else {
                                                            btn_bg
                                                        })
                                                        .hover(move |s| s.bg(btn_bg_hover))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.toggle_shuffle();
                                                            cx.notify();
                                                        }))
                                                        .child(icon(
                                                            "shuffle_xs",
                                                            22.0,
                                                            if is_shuffle {
                                                                c(theme::TEXT_WHITE)
                                                            } else {
                                                                ca(0xffffff, 0xb8)
                                                            },
                                                        )),
                                                )
                                            }),
                                    )
                                    // Центральная тройка `sonataButtons` (`gap: 8px`)
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .justify_center()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .id("fs-ov-prev")
                                                    .size(px(46.0))
                                                    .rounded(px(23.0))
                                                    .bg(if can_prev {
                                                        btn_bg
                                                    } else {
                                                        ca(0x141414, 0x80)
                                                    })
                                                    .when(can_prev, |b| {
                                                        b.hover(move |s| s.bg(btn_bg_hover))
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(
                                                                |this, _, _, cx| {
                                                                    cx.stop_propagation();
                                                                    this.player.send(Cmd::Prev);
                                                                    cx.notify();
                                                                },
                                                            ))
                                                    })
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(icon(
                                                        "previous_xxs",
                                                        22.0,
                                                        if can_prev {
                                                            c(theme::TEXT_WHITE)
                                                        } else {
                                                            ca(0xffffff, 0x36)
                                                        },
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .id("fs-ov-play")
                                                    .size(px(64.0))
                                                    .rounded(px(32.0))
                                                    .bg(btn_bg)
                                                    .hover(move |s| s.bg(btn_bg_hover))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.player.send(Cmd::PlayPause);
                                                        cx.notify();
                                                    }))
                                                    .child(
                                                        div()
                                                            .when(!app.state.playing, |d| {
                                                                d.pl(px(3.0))
                                                            })
                                                            .child(icon(
                                                                if app.state.playing {
                                                                    "pause_m"
                                                                } else {
                                                                    "play_m"
                                                                },
                                                                28.0,
                                                                c(theme::TEXT_WHITE),
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .id("fs-ov-next")
                                                    .size(px(46.0))
                                                    .rounded(px(23.0))
                                                    .bg(btn_bg)
                                                    .hover(move |s| s.bg(btn_bg_hover))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.player.send(Cmd::Next);
                                                        cx.notify();
                                                    }))
                                                    .child(icon(
                                                        "next_xxs",
                                                        22.0,
                                                        c(theme::TEXT_WHITE),
                                                    )),
                                            ),
                                    )
                                    // Правый слот `44px`: Repeat
                                    .child(
                                        div()
                                            .w(px(44.0))
                                            .h(px(44.0))
                                            .flex_none()
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child(
                                                div()
                                                    .id("fs-ov-repeat")
                                                    .size(px(44.0))
                                                    .rounded(px(22.0))
                                                    .bg(if repeat_mode
                                                        != yamusic_core::player::Repeat::Off
                                                    {
                                                        btn_bg_active
                                                    } else {
                                                        btn_bg
                                                    })
                                                    .hover(move |s| s.bg(btn_bg_hover))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        cx.stop_propagation();
                                                        this.cycle_repeat();
                                                        cx.notify();
                                                    }))
                                                    .child(icon(
                                                        if repeat_mode
                                                            == yamusic_core::player::Repeat::One
                                                        {
                                                            "repeat_one_xs"
                                                        } else {
                                                            "repeat_xs"
                                                        },
                                                        22.0,
                                                        if repeat_mode
                                                            != yamusic_core::player::Repeat::Off
                                                        {
                                                            c(theme::TEXT_WHITE)
                                                        } else {
                                                            ca(0xffffff, 0xb8)
                                                        },
                                                    )),
                                            ),
                                    ),
                            )
                            // Row 3: `[... 64px]` слева, `[Текст 64px]` по центру (скрыт в vibe-режиме), `[♡ 64px]` справа
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .id("fs-ov-more")
                                            .relative()
                                            .size(px(64.0))
                                            .rounded(px(32.0))
                                            .bg(if menu_open_fs { btn_bg_active } else { btn_bg })
                                            .hover(move |s| s.bg(btn_bg_hover))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                cx.stop_propagation();
                                                if this.row_menu_track.is_some() {
                                                    this.row_menu_track = None;
                                                    this.track_menu_submenu = None;
                                                } else if let Some(t) = this.state.track.clone() {
                                                    this.row_menu_track = Some(t);
                                                    this.track_menu_submenu = None;
                                                }
                                                cx.notify();
                                            }))
                                            .child(icon("more_xxs", 28.0, c(theme::TEXT_WHITE)))
                                            .child(
                                                canvas(
                                                    |bounds, _, _| {
                                                        crate::ui::track_menu::set_fs_more_bounds(
                                                            Some(bounds),
                                                        );
                                                    },
                                                    |_, _, _, _| {},
                                                )
                                                .absolute()
                                                .inset_0(),
                                            ),
                                    )
                                    .when(!hide_lyrics_btn, |row| {
                                        row.child(
                                            div()
                                                .id("fs-ov-lyrics")
                                                .size(px(64.0))
                                                .rounded(px(32.0))
                                                .bg(if lyrics_active {
                                                    btn_bg_active
                                                } else {
                                                    btn_bg
                                                })
                                                .hover(move |s| s.bg(btn_bg_hover))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .cursor_pointer()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_fullscreen_lyrics_panel();
                                                    cx.notify();
                                                }))
                                                .child(icon(
                                                    "syncLyrics_xs",
                                                    26.0,
                                                    if lyrics_active {
                                                        c(theme::TEXT_WHITE)
                                                    } else {
                                                        ca(0xffffff, 0xc8)
                                                    },
                                                )),
                                        )
                                    })
                                    .child(
                                        div()
                                            .id("fs-ov-like")
                                            .size(px(64.0))
                                            .rounded(px(32.0))
                                            .bg(btn_bg)
                                            .hover(move |s| s.bg(btn_bg_hover))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .cursor_pointer()
                                            .when_some(trk_like, |b, trk| {
                                                b.on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    let was_liked = this.player.is_liked(&trk.id);
                                                    this.player.send(Cmd::LikeTrack(
                                                        trk.clone(),
                                                        None,
                                                    ));
                                                    this.notify_track_like(&trk, !was_liked);
                                                    cx.notify();
                                                }))
                                            })
                                            .child(icon(
                                                if is_liked { "liked_xs" } else { "like_xs" },
                                                26.0,
                                                c(theme::TEXT_WHITE),
                                            )),
                                    ),
                            ),
                    )
                }),
        )
        .child(
            div()
                .w(px(384.0))
                .mt(px(22.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(px(6.0))
                .child(
                    div()
                        .text_size(px(theme::TEXT_LABEL_L))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_WHITE))
                        .truncate()
                        .child(
                            track
                                .map(|t| t.title.clone())
                                .unwrap_or_else(|| "Моя волна".into()),
                        ),
                )
                .when(track.is_some_and(|t| t.explicit), |el| {
                    el.child(icon("exclamation_xxs", 15.0, ca(0xffffff, 0x80)))
                }),
        )
        .child(
            div()
                .w(px(384.0))
                .mt(px(4.0))
                .flex()
                .flex_row()
                .flex_wrap()
                .justify_center()
                .text_size(px(theme::TEXT_LABEL_M))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(ca(0xffffff, 0x8c))
                .children({
                    let last = artist_list.len().saturating_sub(1);
                    let mut nodes = Vec::with_capacity(artist_list.len());
                    for (i, artist) in artist_list.into_iter().enumerate() {
                        let aid = artist.id;
                        nodes.push(
                            div()
                                .flex()
                                .flex_row()
                                .child(
                                    div()
                                        .id(("lyr-art", i))
                                        .cursor_pointer()
                                        .hover(|s| s.text_color(c(theme::TEXT_WHITE)))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.lyrics_fullscreen = false;
                                            this.queue_fullscreen = false;
                                            this.navigate(crate::app::Page::Artist {
                                                id: aid.clone(),
                                            });
                                            cx.notify();
                                        }))
                                        .child(artist.name),
                                )
                                .when(i < last, |row| row.child(", ")),
                        );
                    }
                    nodes
                }),
        )
        // Чистый прогрессбар шириной по обложке (`384px`), БЕЗ лишних кнопок под ним!
        // При наведении плавно появляются круглый белый ползунок `12px` и таймкоды `MM:SS` (`media_1798477076770_a9d5f598.jpg`).
        .child(
            div()
                .id("lyrics-seek-wrap")
                .relative()
                .w(px(384.0))
                .mt(px(14.0))
                .flex()
                .flex_col()
                .on_hover(cx.listener(|this, hovered, _, cx| {
                    this.lyrics_seek_hovered = *hovered;
                    cx.notify();
                }))
                .child(
                    div()
                        .id("lyrics-seek-bar")
                        .relative()
                        .w_full()
                        .h(px(20.0))
                        .flex()
                        .items_center()
                        .cursor_pointer()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                if let Some(b) = this.lyrics_seek_bounds.get() {
                                    let w = f32::from(b.size.width).max(1.0);
                                    let x = (f32::from(ev.position.x - b.origin.x) / w)
                                        .clamp(0.0, 1.0);
                                    this.lyrics_seeking = Some(x);
                                    this.player.seek(x * this.state.duration);
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                            if this.lyrics_seeking.is_some() {
                                if let Some(b) = this.lyrics_seek_bounds.get() {
                                    let w = f32::from(b.size.width).max(1.0);
                                    let x = (f32::from(ev.position.x - b.origin.x) / w)
                                        .clamp(0.0, 1.0);
                                    this.lyrics_seeking = Some(x);
                                    cx.notify();
                                }
                            }
                        }))
                        .on_mouse_up(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                if let Some(x) = this.lyrics_seeking.take() {
                                    this.player.seek(x * this.state.duration);
                                    cx.notify();
                                }
                            }),
                        )
                        .on_mouse_up_out(
                            MouseButton::Left,
                            cx.listener(|this, _, _, cx| {
                                if let Some(x) = this.lyrics_seeking.take() {
                                    this.player.seek(x * this.state.duration);
                                    cx.notify();
                                }
                            }),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(3.0))
                                .rounded(px(2.0))
                                .bg(ca(0xffffff, 0x26))
                                .overflow_hidden()
                                .child(div().h_full().w(relative(frac)).bg(c(theme::TEXT_WHITE))),
                        )
                        .when(seek_hover_t > 0.01, |el| {
                            el.child(
                                div()
                                    .absolute()
                                    .left(relative(frac))
                                    .ml(px(-6.0))
                                    .size(px(12.0))
                                    .rounded(px(6.0))
                                    .opacity(seek_hover_t)
                                    .bg(c(theme::TEXT_WHITE)),
                            )
                        })
                        .child(
                            canvas(
                                move |bounds, _, _| {
                                    seek_bounds.set(Some(bounds));
                                },
                                |_, _, _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(22.0))
                        .left_0()
                        .right_0()
                        .h(px(16.0))
                        .opacity(seek_hover_t)
                        .flex()
                        .flex_row()
                        .justify_between()
                        .text_size(px(11.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(ca(0xffffff, 0x80))
                        .child(format_secs(pos))
                        .child(format_secs(duration)),
                ),
        )
}

/// Полноэкранный 1-в-1 экран синхронизированного текста песни (`SyncLyricsModal` /
/// `FullscreenPlayerDesktopContent` из официального клиента 5.84.1):
/// - Заливка всего окна глубоким оттенком цвета обложки.
/// - Сверху справа круглая кнопка со стрелкой вниз (`v`) для сворачивания.
/// - Слева: общая колонка `render_fullscreen_poster_column` (`384×384`, 3×3 hover-оверлей, прогрессбар).
/// - Справа: крупный центрированный синхронный текст с 4 пульсирующими точками на проигрышах,
///   плавным затуханием соседних строк и перемоткой по клику на любую строку.
pub fn render_fullscreen_lyrics(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let track = app.state.track.as_ref();
    let duration = app.state.duration.max(0.0);
    let pos = app
        .lyrics_seeking
        .map(|f| f * duration)
        .unwrap_or(app.anim_smooth_pos);
    let bg = theme::fullscreen_lyrics_bg(track.and_then(|t| t.color));
    let mut bg_clear = bg;
    bg_clear.a = 0.0;
    let open_t = app.anim_lyrics_open.clamp(0.0, 1.0);
    let slide_y = (1.0 - open_t) * 140.0;
    let lyr_t = app.anim_lyrics_has_text.clamp(0.0, 1.0);

    // Определяем инструментальный проигрыш (4 пульсирующие точки)
    let show_dots = if let Some(lyr) = app.lyrics_data.as_ref() {
        let lines: Vec<_> = lyr.synced.iter().filter(|l| !l.text.is_empty()).collect();
        if lines.is_empty() {
            false
        } else {
            let in_line = lines
                .iter()
                .any(|line| pos >= line.from && line.to.is_none_or(|to| pos < to));
            pos < lines[0].from || !in_line
        }
    } else {
        false
    };

    div()
        .id("fullscreen-lyrics-root")
        .absolute()
        .top(px(theme::TITLEBAR_HEIGHT + slide_y))
        .left_0()
        .right_0()
        .bottom_0()
        .when(app.lyrics_fullscreen, |el| el.occlude())
        .opacity(open_t)
        .bg(bg)
        .overflow_hidden()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .px(px(52.0))
        .gap(px(40.0 * lyr_t))
        // ЛЕВАЯ КОЛОНКА (при скрытом/отсутствующем тексте плавно встаёт строго по центру экрана 1-в-1 с 5.84.1!)
        .child(render_fullscreen_poster_column(app, false, false, cx))
        // ПРАВАЯ КОЛОНКА: плавно скрывается при отсутствии текста (`lyr_t -> 0`),
        // без подсветки строк при наведении и с центрированием активной строки.
        .when(lyr_t > 0.01, |root| {
            root.child(
                div()
                    .relative()
                    .w(relative(lyr_t * 0.56))
                    .h_full()
                    .min_w_0()
                    .opacity(lyr_t)
                    .overflow_hidden()
                    .child(
                        div()
                            .id("fullscreen-lyrics-scroll")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&app.lyrics_scroll)
                            .px(px(24.0))
                            .pt(px(310.0))
                            .pb(px(360.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(22.0))
                            .when(show_dots, |el| {
                                el.child(
                                    div()
                                        .pb(px(16.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_center()
                                        .gap(px(10.0))
                                        .children((0..4).map(|i| {
                                            let phase =
                                                (pos * 2.6 - i as f32 * 0.55).sin() * 0.5 + 0.5;
                                            let alpha =
                                                (0x30 as f32 + phase * 0x70 as f32) as u8;
                                            let sz = 12.0 + phase * 3.5;
                                            div()
                                                .size(px(sz))
                                                .rounded(px(sz * 0.5))
                                                .bg(ca(0xffffff, alpha))
                                        })),
                                )
                            })
                            .when(app.lyrics_loading, |el| {
                                el.child(
                                    div()
                                        .text_size(px(20.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(ca(0xffffff, 0x70))
                                        .child("Загрузка текста..."),
                                )
                            })
                            .when_some(app.lyrics_data.as_ref(), |el, lyr| {
                                if !lyr.synced.is_empty() {
                                    let active_f = app.anim_lyrics_active_f;
                                    let non_empty: Vec<_> =
                                        lyr.synced.iter().filter(|l| !l.text.is_empty()).collect();
                                    el.children(non_empty.into_iter().enumerate().map(
                                        |(i, line)| {
                                            let signed = i as f32 - active_f;
                                            let dist = signed.abs();
                                            // Точные правила `SyncLyricsScroller` из `adc6433d774e1e71.css`:
                                            // активная: opacity 1.0 + scale ~1.2×; пройденные сверху НЕ исчезают (серые 0.22)!
                                            // следующая (+1): 0.34; остальные: 0.16..0.22.
                                            let alpha_f: f32 = if dist < 1.0 {
                                                let base = if signed > 0.0 { 0.34 } else { 0.24 };
                                                1.0 - dist * (1.0 - base)
                                            } else if signed < 0.0 {
                                                (0.24 - (dist - 1.0) * 0.025).max(0.12)
                                            } else {
                                                (0.34 - (dist - 1.0) * 0.09).max(0.12)
                                            };
                                            let alpha = (alpha_f * 255.0).round() as u8;
                                            let focus = (1.0 - dist).clamp(0.0, 1.0);
                                            let font_sz = 26.0 + focus * 6.0;
                                            let target_time = line.from;
                                            div()
                                                .id(("fs-lyric-line", i))
                                                .w_full()
                                                .max_w(px(620.0))
                                                .px(px(12.0))
                                                .py(px(4.0))
                                                .rounded(px(10.0))
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.player.seek(target_time);
                                                    this.state.position = target_time;
                                                    this.anim_smooth_pos = target_time;
                                                    this.lyrics_last_active.set(None);
                                                    cx.notify();
                                                }))
                                                .font_family(theme::FONT_HEADLINE)
                                                .text_size(px(font_sz))
                                                .line_height(px(font_sz + 8.0))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_center()
                                                .text_color(ca(0xffffff, alpha))
                                                .child(line.text.clone())
                                        },
                                    ))
                                } else {
                                    el.children(lyr.text.iter().enumerate().map(|(i, line)| {
                                        div()
                                            .id(("fs-plain-line", i))
                                            .w_full()
                                            .max_w(px(620.0))
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(24.0))
                                            .line_height(px(34.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_center()
                                            .text_color(ca(0xffffff, 0x8a))
                                            .child(line.clone())
                                    }))
                                }
                            }),
                    )
                    // Верхняя и нижняя плавные градиентные маски `5rem` (80px) в цвет фона (`adc6433d774e1e71.css`)
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .h(px(80.0))
                            .bg(linear_gradient(
                                180.0,
                                linear_color_stop(bg, 0.0),
                                linear_color_stop(bg_clear, 1.0),
                            )),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(px(80.0))
                            .bg(linear_gradient(
                                0.0,
                                linear_color_stop(bg, 0.0),
                                linear_color_stop(bg_clear, 1.0),
                            )),
                    ),
            )
        })
        // Кнопка закрытия `v` всегда последним слоем, чтобы маска текста её не перекрывала!
        .child(
            div()
                .id("close-fullscreen-lyrics")
                .absolute()
                .top(px(20.0))
                .right(px(24.0))
                .size(px(40.0))
                .rounded(px(20.0))
                .bg(ca(0xffffff, 0x16))
                .hover(|s| s.bg(ca(0xffffff, 0x28)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.lyrics_fullscreen = false;
                    cx.notify();
                }))
                .child(icon("arrowDown_xs", 20.0, c(theme::TEXT_WHITE))),
        )
}

/// Компактный поповер «Настройки звука» 1-в-1 с Яндекс Музыкой `5.84.1`:
/// - Заякорен справа снизу над кнопкой `HQ+`, ширина `396px`, скругление `16px`, фон `#1a1a1a`.
/// - Выбор качества звука (`Превосходное` / `Оптимальное` / `Экономичное`) с галочкой `✓`.
/// - Секция «Эквалайзер» с жёлтым iOS-тумблером (`32×20px`), 11 вертикальными ползунками
///   (`уровень` + 10 полос `60..16k`, без соединительной линии — 1-в-1 с оригиналом), шкалой
///   `12dB / 0dB / -12dB` и выпадающим списком всех 19 пресетов `yamusic_core::audio::eq::PRESETS`.
pub fn render_audio_eq_modal(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    const TRACK_H: f32 = 144.0;
    const THUMB_D: f32 = EQ_THUMB_D;
    const THUMB_R: f32 = THUMB_D * 0.5;
    const FREQ_LABELS: [&str; 10] = [
        "60", "170", "310", "600", "1k", "3k", "6k", "12k", "14k", "16k",
    ];
    const QUALITY_ROWS: [(u8, &str, &str); 3] = [
        (
            0,
            "Превосходное",
            "Музыка в lossless и других высококачественных форматах для быстрого интернета и хорошей акустики",
        ),
        (
            1,
            "Оптимальное",
            "Сбалансированный звук для большинства устройств",
        ),
        (
            2,
            "Экономичное",
            "Стабильное звучание при медленном интернете",
        ),
    ];

    let eq_on = app.config.eq_on;
    let preamp = app.config.eq_preamp.clamp(0.5, 1.5);
    let preamp_frac = ((preamp - 0.5) / 1.0).clamp(0.0, 1.0);
    let preamp_bounds = app.eq_preamp_bounds.clone();
    let gains = app.config.eq_gains;
    let presets = yamusic_core::audio::eq::PRESETS;
    let active_preset_name = presets
        .get(app.config.eq_preset)
        .map(|(name, _)| *name)
        .unwrap_or("Своя настройка");
    let dropdown_open = is_eq_preset_dropdown_open();

    let thumb_border = if eq_on {
        c(theme::YELLOW)
    } else {
        c(0x333333)
    };
    let thumb_fill = c(theme::BG_THUMB);
    let track_color = c(0x333333);
    let label_color = if eq_on {
        ca(0xffffff, 0x80)
    } else {
        c(0x4d4d4d)
    };

    let open = app.eq_modal_open;
    let t = app.anim_eq_pop.clamp(0.0, 1.0);
    let eq_t = app.anim_eq_enabled.clamp(0.0, 1.0);
    let slide_y = (1.0 - t) * 8.0;

    div()
        .id("eq-modal-backdrop")
        .absolute()
        .inset_0()
        .when(open, |el| {
            el.occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.eq_dragging_band.is_some() || this.eq_dragging_preamp {
                        this.eq_dragging_band = None;
                        this.eq_dragging_preamp = false;
                        this.config.save();
                    }
                    set_eq_preset_dropdown_open(false);
                    this.eq_modal_open = false;
                    cx.notify();
                }),
            )
        })
        .child(
            div()
                .id("eq-modal-card")
                .absolute()
                .bottom(px(12.0 - slide_y))
                .right(px(16.0))
                .w(px(430.0))
                .occlude()
                .opacity(t)
                .rounded(px(16.0))
                .bg(c(0x181818))
                .border_1()
                .border_color(ca(0xffffff, 0x10))
                .shadow(vec![BoxShadow {
                    color: ca(0x000000, 0x66).into(),
                    offset: point(px(0.0), px(8.0)),
                    blur_radius: px(24.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .flex()
                .flex_col()
                .when(open, |el| {
                    el.on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                            if is_eq_preset_dropdown_open() {
                                set_eq_preset_dropdown_open(false);
                                cx.notify();
                            }
                        }),
                    )
                    .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                        if this.eq_dragging_preamp {
                            if let Some(b) = this.eq_preamp_bounds.get() {
                                let usable = (f32::from(b.size.height) - EQ_THUMB_D).max(1.0);
                                let y = 1.0
                                    - ((f32::from(ev.position.y - b.origin.y) - EQ_THUMB_D * 0.5)
                                        / usable)
                                        .clamp(0.0, 1.0);
                                let val = ((0.5 + y) * 100.0).round() / 100.0;
                                this.config.eq_preamp = val.clamp(0.5, 1.5);
                                this.config.eq_on = true;
                                this.apply_eq_live();
                                cx.notify();
                            }
                        } else if let Some(i) = this.eq_dragging_band {
                            if let Some(b) = this.eq_band_bounds[i].get() {
                                let usable = (f32::from(b.size.height) - EQ_THUMB_D).max(1.0);
                                let y = 1.0
                                    - ((f32::from(ev.position.y - b.origin.y) - EQ_THUMB_D * 0.5)
                                        / usable)
                                        .clamp(0.0, 1.0);
                                let db = ((y * 24.0 - 12.0) * 10.0).round() * 0.1;
                                this.config.eq_gains[i] = db.clamp(-12.0, 12.0);
                                this.config.eq_preset = 0;
                                this.config.eq_on = true;
                                this.apply_eq_live();
                                cx.notify();
                            }
                        } else if let Some(drag) = this.scrollbar_drag.as_ref() {
                            drag.apply_y(f32::from(ev.position.y));
                            cx.notify();
                        }
                    }))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, _, _, cx| {
                            let mut changed = false;
                            if this.eq_dragging_band.is_some() || this.eq_dragging_preamp {
                                this.eq_dragging_band = None;
                                this.eq_dragging_preamp = false;
                                this.config.save();
                                changed = true;
                            }
                            if this.scrollbar_drag.take().is_some() {
                                changed = true;
                            }
                            if changed {
                                cx.notify();
                            }
                        }),
                    )
                })
                // 1. Заголовок «Настройки звука» + круглая кнопка закрытия `×`
                .child(
                    div()
                        .px(px(24.0))
                        .pt(px(20.0))
                        .pb(px(12.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(theme::TEXT_HEADLINE_M))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(0xe6e6e6))
                                .child("Настройки звука"),
                        )
                        .child(
                            div()
                                .id("close-eq-modal")
                                .size(px(32.0))
                                .rounded(px(16.0))
                                .bg(ca(0xffffff, 0x0e))
                                .hover(|s| s.bg(ca(0xffffff, 0x1a)))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    set_eq_preset_dropdown_open(false);
                                    this.eq_modal_open = false;
                                    cx.notify();
                                }))
                                .child(icon("close_xxs", 14.0, c(0xe6e6e6))),
                        ),
                )
                // 2. Три строки выбора качества звука с галочкой `✓` справа
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .children(QUALITY_ROWS.into_iter().map(|(q, title, desc)| {
                            let active = app.config.quality == q;
                            div()
                                .id(("sound-quality-row", q as usize))
                                .px(px(24.0))
                                .py(px(10.0))
                                .hover(|s| s.bg(ca(0xffffff, 0x0a)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(12.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.config.quality = q;
                                    QUALITY.store(q, Ordering::Relaxed);
                                    this.config.save();
                                    this.player.send(Cmd::ReloadRecording);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.0))
                                        .child(
                                            div()
                                                .text_size(px(14.0))
                                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                                .text_color(c(0xe6e6e6))
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(12.0))
                                                .line_height(px(16.0))
                                                .text_color(ca(0xffffff, 0x80))
                                                .child(desc),
                                        ),
                                )
                                .child(
                                    div()
                                        .w(px(20.0))
                                        .flex_none()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .when(active, |el| {
                                            el.child(icon("check_xxs", 16.0, c(0xe6e6e6)))
                                        }),
                                )
                        })),
                )
                // 3. Секция «Эквалайзер» + iOS-тумблер + 11 ползунков + выпадающий список пресетов
                .child(
                    div()
                        .px(px(24.0))
                        .pt(px(16.0))
                        .pb(px(22.0))
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        // Заголовок «Эквалайзер» + жёлтый iOS-тумблер справа (`32×20px`, 1-в-1)
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_color(c(0xe6e6e6))
                                        .child("Эквалайзер"),
                                )
                                .child(
                                    div()
                                        .id("eq-toggle-on")
                                        .w(px(32.0))
                                        .h(px(20.0))
                                        .p(px(2.0))
                                        .rounded(px(10.0))
                                        .bg(if eq_on {
                                            c(theme::YELLOW)
                                        } else {
                                            ca(0xffffff, 0x14)
                                        })
                                        .hover(move |s| {
                                            if eq_on {
                                                s.bg(c(theme::YELLOW_HOVER))
                                            } else {
                                                s.bg(ca(0xffffff, 0x20))
                                            }
                                        })
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .when(eq_on, |el| el.justify_end())
                                        .when(!eq_on, |el| el.justify_start())
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.config.eq_on = !this.config.eq_on;
                                            this.apply_eq();
                                            cx.notify();
                                        }))
                                        .child(
                                            div()
                                                .size(px(16.0))
                                                .rounded(px(8.0))
                                                .bg(if eq_on {
                                                    c(0x000000)
                                                } else {
                                                    ca(0xffffff, 0x80)
                                                }),
                                        ),
                                ),
                        )
                        // 11-колоночный вертикальный эквалайзер + селект пресетов плавно заезжают вниз при выключении
                        .when(eq_t > 0.01, |section| {
                            section.child(
                                div()
                                    .w_full()
                                    .when(eq_t < 0.99, |d| d.h(px(244.0 * eq_t)).overflow_hidden())
                                    .opacity(eq_t)
                                    .flex()
                                    .flex_col()
                                    .gap(px(16.0))
                                    .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_start()
                                // Колонка предусиления (`уровень`, 0.5..=1.5)
                                .child(
                                    div()
                                        .w(px(44.0))
                                        .flex_none()
                                        .flex()
                                        .flex_col()
                                        .items_center()
                                        .child(
                                            div()
                                                .id("eq-preamp-slider")
                                                .relative()
                                                .w(px(24.0))
                                                .h(px(TRACK_H))
                                                .flex()
                                                .justify_center()
                                                .cursor_pointer()
                                                .on_mouse_down(
                                                    MouseButton::Left,
                                                    cx.listener(
                                                        |this, ev: &MouseDownEvent, _, cx| {
                                                            cx.stop_propagation();
                                                            set_eq_preset_dropdown_open(false);
                                                            this.eq_dragging_preamp = true;
                                                            if let Some(b) =
                                                                this.eq_preamp_bounds.get()
                                                            {
                                                                let usable = (f32::from(
                                                                    b.size.height,
                                                                ) - THUMB_D)
                                                                    .max(1.0);
                                                                let y = 1.0
                                                                    - ((f32::from(
                                                                        ev.position.y - b.origin.y,
                                                                    ) - THUMB_R)
                                                                        / usable)
                                                                        .clamp(0.0, 1.0);
                                                                let val =
                                                                    ((0.5 + y) * 100.0).round()
                                                                        / 100.0;
                                                                this.config.eq_preamp =
                                                                    val.clamp(0.5, 1.5);
                                                                this.config.eq_on = true;
                                                                this.apply_eq_live();
                                                                cx.notify();
                                                            }
                                                        },
                                                    ),
                                                )
                                                // Вертикальная направляющая 1px (`#333333`)
                                                .child(
                                                    div()
                                                        .w(px(1.0))
                                                        .h_full()
                                                        .bg(track_color),
                                                )
                                                // Засечка 0dB по центру (`8×1px`)
                                                .child(
                                                    div()
                                                        .absolute()
                                                        .top(px(TRACK_H * 0.5))
                                                        .w(px(8.0))
                                                        .h(px(1.0))
                                                        .bg(track_color),
                                                )
                                                // Круглая ручка `15×15px` (`#3d3d3d` fill + `1.5px` `#ffcc33` border)
                                                .child(
                                                    div()
                                                        .absolute()
                                                        .top(px(
                                                            (1.0 - preamp_frac)
                                                                * (TRACK_H - THUMB_D),
                                                        ))
                                                        .size(px(THUMB_D))
                                                        .rounded(px(THUMB_R))
                                                        .bg(thumb_fill)
                                                        .border(px(1.5))
                                                        .border_color(thumb_border),
                                                )
                                                .child(
                                                    canvas(
                                                        move |bounds, _, _| {
                                                            preamp_bounds.set(Some(bounds));
                                                        },
                                                        |_, _, _, _| {},
                                                    )
                                                    .absolute()
                                                    .inset_0(),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .mt(px(8.0))
                                                .text_size(px(10.5))
                                                .text_color(label_color)
                                                .child("уровень"),
                                        ),
                                )
                                // Шкала `12dB` / `0dB` / `-12dB` между `уровень` и `60`
                                .child(
                                    div()
                                        .w(px(34.0))
                                        .h(px(TRACK_H))
                                        .mr(px(4.0))
                                        .flex_none()
                                        .flex()
                                        .flex_col()
                                        .justify_between()
                                        .items_end()
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(ca(0xffffff, 0x66))
                                                .child("12dB"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(ca(0xffffff, 0x66))
                                                .child("0dB"),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(10.5))
                                                .text_color(ca(0xffffff, 0x66))
                                                .child("-12dB"),
                                        ),
                                )
                                // 10 частотных полос (чистые вертикальные треки `#333333` без сплайна — 1-в-1)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .relative()
                                                .w_full()
                                                .h(px(TRACK_H))
                                                .flex()
                                                .flex_row()
                                                .children((0..10).map(|i| {
                                                    let gain = gains[i].clamp(-12.0, 12.0);
                                                    let frac = (gain + 12.0) / 24.0;
                                                    let band_bounds = app.eq_band_bounds[i].clone();
                                                    div()
                                                        .id(("eq-band", i))
                                                        .relative()
                                                        .flex_1()
                                                        .h_full()
                                                        .flex()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .on_mouse_down(
                                                            MouseButton::Left,
                                                            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                                                cx.stop_propagation();
                                                                set_eq_preset_dropdown_open(false);
                                                                this.eq_dragging_band = Some(i);
                                                                if let Some(b) = this.eq_band_bounds[i].get() {
                                                                    let usable = (f32::from(b.size.height) - THUMB_D).max(1.0);
                                                                    let y = 1.0 - ((f32::from(ev.position.y - b.origin.y) - THUMB_R) / usable).clamp(0.0, 1.0);
                                                                    let db = ((y * 24.0 - 12.0) * 10.0).round() * 0.1;
                                                                    this.config.eq_gains[i] = db.clamp(-12.0, 12.0);
                                                                    this.config.eq_preset = 0;
                                                                    this.config.eq_on = true;
                                                                    this.apply_eq_live();
                                                                    cx.notify();
                                                                }
                                                            }),
                                                        )
                                                        .child(
                                                            div()
                                                                .w(px(1.0))
                                                                .h_full()
                                                                .bg(track_color),
                                                        )
                                                        .child(
                                                            div()
                                                                .absolute()
                                                                .top(px(TRACK_H * 0.5))
                                                                .w(px(8.0))
                                                                .h(px(1.0))
                                                                .bg(track_color),
                                                        )
                                                        .child(
                                                            div()
                                                                .absolute()
                                                                .top(px((1.0 - frac) * (TRACK_H - THUMB_D)))
                                                                .size(px(THUMB_D))
                                                                .rounded(px(THUMB_R))
                                                                .bg(thumb_fill)
                                                                .border(px(1.5))
                                                                .border_color(thumb_border),
                                                        )
                                                        .child(
                                                            canvas(
                                                                move |bounds, _, _| {
                                                                    band_bounds.set(Some(bounds));
                                                                },
                                                                |_, _, _, _| {},
                                                            )
                                                            .absolute()
                                                            .inset_0(),
                                                        )
                                                })),
                                        )
                                        // Подписи частот `60 170 310 600 1k 3k 6k 12k 14k 16k`
                                        .child(
                                            div()
                                                .mt(px(8.0))
                                                .w_full()
                                                .flex()
                                                .flex_row()
                                                .children(FREQ_LABELS.into_iter().map(|lbl| {
                                                    div()
                                                        .flex_1()
                                                        .flex()
                                                        .justify_center()
                                                        .text_size(px(10.5))
                                                        .text_color(label_color)
                                                        .child(lbl)
                                                })),
                                        ),
                                ),
                        )
                        // Нижний селект пресетов (`EqualizerPresets_button__D8s_l`: `Своя настройка` + `v`)
                        .child(
                            div()
                                .id("eq-preset-select")
                                .w_full()
                                .h(px(46.0))
                                .px(px(16.0))
                                .rounded(px(23.0))
                                .bg(ca(0xffffff, 0x04))
                                .border_1()
                                .border_color(if dropdown_open {
                                    c(0x808080)
                                } else {
                                    c(0x4d4d4d)
                                })
                                .hover(|s| s.border_color(c(0x808080)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                    cx.stop_propagation();
                                })
                                .on_click(cx.listener(|_, _, window, cx| {
                                    let next = !is_eq_preset_dropdown_open();
                                    set_eq_preset_dropdown_open(next);
                                    cx.notify();
                                    if next {
                                        let ent = cx.entity();
                                        window.on_next_frame(move |_, cx| {
                                            cx.notify(ent.entity_id());
                                        });
                                    }
                                }))
                                .child(
                                    div()
                                        .text_size(px(13.5))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(c(0xe6e6e6))
                                        .truncate()
                                        .child(active_preset_name),
                                )
                                .child(icon("arrowDown_xxs", 16.0, ca(0xffffff, 0x99))),
                        ),
                            )
                        }),
                )
                // Выпадающий список пресетов 1-в-1 с 5.84.1 (`EqualizerPresets_container__ABVY8`,
                // `placement="top"`, `offsetOptions=-40`, `max-height: 31.25rem`, `radius: 20px`, скроллбар справа)
                .when(dropdown_open && eq_t > 0.5, |card| {
                    card.child(
                        div()
                            .id("eq-preset-dropdown-wrap")
                            .absolute()
                            .bottom(px(24.0))
                            .left(px(24.0))
                            .right(px(24.0))
                            .h(px(496.0))
                            .occlude()
                            .rounded(px(20.0))
                            .bg(c(0x141414))
                            .border_1()
                            .border_color(ca(0xffffff, 0x16))
                            .overflow_hidden()
                            .shadow(vec![BoxShadow {
                                color: ca(0x000000, 0x80).into(),
                                offset: point(px(0.0), px(8.0)),
                                blur_radius: px(24.0),
                                spread_radius: px(0.0),
                                inset: false,
                            }])
                            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                cx.stop_propagation();
                            })
                            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| {
                                if let Some(drag) = this.scrollbar_drag.as_ref() {
                                    drag.apply_y(f32::from(ev.position.y));
                                    cx.notify();
                                }
                            }))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    if this.scrollbar_drag.take().is_some() {
                                        cx.notify();
                                    }
                                }),
                            )
                            .child(
                                div()
                                    .id("eq-preset-dropdown")
                                    .size_full()
                                    .overflow_y_scroll()
                                    .restrict_scroll_to_axis()
                                    .track_scroll(&app.eq_presets_scroll)
                                    .py(px(8.0))
                                    .pl(px(8.0))
                                    .pr(px(22.0))
                                    .flex()
                                    .flex_col()
                                    .children(presets.iter().enumerate().map(
                                        |(idx, (name, _))| {
                                            let active = app.config.eq_preset == idx;
                                            div()
                                                .id(("eq-preset", idx))
                                                .h(px(48.0))
                                                .flex_none()
                                                .px(px(14.0))
                                                .rounded(px(10.0))
                                                .hover(|s| s.bg(ca(0xffffff, 0x0e)))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .justify_between()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.config.eq_on = true;
                                                    this.set_eq_preset(idx);
                                                    set_eq_preset_dropdown_open(false);
                                                    cx.notify();
                                                }))
                                                .child(
                                                    div()
                                                        .text_size(px(theme::TEXT_LABEL_M))
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(c(0xe6e6e6))
                                                        .child(*name),
                                                )
                                                .when(active, |row| {
                                                    row.child(icon(
                                                        "check_xxs",
                                                        16.0,
                                                        ca(0xffffff, 0x70),
                                                    ))
                                                })
                                        },
                                    )),
                            )
                            .child(crate::ui::scrollbar::render_vertical_scrollbar_opts(
                                app,
                                "eq-presets-sb",
                                &app.eq_presets_scroll,
                                true,
                                cx,
                            )),
                    )
                }),
        )
}

/// Контекстное меню действий для любого трека (делегирует в единый компонент `track_menu.rs`).
pub fn render_row_track_menu(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    crate::ui::track_menu::render_row_track_menu(app, cx)
}
