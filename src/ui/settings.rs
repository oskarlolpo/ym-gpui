//! Страница «Настройки» 1-в-1 с Яндекс Музыкой 5.84.1 + полные настройки `YandexMusicModClient`.
//! Спецификация: `tools/spec/settings_and_mod.md`.

use crate::app::{SettingsSlider, SettingsSubpage, YandexMusicApp};
use crate::metrics::OLD_5841_BASELINE;
use crate::mod_settings::ModSettings;
use crate::theme::{self, c, ca};
use crate::ui::{icon, ios_toggle};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, canvas, div, px,
};
use std::sync::atomic::Ordering;
use yamusic_core::api::QUALITY;
use yamusic_core::player::Cmd;

const UNSUPPORTED_NOTE: &str = "не поддерживается в Rust-версии";

pub fn render_settings(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let body: AnyElement = match app.settings_subpage {
        SettingsSubpage::Root => render_settings_root(app, cx),
        SettingsSubpage::Hotkeys => render_settings_hotkeys(cx),
        SettingsSubpage::About => render_settings_about(app, cx),
        SettingsSubpage::ModDiscord => render_mod_discord(app, cx),
        SettingsSubpage::ModVibeAnim => render_mod_vibe_anim(app, cx),
        SettingsSubpage::ModVibeBehavior => render_mod_vibe_behavior(app, cx),
        SettingsSubpage::ModPlayerBar => render_mod_player_bar(app, cx),
        SettingsSubpage::ModAudio => render_mod_audio(app, cx),
        SettingsSubpage::ModWindow => render_mod_window(app, cx),
        SettingsSubpage::ModMiniplayer => render_mod_miniplayer(cx),
        SettingsSubpage::ModScrobbling => render_mod_scrobbling(cx),
        SettingsSubpage::ModDownloader => render_mod_downloader(app, cx),
        SettingsSubpage::ModSystem => render_mod_system(app, cx),
        SettingsSubpage::ModUpdates => render_mod_updates(cx),
        SettingsSubpage::ModYnison => render_mod_ynison(cx),
    };

    div()
        .id("settings-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .flex()
        .flex_col()
        .child(body)
}

/// Заголовок страницы настроек: круглая кнопка `36×36px` (`bg: rgba(255,255,255,0.08)`, `arrowLeft_xxs`)
/// + заголовок `24px` Bold `YS Music Headline` `#e6e6e6`, `gap: 12px`, `padding: 20px 24px 12px 24px`.
fn settings_header(
    title: &'static str,
    on_back: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .w_full()
        .px(px(24.0))
        .pt(px(20.0))
        .pb(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .child(
            div()
                .id("settings-back-btn")
                .size(px(36.0))
                .rounded(theme::radius_pill())
                .bg(ca(0xffffff, 0x14))
                .hover(|s| s.bg(ca(0xffffff, 0x22)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .on_click(on_back)
                .child(icon("arrowLeft_xxs", 16.0, c(theme::TEXT_PRIMARY))),
        )
        .child(
            div()
                .font_family(theme::FONT_HEADLINE)
                .text_size(px(24.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(theme::TEXT_PRIMARY))
                .child(title),
        )
        .into_any_element()
}

/// Строка-переход / кнопка 5.84.1 (`SettingsListButtonItem` / `SettingsListLinkItem`).
fn settings_nav_row(
    id: &'static str,
    title: &'static str,
    desc: Option<String>,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .py(px(14.0))
        .px(px(4.0))
        .rounded(theme::radius_m())
        .hover(|s| s.bg(ca(0xffffff, 0x06)))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .on_click(on_click)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child(title),
                )
                .when_some(desc, |el, d| {
                    el.child(
                        div()
                            .text_size(px(13.0))
                            .text_color(ca(0xffffff, 0x80))
                            .child(d),
                    )
                }),
        )
        .child(icon("arrowRight_xxs", 16.0, ca(0xffffff, 0x80)))
        .into_any_element()
}

/// Строка-переключатель 5.84.1 (`SettingsListToggleItem`).
fn settings_toggle_row(
    id: &'static str,
    title: &'static str,
    desc: Option<&'static str>,
    on: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .w_full()
        .py(px(14.0))
        .px(px(4.0))
        .rounded(theme::radius_m())
        .hover(|s| s.bg(ca(0xffffff, 0x06)))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .on_click(on_click)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child(title),
                )
                .when_some(desc, |el, d| {
                    el.child(
                        div()
                            .text_size(px(13.0))
                            .text_color(ca(0xffffff, 0x80))
                            .child(d),
                    )
                }),
        )
        .child(ios_toggle(on))
        .into_any_element()
}

/// Отключённая строка-переключатель с явной пометкой причины (никогда не притворяется рабочей).
fn settings_disabled_toggle_row(
    title: &'static str,
    desc: Option<&'static str>,
    on: bool,
    reason: &'static str,
) -> AnyElement {
    div()
        .w_full()
        .py(px(14.0))
        .px(px(4.0))
        .opacity(0.52)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c(theme::TEXT_PRIMARY))
                                .child(title),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(theme::radius_s())
                                .bg(ca(0xffffff, 0x10))
                                .text_size(px(11.0))
                                .text_color(ca(0xffffff, 0x99))
                                .child(reason),
                        ),
                )
                .when_some(desc, |el, d| {
                    el.child(
                        div()
                            .text_size(px(13.0))
                            .text_color(ca(0xffffff, 0x80))
                            .child(d),
                    )
                }),
        )
        .child(ios_toggle(on))
        .into_any_element()
}

/// Отключённая строка без переключателя (например, «Режим разработчика» в корне).
fn settings_disabled_row(title: &'static str, desc: &'static str, reason: &'static str) -> AnyElement {
    div()
        .w_full()
        .py(px(14.0))
        .px(px(4.0))
        .opacity(0.52)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .flex_wrap()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c(theme::TEXT_PRIMARY))
                                .child(title),
                        )
                        .child(
                            div()
                                .px(px(7.0))
                                .py(px(2.0))
                                .rounded(theme::radius_s())
                                .bg(ca(0xffffff, 0x10))
                                .text_size(px(11.0))
                                .text_color(ca(0xffffff, 0x99))
                                .child(reason),
                        ),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(ca(0xffffff, 0x80))
                        .child(desc),
                ),
        )
        .into_any_element()
}

type DropdownOption = (&'static str, bool, Box<dyn Fn(&mut YandexMusicApp)>);

/// Строка с выпадающим списком (Dropdown) в стиле 5.84.1.
fn settings_dropdown_row(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
    id: &'static str,
    title: &'static str,
    desc: Option<&'static str>,
    current_label: &'static str,
    options: Vec<DropdownOption>,
) -> AnyElement {
    let is_open = app.settings_open_dropdown == Some(id);
    div()
        .w_full()
        .py(px(14.0))
        .px(px(4.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c(theme::TEXT_PRIMARY))
                                .child(title),
                        )
                        .when_some(desc, |el, d| {
                            el.child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(ca(0xffffff, 0x80))
                                    .child(d),
                            )
                        }),
                )
                .child(
                    div()
                        .id(id)
                        .h(px(34.0))
                        .min_w(px(148.0))
                        .px(px(12.0))
                        .rounded(theme::radius_m())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(if is_open {
                            c(theme::YELLOW)
                        } else {
                            theme::border_medium()
                        })
                        .hover(|s| s.bg(c(theme::BG_PILL_SELECTED)))
                        .cursor_pointer()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(10.0))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.settings_open_dropdown = if this.settings_open_dropdown == Some(id) {
                                None
                            } else {
                                Some(id)
                            };
                            cx.notify();
                        }))
                        .child(
                            div()
                                .text_size(px(13.5))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c(theme::TEXT_PRIMARY))
                                .child(current_label),
                        )
                        .child(icon(
                            if is_open { "arrowUp_xxs" } else { "arrowDown_xxs" },
                            12.0,
                            ca(0xffffff, 0x80),
                        )),
                ),
        )
        .when(is_open, |el| {
            el.child(
                div()
                    .w_full()
                    .p(px(6.0))
                    .rounded(theme::radius_l())
                    .bg(c(theme::BG_POPOVER))
                    .border_1()
                    .border_color(theme::border_popover())
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(options.into_iter().enumerate().map(|(idx, (opt_label, active, apply))| {
                        div()
                            .id((id, idx))
                            .w_full()
                            .h(px(34.0))
                            .px(px(12.0))
                            .rounded(theme::radius_s())
                            .bg(if active {
                                ca(0xffcc33, 0x22)
                            } else {
                                ca(0x000000, 0x00)
                            })
                            .hover(|s| s.bg(theme::surface_hover()))
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                apply(this);
                                this.settings_open_dropdown = None;
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .font_weight(if active {
                                        gpui::FontWeight::BOLD
                                    } else {
                                        gpui::FontWeight::NORMAL
                                    })
                                    .text_color(if active {
                                        c(theme::YELLOW)
                                    } else {
                                        c(theme::TEXT_PRIMARY)
                                    })
                                    .child(opt_label),
                            )
                            .when(active, |row| {
                                row.child(icon("check_xxs", 14.0, c(theme::YELLOW)))
                            })
                    })),
            )
        })
        .into_any_element()
}

/// Плавный горизонтальный ползунок (live apply во время перетаскивания, сохранение на mouse-up).
fn settings_slider_row(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
    slider: SettingsSlider,
    title: &'static str,
    desc: Option<&'static str>,
    frac: f32,
    value_label: String,
) -> AnyElement {
    let frac = frac.clamp(0.0, 1.0);
    let dragging = app.settings_dragging_slider == Some(slider);
    let bounds_cell = app.settings_slider_bounds[slider as usize].clone();
    let track_w = 220.0_f32;
    let fill_w = (track_w * frac).clamp(0.0, track_w);

    div()
        .w_full()
        .py(px(14.0))
        .px(px(4.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .text_size(px(15.0))
                                .font_weight(gpui::FontWeight::MEDIUM)
                                .text_color(c(theme::TEXT_PRIMARY))
                                .child(title),
                        )
                        .when_some(desc, |el, d| {
                            el.child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(ca(0xffffff, 0x80))
                                    .child(d),
                            )
                        }),
                )
                .child(
                    div()
                        .min_w(px(64.0))
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(theme::radius_s())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(if dragging {
                            c(theme::YELLOW)
                        } else {
                            theme::border_subtle()
                        })
                        .text_center()
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(if dragging {
                            c(theme::YELLOW)
                        } else {
                            c(theme::TEXT_PRIMARY)
                        })
                        .child(value_label),
                ),
        )
        .child(
            div()
                .id(("settings-slider", slider as usize))
                .relative()
                .w(px(track_w))
                .h(px(24.0))
                .cursor_pointer()
                .flex()
                .items_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                        this.settings_dragging_slider = Some(slider);
                        if let Some(b) = this.settings_slider_bounds[slider as usize].get() {
                            let w = f32::from(b.size.width).max(1.0);
                            let t = (f32::from(ev.position.x - b.origin.x) / w).clamp(0.0, 1.0);
                            this.apply_settings_slider_live(slider, t);
                        }
                        cx.notify();
                    }),
                )
                // Фоновая дорожка
                .child(
                    div()
                        .w_full()
                        .h(px(4.0))
                        .rounded(theme::radius_pill())
                        .bg(ca(0xffffff, 0x20)),
                )
                // Заполненная дорожка
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .h(px(4.0))
                        .w(px(fill_w))
                        .rounded(theme::radius_pill())
                        .bg(c(theme::YELLOW)),
                )
                // Круглая ручка
                .child(
                    div()
                        .absolute()
                        .left(px((fill_w - 7.0).clamp(0.0, track_w - 14.0)))
                        .size(px(14.0))
                        .rounded(theme::radius_pill())
                        .bg(c(theme::TEXT_WHITE))
                        .border_2()
                        .border_color(if dragging {
                            c(theme::YELLOW)
                        } else {
                            c(theme::BG_BASIC)
                        }),
                )
                // Захват экранных координат трека для плавного 60/120 FPS перетаскивания
                .child(
                    div().absolute().inset_0().child(canvas(
                        move |bounds, _, _| {
                            bounds_cell.set(Some(bounds));
                        },
                        |_, _, _, _| {},
                    )),
                ),
        )
        .into_any_element()
}

fn subpage_shell(
    title: &'static str,
    content: gpui::Div,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    div()
        .w_full()
        .flex()
        .flex_col()
        .child(settings_header(
            title,
            cx.listener(|this, _, _, cx| {
                this.settings_open_dropdown = None;
                this.settings_subpage = SettingsSubpage::Root;
                cx.notify();
            }),
        ))
        .child(
            div()
                .w_full()
                .max_w(px(560.0))
                .px(px(24.0))
                .pt(px(8.0))
                .pb(px(32.0))
                .flex()
                .flex_col()
                .child(content),
        )
        .into_any_element()
}

fn count_downloaded_tracks(dir: &std::path::Path) -> (usize, u64) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return (0, 0);
    };
    let mut count = 0usize;
    let mut bytes = 0u64;
    for entry in rd.flatten() {
        if let Ok(meta) = entry.metadata() {
            if meta.is_file() {
                count += 1;
                bytes = bytes.saturating_add(meta.len());
            }
        }
    }
    (count, bytes)
}

fn format_bytes(bytes: u64) -> String {
    if bytes == 0 {
        "0.00 B".to_string()
    } else if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.2} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.2} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

/// Главный экран «Настройки» 1-в-1 с 5.84.1 + секция `YandexMusicModClient`.
fn render_settings_root(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let offline = app.mod_settings.offline_mode;
    let show_kids = app.mod_settings.show_kids_section;
    let show_nonmusic = !app.config.hide_nav_nonmusic;
    let eq_desc = if app.config.eq_on {
        "Включен".to_string()
    } else {
        "Выключен".to_string()
    };
    let (dl_count, dl_bytes) = count_downloaded_tracks(&app.download_dir());
    let mem_desc = format!("Скачано {dl_count} треков ({})", format_bytes(dl_bytes));

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(settings_header(
            "Настройки",
            cx.listener(|this, _, _, cx| {
                this.settings_open_dropdown = None;
                this.go_back();
                cx.notify();
            }),
        ))
        .child(
            div()
                .w_full()
                .max_w(px(560.0))
                .px(px(24.0))
                .pt(px(8.0))
                .pb(px(36.0))
                .flex()
                .flex_col()
                // --- 9 стандартных строк Яндекс Музыки 5.84.1 ---
                .child(settings_toggle_row(
                    "set-offline",
                    "Офлайн-режим",
                    Some("Слушайте скачанное без интернета"),
                    offline,
                    cx.listener(|this, _, _, cx| {
                        this.update_mod_settings(|s| s.offline_mode = !s.offline_mode);
                        let on = this.mod_settings.offline_mode;
                        this.toast(if on {
                            "Офлайн-режим включён"
                        } else {
                            "Офлайн-режим выключен"
                        });
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-clear-cache",
                    "Очистить память",
                    Some(mem_desc),
                    cx.listener(|this, _, _, cx| {
                        this.covers.cancel_page();
                        this.toast("Кэш обложек и памяти очищен");
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-open-eq",
                    "Эквалайзер",
                    Some(eq_desc),
                    cx.listener(|this, _, _, cx| {
                        this.eq_modal_open = true;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-preferences",
                    "Уточнить предпочтения",
                    Some("Если ваши музыкальные предпочтения поменялись, уточните это здесь".to_string()),
                    cx.listener(|this, _, _, _| {
                        this.open_external_url("https://music.yandex.ru/settings/preferences");
                    }),
                ))
                .child(settings_nav_row(
                    "set-import",
                    "Импорт медиатеки",
                    Some("Перенесите плейлисты из других сервисов на Яндекс Музыку".to_string()),
                    cx.listener(|this, _, _, _| {
                        this.open_external_url("https://music.yandex.ru/import");
                    }),
                ))
                .child(settings_toggle_row(
                    "set-show-kids",
                    "Показывать раздел «Детям»",
                    None,
                    show_kids,
                    cx.listener(|this, _, _, cx| {
                        this.update_mod_settings(|s| s.show_kids_section = !s.show_kids_section);
                        let on = this.mod_settings.show_kids_section;
                        this.toast(if on {
                            "Раздел «Детям» включён"
                        } else {
                            "Раздел «Детям» скрыт"
                        });
                        cx.notify();
                    }),
                ))
                .child(settings_toggle_row(
                    "set-show-nonmusic",
                    "Показывать раздел «Подкасты и книги»",
                    None,
                    show_nonmusic,
                    cx.listener(|this, _, _, cx| {
                        this.config.hide_nav_nonmusic = !this.config.hide_nav_nonmusic;
                        this.config.save();
                        cx.notify();
                    }),
                ))
                .child(settings_toggle_row(
                    "set-fs-vibe-glow",
                    "Фирменный полноэкранный плеер с волной",
                    Some("Живое свечение Моей волны позади обложки при раскрытии трека (выкл. — классический вид 5.84.1)"),
                    app.mod_settings.fullscreen_vibe_glow,
                    cx.listener(|this, _, _, cx| {
                        this.update_mod_settings(|s| {
                            s.fullscreen_vibe_glow = !s.fullscreen_vibe_glow
                        });
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-open-hotkeys",
                    "Горячие клавиши",
                    None,
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::Hotkeys;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-open-about",
                    "О приложении",
                    Some("Версия 5.84.1 / Rust GPUI / Мод 1.45.6".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::About;
                        cx.notify();
                    }),
                ))
                // --- Секция YandexMusicModClient (строки 10–23) ---
                .child(div().my(px(14.0)).h(px(1.0)).bg(theme::border_subtle()))
                .child(
                    div()
                        .pb(px(6.0))
                        .px(px(4.0))
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(13.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(ca(0xffffff, 0x80))
                        .child("YandexMusicModClient"),
                )
                .child(settings_nav_row(
                    "set-mod-discord",
                    "Discord RPC",
                    Some("Настройки интеграции с Discord".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModDiscord;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-vibe-anim",
                    "Анимация Моей Волны",
                    Some("Настройка анимации Моей Волны".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModVibeAnim;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-vibe-beh",
                    "Поведение Моей Волны",
                    Some("Настройка поведения Моей Волны".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModVibeBehavior;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-player-bar",
                    "Панель плеера",
                    Some("Настройки элементов на панели плеера".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModPlayerBar;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-audio",
                    "Настройки аудио",
                    Some("Нормализация громкости и пространственный звук".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModAudio;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-window",
                    "Поведение окна",
                    Some("Настройки поведения окна приложения".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModWindow;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-miniplayer",
                    "Миниплеер",
                    Some("Настройки поведения миниплеера".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModMiniplayer;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-scrobbling",
                    "Скробблинг",
                    Some("Авторизация в Last.fm и другие настройки".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModScrobbling;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-downloader",
                    "Скачивание треков",
                    Some("Настройки оффлайн прослушивания, а также скачивания в файл".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModDownloader;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-system",
                    "Системные настройки",
                    Some("Автозапуск, аппаратное ускорение и т.п.".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModSystem;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-updates",
                    "Обновления",
                    Some("Настройки обновлений как программы, так и модификации".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModUpdates;
                        cx.notify();
                    }),
                ))
                .child(settings_nav_row(
                    "set-mod-ynison",
                    "Ynison Remote",
                    Some("Настройки кроссплеерного управления".to_string()),
                    cx.listener(|this, _, _, cx| {
                        this.settings_subpage = SettingsSubpage::ModYnison;
                        cx.notify();
                    }),
                ))
                .child(settings_disabled_row(
                    "Режим разработчика",
                    "Разблокирует Chromium Devtools и dev панель в правом нижнем углу",
                    UNSUPPORTED_NOTE,
                ))
                .child(settings_nav_row(
                    "set-mod-other",
                    "Остальные настройки",
                    Some("Откроется mod_settings.json".to_string()),
                    cx.listener(|this, _, _, _| {
                        this.mod_settings.save();
                        if let Some(p) = ModSettings::own_path() {
                            this.open_external_url(&p.to_string_lossy());
                        }
                    }),
                )),
        )
        .into_any_element()
}

// ============================================================================
// Подстраницы стандартных настроек
// ============================================================================

fn render_settings_hotkeys(cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let shortcuts = [
        ("Space", "Пауза / Воспроизведение"),
        ("← / →", "Перемотка трека назад / вперёд"),
        ("Ctrl + ← / →", "Предыдущий / Следующий трек"),
        ("Ctrl + F", "Перейти к поиску"),
        ("L", "Добавить или убрать лайк текущему треку"),
        ("M", "Выключить / включить звук (Mute)"),
        ("Media Keys", "Глобальные медиа-клавиши Windows"),
        ("Esc", "Закрыть всплывающее окно, эквалайзер или меню"),
    ];
    let body = div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .children(shortcuts.into_iter().map(|(key, action)| {
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .py(px(12.0))
                .px(px(4.0))
                .border_b_1()
                .border_color(theme::border_subtle())
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child(action),
                )
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(theme::radius_s())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(theme::border_medium())
                        .text_size(px(12.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_WHITE))
                        .child(key),
                )
        }));
    subpage_shell("Горячие клавиши", body, cx)
}

fn render_settings_about(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let old = &OLD_5841_BASELINE;
    let cur = app.metrics;
    let ws_ratio = if cur.working_set_mb > 0.1 {
        old.working_set_mb / cur.working_set_mb
    } else {
        0.0
    };
    let priv_ratio = if cur.private_mb > 0.1 {
        old.private_commit_mb / cur.private_mb
    } else {
        0.0
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .child(settings_header(
            "О приложении",
            cx.listener(|this, _, _, cx| {
                this.settings_subpage = SettingsSubpage::Root;
                cx.notify();
            }),
        ))
        .child(
            div()
                .w_full()
                .max_w(px(720.0))
                .px(px(24.0))
                .pt(px(8.0))
                .pb(px(36.0))
                .flex()
                .flex_col()
                .gap(px(18.0))
                .child(
                    div()
                        .p(px(20.0))
                        .rounded(theme::radius_xl())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(theme::border_popover())
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(18.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(theme::TEXT_WHITE))
                                .child("Яндекс Музыка 5.84.1 · Rust GPUI"),
                        )
                        .child(
                            div()
                                .text_size(px(13.0))
                                .text_color(ca(0xffffff, 0x80))
                                .child("Версия 5.84.1 / Мод 1.45.6 / Нативный движок GPUI + rodio + symphonia"),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(settings_nav_row(
                            "about-support",
                            "Служба поддержки",
                            Some("yandex.ru/support/music/".to_string()),
                            cx.listener(|this, _, _, _| {
                                this.open_external_url("https://yandex.ru/support/music/");
                            }),
                        ))
                        .child(settings_nav_row(
                            "about-terms",
                            "Условия использования",
                            Some("yandex.ru/legal/music_termsofuse/".to_string()),
                            cx.listener(|this, _, _, _| {
                                this.open_external_url("https://yandex.ru/legal/music_termsofuse/");
                            }),
                        ))
                        .child(settings_nav_row(
                            "about-mod-github",
                            "YandexMusicModClient (GitHub)",
                            Some("github.com/TheKing-OfTime/YandexMusicModClient".to_string()),
                            cx.listener(|this, _, _, _| {
                                this.open_external_url("https://github.com/TheKing-OfTime/YandexMusicModClient");
                            }),
                        )),
                )
                .child(
                    div()
                        .p(px(20.0))
                        .rounded(theme::radius_xl())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(ca(theme::SUCCESS_GREEN, 0x44))
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .child(
                            div()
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
                                        .child("Живой замер: Electron 5.84.1 vs Rust GPUI"),
                                )
                                .child(
                                    div()
                                        .px(px(10.0))
                                        .py(px(3.0))
                                        .rounded(theme::radius_pill())
                                        .bg(ca(theme::SUCCESS_GREEN, 0x24))
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::SUCCESS_GREEN))
                                        .child(format!("В {ws_ratio:.1}x меньше RAM")),
                                ),
                        )
                        .child(metric_row(
                            "Процессов / потоков",
                            &format!("{} проц. / {} потоков", old.processes, old.threads),
                            "1 процесс (нативный Rust)",
                        ))
                        .child(metric_row(
                            "Task Manager (Private WS)",
                            &format!("{:.1} МБ", old.taskmgr_private_ws_mb),
                            &format!("{:.1} МБ (WS {:.1} МБ)", cur.private_mb, cur.working_set_mb),
                        ))
                        .child(metric_row(
                            "Working Set (ОЗУ)",
                            &format!("{:.1} МБ", old.working_set_mb),
                            &format!("{:.1} МБ (экономия {:.1}x)", cur.working_set_mb, ws_ratio),
                        ))
                        .child(metric_row(
                            "Private Bytes (выделено)",
                            &format!("{:.1} МБ", old.private_commit_mb),
                            &format!("{:.1} МБ (экономия {:.1}x)", cur.private_mb, priv_ratio),
                        ))
                        .child(metric_row(
                            "Дескрипторы (Handles)",
                            &format!("{}", old.handles),
                            &format!("{}", cur.handles),
                        ))
                        .child(metric_row(
                            "Аудиоформат сейчас",
                            "WebAudio / Chromium",
                            if app.state.format.is_empty() {
                                "Ожидание трека (rodio + symphonia)"
                            } else {
                                &app.state.format
                            },
                        )),
                )
                .child(
                    div()
                        .p(px(18.0))
                        .rounded(theme::radius_xl())
                        .bg(c(theme::BG_POPOVER))
                        .border_1()
                        .border_color(theme::border_popover())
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
                                        .text_size(px(15.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .child(format!(
                                            "Аккаунт: {}",
                                            if app.state.login.is_empty() {
                                                "—"
                                            } else {
                                                &app.state.login
                                            }
                                        )),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(ca(0xffffff, 0x80))
                                        .child(format!(
                                            "UID: {} · {}",
                                            app.state.uid,
                                            if app.state.has_plus {
                                                "Яндекс Плюс активен"
                                            } else {
                                                "Без подписки Плюс"
                                            }
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .id("btn-logout")
                                .px(px(16.0))
                                .py(px(8.0))
                                .rounded(theme::radius_m())
                                .bg(ca(theme::HEART_RED, 0x28))
                                .hover(|s| s.bg(ca(theme::HEART_RED, 0x44)))
                                .cursor_pointer()
                                .text_size(px(13.5))
                                .text_color(c(theme::TEXT_WHITE))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.logout();
                                    cx.notify();
                                }))
                                .child("Выйти из аккаунта"),
                        ),
                ),
        )
        .into_any_element()
}

// ============================================================================
// Подстраницы YandexMusicModClient (A — K из tools/spec/settings_and_mod.md)
// ============================================================================

/// A. Discord RPC (`modFeatures.discordRPC`)
fn render_mod_discord(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let status_label = match ms.discord_status_display_type {
        1 => "Артист",
        2 => "Трек",
        _ => "Платформа",
    };
    let locale_label = if ms.discord_platform_ru {
        "Русский"
    } else {
        "Английский"
    };
    let afk_frac = ms.discord_afk_timeout_mins as f32 / 60.0;
    let afk_val = if ms.discord_afk_timeout_mins == 0 {
        "Выкл".to_string()
    } else {
        format!("{} мин", ms.discord_afk_timeout_mins)
    };
    let rec_frac = ms.discord_reconnect_interval_secs as f32 / 120.0;
    let rec_val = if ms.discord_reconnect_interval_secs == 0 {
        "Выкл".to_string()
    } else {
        format!("{} с", ms.discord_reconnect_interval_secs)
    };

    let body = div()
        .flex()
        .flex_col()
        .child(settings_toggle_row(
            "rpc-enable",
            "Включить интеграцию с Discord",
            None,
            app.config.discord_enabled,
            cx.listener(|this, _, _, cx| {
                this.config.discord_enabled = !this.config.discord_enabled;
                this.config.save();
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_disabled_toggle_row(
            "Отображать статус с других устройств (Ynison)",
            Some("Использует данные о воспроизведении с других устройств"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_dropdown_row(
            app,
            cx,
            "rpc-status-type",
            "Тип отображения статуса",
            Some("Что будет отображаться в коротком статусе"),
            status_label,
            vec![
                (
                    "Платформа",
                    ms.discord_status_display_type == 0,
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.discord_status_display_type = 0);
                        this.force_refresh_discord_rpc();
                    }),
                ),
                (
                    "Артист",
                    ms.discord_status_display_type == 1,
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.discord_status_display_type = 1);
                        this.force_refresh_discord_rpc();
                    }),
                ),
                (
                    "Трек",
                    ms.discord_status_display_type == 2,
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.discord_status_display_type = 2);
                        this.force_refresh_discord_rpc();
                    }),
                ),
            ],
        ))
        .child(settings_dropdown_row(
            app,
            cx,
            "rpc-locale",
            "Локализация платформы в статусе",
            None,
            locale_label,
            vec![
                (
                    "Английский",
                    !ms.discord_platform_ru,
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.discord_platform_ru = false);
                        this.force_refresh_discord_rpc();
                    }),
                ),
                (
                    "Русский",
                    ms.discord_platform_ru,
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.discord_platform_ru = true);
                        this.force_refresh_discord_rpc();
                    }),
                ),
            ],
        ))
        .child(settings_toggle_row(
            "rpc-album",
            "Отображать Альбом",
            Some("Отображать ли название альбома в статусе"),
            ms.discord_show_album,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.discord_show_album = !s.discord_show_album);
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "rpc-version",
            "Отображать Версию трека",
            Some("Отображать ли версию трека в статусе"),
            ms.discord_show_version,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.discord_show_version = !s.discord_show_version);
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "rpc-small-icon",
            "Отображать маленькую иконку",
            Some("Отображать ли иконку статуса воспроизведения (Playing, Paused)"),
            ms.discord_show_small_icon,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.discord_show_small_icon = !s.discord_show_small_icon
                });
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "rpc-buttons",
            "Отображать кнопки",
            Some("Отображает кнопки-ссылки в статусе"),
            ms.discord_show_buttons,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.discord_show_buttons = !s.discord_show_buttons);
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "rpc-deeplinks",
            "Переопределить эксперимент Глубоких ссылок",
            Some("Уберёт ссылку открывающую приложение т.к. это сделает ссылка на сайт"),
            ms.discord_override_deep_links,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.discord_override_deep_links = !s.discord_override_deep_links
                });
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "rpc-github",
            "Отображать кнопку на Гитхаб",
            Some("Отображает кнопку установки мода"),
            ms.discord_show_github_button,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.discord_show_github_button = !s.discord_show_github_button
                });
                this.force_refresh_discord_rpc();
                cx.notify();
            }),
        ))
        .child(settings_slider_row(
            app,
            cx,
            SettingsSlider::DiscordAfk,
            "Таймер бездействия",
            Some("Через сколько в минутах активность автоматически очистится"),
            afk_frac,
            afk_val,
        ))
        .child(settings_slider_row(
            app,
            cx,
            SettingsSlider::DiscordReconnect,
            "Повторное подключение к Discord",
            Some("Интервал повторных попыток подключения к Discord при потере соединения (в секундах, 0 — отключает)"),
            rec_frac,
            rec_val,
        ));
    subpage_shell("Discord RPC", body, cx)
}

/// B. Анимация Моей Волны (`modFeatures.vibeAnimationEnhancement`)
fn render_mod_vibe_anim(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let fps_frac = (ms.max_fps.saturating_sub(15) as f32) / (144.0 - 15.0);
    let int_frac = (ms.intensity_coefficient - 0.5) / (5.0 - 0.5);
    let sm_frac = (ms.smooth_dynamic_energy_coefficient - 0.05) / (1.0 - 0.05);
    let scale_frac = (ms.scale_percent.saturating_sub(60) as f32) / (180.0 - 60.0);

    let body = div()
        .flex()
        .flex_col()
        .child(settings_toggle_row(
            "vibe-disable",
            "Отключить отрисовку анимации Волны",
            Some("Значительно увеличивает производительность на слабом железе"),
            ms.disable_rendering,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.disable_rendering = !s.disable_rendering);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "vibe-play-any",
            "Реакция анимации Волны на любые треки",
            Some("Анимация будет реагировать на треки запущенные не через Мою Волну"),
            ms.play_on_any_entity,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.play_on_any_entity = !s.play_on_any_entity);
                cx.notify();
            }),
        ))
        .child(settings_slider_row(
            app,
            cx,
            SettingsSlider::VibeMaxFps,
            "Ограничение FPS",
            Some("Верхняя граница FPS. Чем больше, тем плавнее анимация"),
            fps_frac,
            format!("{} FPS", ms.max_fps),
        ))
        .child(settings_slider_row(
            app,
            cx,
            SettingsSlider::VibeIntensity,
            "Интенсивность реакции на трек",
            Some("Чем больше, тем сильнее анимация ускоряется под трек"),
            int_frac,
            format!("{:.1}", ms.intensity_coefficient),
        ))
        .child(settings_toggle_row(
            "vibe-dyn-energy",
            "Подстраивать скорость анимации под Энергию трека",
            Some("Анимация будет подстраивать скорость под Энергию трека в реальном времени"),
            ms.use_dynamic_energy,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.use_dynamic_energy = !s.use_dynamic_energy);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "vibe-smooth-energy",
            "Смягчать динамическую энергию",
            Some("Изменения скорости трека будут более плавными"),
            ms.smooth_dynamic_energy,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.smooth_dynamic_energy = !s.smooth_dynamic_energy
                });
                cx.notify();
            }),
        ))
        .child(settings_slider_row(
            app,
            cx,
            SettingsSlider::VibeSmoothEnergy,
            "Коэффициент смягчения энергии",
            Some("Чем меньше, тем сильнее сглаживаются изменения скорости анимации"),
            sm_frac,
            format!("{:.2}", ms.smooth_dynamic_energy_coefficient),
        ))
        .child(settings_slider_row(
            app,
            cx,
            SettingsSlider::VibeScale,
            "Масштаб Волны (%)",
            Some("Размер облака волны на главной странице (105% = оригинал 5.84.1)"),
            scale_frac,
            format!("{}%", ms.scale_percent),
        ))
        .child(settings_dropdown_row(
            app,
            cx,
            "vibe-res",
            "Чёткость холста (canvasResolution)",
            Some("Разрешение рендера текстуры волны"),
            match ms.canvas_resolution {
                325 => "325 px",
                420 => "420 px",
                520 => "520 px",
                _ => "650 px",
            },
            vec![
                (
                    "325 px",
                    ms.canvas_resolution == 325,
                    Box::new(|this| this.update_mod_settings(|s| s.canvas_resolution = 325)),
                ),
                (
                    "420 px",
                    ms.canvas_resolution == 420,
                    Box::new(|this| this.update_mod_settings(|s| s.canvas_resolution = 420)),
                ),
                (
                    "520 px",
                    ms.canvas_resolution == 520,
                    Box::new(|this| this.update_mod_settings(|s| s.canvas_resolution = 520)),
                ),
                (
                    "650 px",
                    ms.canvas_resolution == 650,
                    Box::new(|this| this.update_mod_settings(|s| s.canvas_resolution = 650)),
                ),
            ],
        ));
    subpage_shell("Анимация Моей Волны", body, cx)
}

/// C. Поведение Моей Волны
fn render_mod_vibe_behavior(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let body = div()
        .flex()
        .flex_col()
        .child(settings_toggle_row(
            "vibe-auto-launch",
            "Запускать воспроизведение трека при старте приложения",
            Some("Запустит последний играющий трек сразу после старта приложения"),
            ms.auto_launch_on_app_startup,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.auto_launch_on_app_startup = !s.auto_launch_on_app_startup
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "vibe-endless",
            "Музыка без остановки",
            Some("После окончания воспроизведения очереди, запустится волна"),
            ms.enable_endless_music,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.enable_endless_music = !s.enable_endless_music);
                cx.notify();
            }),
        ));
    subpage_shell("Поведение Моей Волны", body, cx)
}

/// D. Панель плеера (`modFeatures.playerBarEnhancement`)
fn render_mod_player_bar(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let body = div()
        .flex()
        .flex_col()
        .child(settings_toggle_row(
            "pb-fs-vibe-glow",
            "Фирменный полноэкранный плеер с волной",
            Some("Живое свечение Моей волны за обложкой (кнопки внутри обложки, полоска снаружи; выкл. — классический 5.84.1)"),
            ms.fullscreen_vibe_glow,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.fullscreen_vibe_glow = !s.fullscreen_vibe_glow
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-white-play",
            "Вернуть белую кнопку Play",
            Some("Иначе кнопка будет жёлтой"),
            ms.white_play_button,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.white_play_button = !s.white_play_button);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-swap-like",
            "Поменять местами Дизлайк и Лайк",
            Some("Чтобы их положение соответствовало остальным платформам"),
            ms.show_dislike_button,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.show_dislike_button = !s.show_dislike_button);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-repeat-vibe",
            "Повтор трека в Моей Волне",
            Some("Кнопка повтора будет доступна даже если играет Волна"),
            ms.show_repeat_button_on_vibe,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.show_repeat_button_on_vibe = !s.show_repeat_button_on_vibe
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-codec",
            "Отображать кодек",
            Some("Отображает кодек вместо качества трека"),
            ms.show_codec_instead_of_quality,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.show_codec_instead_of_quality = !s.show_codec_instead_of_quality
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-timestamps",
            "Всегда отображать временные метки",
            Some("Отображает временные метки независимо от положения курсора"),
            ms.always_show_timestamps,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.always_show_timestamps = !s.always_show_timestamps
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-disable-colors",
            "Отключить цвета треков",
            Some("Панель перестанет перекрашиваться под каждый трек"),
            ms.disable_per_track_colors,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.disable_per_track_colors = !s.disable_per_track_colors
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-always-wide",
            "Всегда расширенная",
            Some("Панель будет всегда широкой, независимо от размера окна приложения"),
            ms.always_wide_bar,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.always_wide_bar = !s.always_wide_bar);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "pb-invert-scroll",
            "Инвертировать скролл громкости",
            None,
            ms.invert_scroll_volume,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.invert_scroll_volume = !s.invert_scroll_volume);
                cx.notify();
            }),
        ));
    subpage_shell("Панель плеера", body, cx)
}

/// E. Настройки аудио
fn render_mod_audio(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let quality_label = match app.config.quality {
        0 => "Превосходное (FLAC)",
        1 => "Оптимальное",
        _ => "Экономичное",
    };
    let body = div()
        .flex()
        .flex_col()
        .child(settings_disabled_toggle_row(
            "Нормализация громкости (R128)",
            Some("Приводит громкость треков к единому уровню."),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_toggle_row(
            "audio-log-vol",
            "Шкала громкости (Логарифмическая)",
            Some("Децибелы (точная) vs Квадратичная"),
            app.config.log_volume,
            cx.listener(|this, _, _, cx| {
                this.set_log_volume(!this.config.log_volume);
                cx.notify();
            }),
        ))
        .child(settings_disabled_toggle_row(
            "Пространственный звук",
            Some("Включает поддержку пространственного аудио"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(div().my(px(10.0)).h(px(1.0)).bg(theme::border_subtle()))
        .child(settings_dropdown_row(
            app,
            cx,
            "audio-quality",
            "Качество звука",
            Some("Формат потока при воспроизведении"),
            quality_label,
            vec![
                (
                    "Превосходное (FLAC)",
                    app.config.quality == 0,
                    Box::new(|this| {
                        this.config.quality = 0;
                        QUALITY.store(0, Ordering::Relaxed);
                        this.config.save();
                        this.player.send(Cmd::ReloadRecording);
                    }),
                ),
                (
                    "Оптимальное",
                    app.config.quality == 1,
                    Box::new(|this| {
                        this.config.quality = 1;
                        QUALITY.store(1, Ordering::Relaxed);
                        this.config.save();
                        this.player.send(Cmd::ReloadRecording);
                    }),
                ),
                (
                    "Экономичное",
                    app.config.quality == 2,
                    Box::new(|this| {
                        this.config.quality = 2;
                        QUALITY.store(2, Ordering::Relaxed);
                        this.config.save();
                        this.player.send(Cmd::ReloadRecording);
                    }),
                ),
            ],
        ))
        .child(settings_toggle_row(
            "audio-explicit",
            "Треки 18+ (Explicit)",
            Some("Разрешить треки с ненормативной лексикой в Моей волне"),
            app.config.allow_explicit,
            cx.listener(|this, _, _, cx| {
                this.config.allow_explicit = !this.config.allow_explicit;
                this.player.send(Cmd::AllowExplicit(this.config.allow_explicit));
                this.config.save();
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "audio-crossfade",
            "Кроссфейд 6 секунд",
            Some("Плавное перетекание треков друг в друга"),
            app.config.crossfade_secs > 0,
            cx.listener(|this, _, _, cx| {
                this.config.crossfade_secs = if this.config.crossfade_secs > 0 { 0 } else { 6 };
                this.player.send(Cmd::Crossfade(this.config.crossfade()));
                this.config.save();
                cx.notify();
            }),
        ));
    subpage_shell("Настройки аудио", body, cx)
}

/// F. Поведение окна (`modFeatures.windowBehavior` + `taskBarExtensions`)
fn render_mod_window(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let startup_label = match ms.startup_page.as_str() {
        "/search" => "Поиск",
        "/non-music" => "Подкасты и книги",
        "/collection" => "Коллекция",
        _ => "Главная",
    };

    let body = div()
        .flex()
        .flex_col()
        .child(settings_dropdown_row(
            app,
            cx,
            "win-startup-page",
            "Стартовая страница",
            Some("Страница по умолчанию при запуске"),
            startup_label,
            vec![
                (
                    "Главная",
                    ms.startup_page == "/",
                    Box::new(|this| this.update_mod_settings(|s| s.startup_page = "/".into())),
                ),
                (
                    "Поиск",
                    ms.startup_page == "/search",
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.startup_page = "/search".into())
                    }),
                ),
                (
                    "Подкасты и книги",
                    ms.startup_page == "/non-music",
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.startup_page = "/non-music".into())
                    }),
                ),
                (
                    "Коллекция",
                    ms.startup_page == "/collection",
                    Box::new(|this| {
                        this.update_mod_settings(|s| s.startup_page = "/collection".into())
                    }),
                ),
            ],
        ))
        .child(settings_toggle_row(
            "win-save-dim",
            "Сохранять размер окна",
            Some("Сохраняет размер окна при перезапуске"),
            ms.save_window_dimensions,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.save_window_dimensions = !s.save_window_dimensions
                });
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "win-save-pos",
            "Сохранять положение окна",
            Some("Сохраняет положение окна при перезапуске"),
            ms.save_window_position,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.save_window_position = !s.save_window_position);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "win-tray-close",
            "Сворачивать в трей при закрытии",
            Some("Если включено, свернётся в трей. Иначе приложение закроется полностью"),
            ms.minimize_to_tray_on_close,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.minimize_to_tray_on_close = !s.minimize_to_tray_on_close
                });
                cx.notify();
            }),
        ))
        .child(settings_disabled_toggle_row(
            "Включить улучшенное превью окна на панели задач",
            Some("Добавляет кнопки управления воспроизведением на превью окна в панели задач"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Использовать обложку трека в превью окна",
            Some("Если трек играет, заменяет динамичное превью на картинку обложки трека"),
            false,
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Поведение окна", body, cx)
}

/// G. Миниплеер (`modFeatures.miniplayer`)
fn render_mod_miniplayer(cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let body = div()
        .flex()
        .flex_col()
        .child(settings_disabled_toggle_row(
            "Сохранять размер окна",
            Some("Сохраняет размер окна миниплеера при перезапуске"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Сохранять положение окна",
            Some("Сохраняет положение окна миниплеера при перезапуске"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Не отображать окно в таскбаре",
            Some("Скрывает миниплеер с панели задач Windows"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Всегда отображать временные метки",
            Some("Отображает таймкоды в окне миниплеера"),
            false,
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Миниплеер", body, cx)
}

/// H. Скробблинг (`modFeatures.scrobblers.lastfm`)
fn render_mod_scrobbling(cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let body = div()
        .flex()
        .flex_col()
        .child(settings_disabled_toggle_row(
            "Скробблинг в LastFM",
            Some("Отправка прослушанных треков в профиль Last.fm"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_row(
            "Разделитель",
            "Разделитель нескольких исполнителей (Нет / & / | / ,)",
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Синхронизировать лайки",
            Some("Автоматически отмечать лайкнутые треки в Last.fm"),
            false,
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Скробблинг", body, cx)
}

/// I. Скачивание треков (`modFeatures.downloader`)
fn render_mod_downloader(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let dl_path = app.download_dir().to_string_lossy().to_string();

    let body = div()
        .flex()
        .flex_col()
        .child(settings_toggle_row(
            "dl-mp3",
            "Скачивать только в MP3",
            Some("Иначе скачивается FLAC при наличии"),
            ms.downloader_use_mp3,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.downloader_use_mp3 = !s.downloader_use_mp3);
                this.config.download_flac = !this.mod_settings.downloader_use_mp3;
                this.config.save();
                cx.notify();
            }),
        ))
        .child(settings_disabled_toggle_row(
            "Скачивать текстомузыку",
            Some("Если возможно, записывать синхронный текст трека в метаданные файла"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_nav_row(
            "dl-open-dir",
            "Путь для файлов по умолчанию",
            Some(dl_path),
            cx.listener(|this, _, _, _| {
                let dir = this.download_dir();
                let _ = std::fs::create_dir_all(&dir);
                this.open_external_url(&dir.to_string_lossy());
            }),
        ))
        .child(settings_disabled_row(
            "Путь для кеша",
            "Пользовательская папка хранилища сессии и кэша",
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Скачивание треков", body, cx)
}

/// J. Системные настройки
fn render_mod_system(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let ms = &app.mod_settings;
    let body = div()
        .flex()
        .flex_col()
        .child(settings_toggle_row(
            "sys-hotkeys",
            "Глобальные горячие клавиши",
            Some("Настроить комбинации можно в Настройки -> Остальные настройки"),
            ms.global_shortcuts_enabled,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.global_shortcuts_enabled = !s.global_shortcuts_enabled
                });
                crate::media_keys::set_enabled(this.mod_settings.global_shortcuts_enabled);
                cx.notify();
            }),
        ))
        .child(settings_toggle_row(
            "sys-prevent-sleep",
            "Предотвращать отключение монитора",
            Some("Если включено и окно ЯМ видно на экране, монитор не уйдёт в сон от бездействия"),
            ms.prevent_display_sleep,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| {
                    s.prevent_display_sleep = !s.prevent_display_sleep
                });
                crate::tray::Tray::set_prevent_display_sleep(
                    this.mod_settings.prevent_display_sleep,
                );
                cx.notify();
            }),
        ))
        .child(settings_disabled_toggle_row(
            "Запускать приложение при старте системы",
            None,
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_toggle_row(
            "sys-start-min",
            "Запускать свернутым",
            Some("Если включено, приложение запустится свернутым в трей"),
            ms.start_minimized,
            cx.listener(|this, _, _, cx| {
                this.update_mod_settings(|s| s.start_minimized = !s.start_minimized);
                cx.notify();
            }),
        ))
        .child(settings_disabled_toggle_row(
            "Включить аппаратное ускорение",
            Some("Настоятельно рекомендуется не выключать."),
            true,
            "GPUI всегда использует GPU",
        ))
        .child(settings_disabled_toggle_row(
            "Отправлять анонимную статистику",
            Some("Отключит отправку статистики Мода его разработчику."),
            false,
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Системные настройки", body, cx)
}

/// K1. Обновления (`modFeatures.appAutoUpdates`)
fn render_mod_updates(cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let body = div()
        .flex()
        .flex_col()
        .child(settings_disabled_toggle_row(
            "Проверять обновления приложения",
            Some("Автоматический поиск обновлений клиента"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Получать обновления приложения сразу же",
            Some("Отключает постепенную раскатку обновлений"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Проверять обновления модификации",
            Some("Автоматический поиск обновлений YandexMusicModClient"),
            false,
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Обновления", body, cx)
}

/// K2. Ynison Remote
fn render_mod_ynison(cx: &mut Context<YandexMusicApp>) -> AnyElement {
    let body = div()
        .flex()
        .flex_col()
        .child(settings_disabled_toggle_row(
            "Удалённое управление Ynison",
            Some("Синхронизация и управление воспроизведением между устройствами"),
            false,
            UNSUPPORTED_NOTE,
        ))
        .child(settings_disabled_toggle_row(
            "Перехватывать воспроизведение Ynison",
            Some("Автоматически передавать управление на это устройство"),
            false,
            UNSUPPORTED_NOTE,
        ));
    subpage_shell("Ynison Remote", body, cx)
}

fn metric_row(label: &str, old_val: &str, new_val: &str) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .py(px(6.0))
        .border_t_1()
        .border_color(theme::border_subtle())
        .text_size(px(13.0))
        .child(
            div()
                .w(px(200.0))
                .text_color(ca(0xffffff, 0x80))
                .child(label.to_string()),
        )
        .child(
            div()
                .flex_1()
                .text_color(c(theme::TEXT_PRIMARY))
                .child(old_val.to_string()),
        )
        .child(
            div()
                .flex_1()
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(theme::SUCCESS_GREEN))
                .child(new_val.to_string()),
        )
        .into_any_element()
}
