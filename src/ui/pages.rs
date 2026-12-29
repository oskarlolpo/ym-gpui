//! Страницы приложения 5.84.1: Поиск, Коллекция, Концерты, Мне нравится, Плейлист, Альбом,
//! Исполнитель, История, Настройки (с живыми метриками RAM vs 5.84.1) и экран входа.

use crate::app::{AuthFlow, InputFocus, Page, SearchTab, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::home::render_skeleton_body;
use crate::ui::{
    back_circle_btn, card_tile, cover_box, icon, mix_card_tile, nav_history_arrows, page_header,
    pill_tab, sample_cover_tint, section_header, section_header_with_arrows, shelf,
    subpage_header, track_columns_shelf, track_row, track_row_lazy, track_row_numbered,
    track_row_with_id, wide_cover_box,
};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, point, px,
};
use yamusic_core::api::history::Kind as HistoryKind;
use yamusic_core::api::landing::LCard;
use yamusic_core::api::{Track, album_card, artist_card, playlist_card};
use yamusic_core::data::images::Ask;
use yamusic_core::fmt::group_digits;
use yamusic_core::player::{Cmd, ListKind, Source};
pub fn render_login(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let token_focused = app.input_focus == InputFocus::Token;

    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .child(
            div()
                .w(px(460.0))
                .p(px(28.0))
                .rounded(theme::radius_xl())
                .bg(c(theme::BG_CONTENT))
                .border_1()
                .border_color(theme::border_medium())
                .flex()
                .flex_col()
                .gap(px(18.0))
                // Шапка логотипа (классическая 1-контурная звезда 5.84.1)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(14.0))
                        .child(icon("musicLogo", 42.0, c(theme::LOGO_RED)))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(1.0))
                                .child(
                                    div()
                                        .font_family(theme::FONT_HEADLINE)
                                        .text_size(px(24.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .child("Яндекс Музыка"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.5))
                                        .text_color(c(theme::TEXT_SECONDARY))
                                        .child("Классический дизайн 5.84.1 на Rust GPUI"),
                                ),
                        ),
                )
                // Блок входа через ya.ru/device
                .child(match &app.auth_flow {
                    AuthFlow::Idle => div()
                        .id("btn-device-login")
                        .h(px(46.0))
                        .rounded(theme::radius_l())
                        .bg(c(theme::YELLOW))
                        .hover(|s| s.bg(c(theme::YELLOW_HOVER)))
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_size(px(15.0))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(0x000000))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.start_device_auth();
                            cx.notify();
                        }))
                        .child("Войти через Яндекс ID (ya.ru/device)")
                        .into_any_element(),
                    AuthFlow::RequestingCode => div()
                        .py(px(12.0))
                        .text_size(px(14.0))
                        .text_color(c(theme::TEXT_SECONDARY))
                        .child("Запрашиваю код устройства у Яндекса...")
                        .into_any_element(),
                    AuthFlow::WaitingCode { code, .. } => {
                        let user_code = code.user_code.clone();
                        let copy_code = user_code.clone();
                        div()
                            .p(px(16.0))
                            .rounded(theme::radius_l())
                            .bg(c(theme::BG_POPOVER))
                            .border_1()
                            .border_color(ca(theme::YELLOW, 0x55))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .text_size(px(13.0))
                                    .text_color(c(theme::TEXT_SECONDARY))
                                    .child("Откройте ya.ru/device в браузере и введите код:"),
                            )
                            .child(
                                div()
                                    .font_family(theme::FONT_HEADLINE)
                                    .text_size(px(32.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(c(theme::YELLOW))
                                    .child(user_code),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .id("btn-copy-code")
                                            .px(px(14.0))
                                            .py(px(7.0))
                                            .rounded(theme::radius_m())
                                            .bg(theme::surface_active())
                                            .hover(|s| s.bg(theme::surface_pressed()))
                                            .cursor_pointer()
                                            .text_size(px(13.0))
                                            .text_color(c(theme::TEXT_WHITE))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.copy_to_clipboard(
                                                    copy_code.clone(),
                                                    "Код скопирован",
                                                    cx,
                                                );
                                                cx.notify();
                                            }))
                                            .child("Скопировать код"),
                                    )
                                    .child(
                                        div()
                                            .id("btn-open-device-url")
                                            .px(px(14.0))
                                            .py(px(7.0))
                                            .rounded(theme::radius_m())
                                            .bg(c(theme::YELLOW))
                                            .hover(|s| s.bg(c(theme::YELLOW_HOVER)))
                                            .cursor_pointer()
                                            .text_size(px(13.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(0x000000))
                                            .on_click(cx.listener(|this, _, _, _| {
                                                this.open_external_url("https://ya.ru/device");
                                            }))
                                            .child("Открыть ya.ru/device"),
                                    ),
                            )
                            .child(
                                div()
                                    .id("btn-cancel-device-auth")
                                    .text_size(px(12.0))
                                    .text_color(c(theme::TEXT_MUTED))
                                    .hover(|s| s.text_color(c(theme::TEXT_SECONDARY)))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.auth_flow = AuthFlow::Idle;
                                        cx.notify();
                                    }))
                                    .child("Отменить вход по коду"),
                            )
                            .into_any_element()
                    }
                    AuthFlow::Error(err) => div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .p(px(12.0))
                                .rounded(theme::radius_m())
                                .bg(ca(theme::HEART_RED, 0x22))
                                .text_size(px(13.0))
                                .text_color(c(theme::TEXT_WHITE))
                                .child(format!("Ошибка: {err}")),
                        )
                        .child(
                            div()
                                .id("btn-retry-auth")
                                .h(px(40.0))
                                .rounded(theme::radius_m())
                                .bg(c(theme::YELLOW))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_color(c(0x000000))
                                .font_weight(gpui::FontWeight::BOLD)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.start_device_auth();
                                    cx.notify();
                                }))
                                .child("Попробовать снова"),
                        )
                        .into_any_element(),
                })
                // Или вставить OAuth-токен вручную
                .child(div().h(px(1.0)).bg(theme::border_subtle()))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(8.0))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(c(theme::TEXT_SECONDARY))
                                .child("Или вставьте готовый OAuth-токен (кликните по полю и Ctrl+V):"),
                        )
                        .child(
                            div()
                                .id("token-input-box")
                                .h(px(40.0))
                                .px(px(12.0))
                                .rounded(theme::radius_m())
                                .bg(c(theme::BG_INPUT))
                                .border_1()
                                .border_color(if token_focused {
                                    c(theme::YELLOW)
                                } else {
                                    theme::border_medium()
                                })
                                .flex()
                                .items_center()
                                .cursor_text()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.input_focus = InputFocus::Token;
                                    window.focus(&this.focus_handle, cx);
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .text_size(px(13.0))
                                        .text_color(if app.token_input.is_empty() {
                                            c(theme::TEXT_MUTED)
                                        } else {
                                            c(theme::TEXT_WHITE)
                                        })
                                        .truncate()
                                        .child(if app.token_input.is_empty() {
                                            if token_focused {
                                                "Вставьте токен (Ctrl+V) и нажмите Enter...".to_string()
                                            } else {
                                                "y0_AgAAAA...".to_string()
                                            }
                                        } else {
                                            "•".repeat(app.token_input.len().min(36))
                                        }),
                                ),
                        )
                        .when(!app.token_input.trim().is_empty(), |el| {
                            el.child(
                                div()
                                    .id("btn-submit-token")
                                    .h(px(38.0))
                                    .rounded(theme::radius_m())
                                    .bg(theme::surface_active())
                                    .hover(|s| s.bg(theme::surface_pressed()))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(13.5))
                                    .text_color(c(theme::TEXT_WHITE))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        let tok = this.token_input.trim().to_string();
                                        if !tok.is_empty() {
                                            this.complete_login(tok, None, None);
                                            cx.notify();
                                        }
                                    }))
                                    .child("Войти по токену"),
                            )
                        }),
                ),
        )
}


pub fn render_search(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let focused = app.input_focus == InputFocus::Search;
    let mut sections: Vec<AnyElement> = Vec::new();

    if app.search_loading {
        sections.push(
            div()
                .text_size(px(14.0))
                .text_color(c(theme::TEXT_SECONDARY))
                .child("Ищем в каталоге Яндекс Музыки...")
                .into_any_element(),
        );
    }

    if let Some(res) = app.search_results.as_ref() {
        let tracks = std::sync::Arc::new(res.tracks.clone());
        if !tracks.is_empty() {
            sections.push(section(
                "Треки",
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(tracks.iter().take(15).enumerate().map(|(i, t)| {
                        track_row(
                            app,
                            "search-trk",
                            i,
                            t,
                            ListKind::Tracks,
                            format!("search:{}", app.last_searched_query),
                            format!("Поиск: {}", app.last_searched_query),
                            tracks.clone(),
                            cx,
                        )
                    }))
                    .into_any_element(),
            ));
        }
        if !res.artists.is_empty() {
            sections.push(shelf_section(
                app,
                "Исполнители",
                "search-art",
                shelf(
                    app,
                    "search-art",
                    res.artists
                        .iter()
                        .take(10)
                        .enumerate()
                        .map(|(i, a)| card_tile(app, "search-art", i, &artist_card(a), cx))
                        .collect(),
                ),
                cx,
            ));
        }
        if !res.albums.is_empty() {
            sections.push(shelf_section(
                app,
                "Альбомы",
                "search-alb",
                shelf(
                    app,
                    "search-alb",
                    res.albums
                        .iter()
                        .take(12)
                        .enumerate()
                        .map(|(i, a)| card_tile(app, "search-alb", i, &album_card(a), cx))
                        .collect(),
                ),
                cx,
            ));
        }
        if !res.playlists.is_empty() {
            sections.push(shelf_section(
                app,
                "Плейлисты",
                "search-pl",
                shelf(
                    app,
                    "search-pl",
                    res.playlists
                        .iter()
                        .take(12)
                        .enumerate()
                        .map(|(i, p)| card_tile(app, "search-pl", i, &playlist_card(p), cx))
                        .collect(),
                ),
                cx,
            ));
        }
    } else if !app.search_loading {
        match app.search_tab {
            SearchTab::Popular => {
                if let Some(sk) = app.search_skeleton.as_ref() {
                    sections.push(render_skeleton_body(app, "search", sk, 0, false, cx));
                } else if let Some(landing) = app.home_landing.as_ref() {
                    if !landing.mixes.is_empty() {
                        sections.push(shelf_section(
                            app,
                            "Подборки музыки",
                            "search-mix",
                            shelf(
                                app,
                                "search-mix",
                                landing
                                    .mixes
                                    .iter()
                                    .take(14)
                                    .enumerate()
                                    .map(|(i, card)| {
                                        mix_card_tile(
                                            app,
                                            "search-mix",
                                            i,
                                            &card.title,
                                            card.covers.first().map(String::as_str),
                                            None,
                                            &card.target,
                                            cx,
                                        )
                                    })
                                    .collect(),
                            ),
                            cx,
                        ));
                    }
                    if !landing.new_playlists.is_empty() {
                        sections.push(shelf_section(
                            app,
                            "Новые плейлисты",
                            "search-newpl",
                            shelf(
                                app,
                                "search-newpl",
                                landing
                                    .new_playlists
                                    .iter()
                                    .take(12)
                                    .enumerate()
                                    .map(|(i, card)| card_tile(app, "search-newpl", i, card, cx))
                                    .collect(),
                            ),
                            cx,
                        ));
                    }
                } else if app.search_skeleton_loading || app.home_loading {
                    sections.push(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка подборок...")
                            .into_any_element(),
                    );
                }
            }
            SearchTab::History => {
                if app.search_history_loading {
                    sections.push(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка истории поиска...")
                            .into_any_element(),
                    );
                } else if app.search_history_items.is_empty() {
                    sections.push(
                        div()
                            .py(px(48.0))
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .font_family(theme::FONT_HEADLINE)
                                    .text_size(px(theme::TEXT_HEADLINE_M))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(c(theme::TEXT_PRIMARY))
                                    .child("История поиска пуста"),
                            )
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(c(theme::TEXT_SECONDARY))
                                    .child("Здесь появятся треки, артисты и альбомы, которые вы искали"),
                            )
                            .into_any_element(),
                    );
                } else {
                    let tracks_only = std::sync::Arc::new(
                        app.search_history_items
                            .iter()
                            .filter_map(|e| match e {
                                crate::app::SearchHistoryEntry::Track(t) => Some((**t).clone()),
                                _ => None,
                            })
                            .collect::<Vec<_>>(),
                    );
                    let cols: Vec<AnyElement> = app
                        .search_history_items
                        .chunks(5)
                        .enumerate()
                        .map(|(ci, chunk)| {
                            div()
                                .w(px(560.0))
                                .flex_none()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .children(chunk.iter().enumerate().map(|(ri, entry)| {
                                    let idx = ci * 5 + ri;
                                    match entry {
                                        crate::app::SearchHistoryEntry::Track(t) => track_row(
                                            app,
                                            "shist-trk",
                                            idx,
                                            t,
                                            ListKind::Tracks,
                                            "search-history".into(),
                                            "История поиска".into(),
                                            tracks_only.clone(),
                                            cx,
                                        ),
                                        crate::app::SearchHistoryEntry::Entity {
                                            title,
                                            subtitle,
                                            cover,
                                            target,
                                            round,
                                            explicit,
                                            is_album,
                                        } => {
                                            let tgt = target.clone();
                                            let tgt_like = target.clone();
                                            let is_liked = app.liked_entities.contains(target);
                                            let radius = if *round {
                                                theme::radius_pill()
                                            } else {
                                                px(4.0)
                                            };
                                            div()
                                                .id(("shist-ent", idx))
                                                .h(px(56.0))
                                                .px(px(8.0))
                                                .rounded(theme::radius_m())
                                                .hover(|s| s.bg(theme::surface_hover()))
                                                .cursor_pointer()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(12.0))
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    this.open_target(&tgt);
                                                    cx.notify();
                                                }))
                                                .child(cover_box(
                                                    app,
                                                    cover.as_deref(),
                                                    44.0,
                                                    radius,
                                                    Ask::Page,
                                                ))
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
                                                                .gap(px(5.0))
                                                                .min_w_0()
                                                                .child(
                                                                    div()
                                                                        .text_size(px(
                                                                            theme::TEXT_LABEL_M,
                                                                        ))
                                                                        .font_weight(
                                                                            gpui::FontWeight::MEDIUM,
                                                                        )
                                                                        .text_color(c(
                                                                            theme::TEXT_PRIMARY,
                                                                        ))
                                                                        .truncate()
                                                                        .child(title.clone()),
                                                                )
                                                                .when(*explicit, |row| {
                                                                    row.child(icon(
                                                                        "exclamation_xxs",
                                                                        14.0,
                                                                        ca(0xffffff, 0x80),
                                                                    ))
                                                                }),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_size(px(theme::TEXT_LABEL_S))
                                                                .text_color(c(
                                                                    theme::TEXT_SECONDARY,
                                                                ))
                                                                .truncate()
                                                                .child(subtitle.clone()),
                                                        ),
                                                )
                                                .when(*is_album, |row| {
                                                    row.child(
                                                        div()
                                                            .id(("shist-like", idx))
                                                            .size(px(32.0))
                                                            .rounded(px(16.0))
                                                            .hover(|s| s.bg(theme::surface_hover()))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(
                                                                move |this, _, _, cx| {
                                                                    cx.stop_propagation();
                                                                    this.toggle_like_entity(
                                                                        &tgt_like,
                                                                    );
                                                                    cx.notify();
                                                                },
                                                            ))
                                                            .child(icon(
                                                                if is_liked {
                                                                    "liked_xxs"
                                                                } else {
                                                                    "like_xxs"
                                                                },
                                                                16.0,
                                                                if is_liked {
                                                                    c(theme::TEXT_SECONDARY)
                                                                } else {
                                                                    c(theme::TEXT_MUTED)
                                                                },
                                                            )),
                                                    )
                                                })
                                                .child(
                                                    div()
                                                        .w(px(46.0))
                                                        .flex()
                                                        .justify_end()
                                                        .child(icon(
                                                            "arrowRight_xxs",
                                                            16.0,
                                                            c(theme::TEXT_SECONDARY),
                                                        )),
                                                )
                                                .into_any_element()
                                        }
                                    }
                                }))
                                .into_any_element()
                        })
                        .collect();
                    sections.push(shelf_section_opts(
                        app,
                        "История поиска",
                        false,
                        "search-hist-cols",
                        shelf(app, "search-hist-cols", cols),
                        cx,
                    ));
                    sections.push(
                        div()
                            .w_full()
                            .pt(px(16.0))
                            .flex()
                            .justify_center()
                            .child(
                                div()
                                    .id("clear-search-history")
                                    .h(px(36.0))
                                    .px(px(20.0))
                                    .rounded(theme::radius_pill())
                                    .bg(ca(0xffffff, 0x0f))
                                    .hover(|s| s.bg(ca(0xffffff, 0x1c)))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .text_size(px(theme::TEXT_LABEL_M))
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .text_color(c(theme::TEXT_PRIMARY))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.clear_search_history();
                                        cx.notify();
                                    }))
                                    .child("Очистить историю"),
                            )
                            .into_any_element(),
                    );
                }
            }
        }
    }

    // Sticky header поиска 5.84.1 (`SearchPage_header__T2OUM`) + прокручиваемый контент
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .px(px(24.0))
                .pt(px(20.0))
                .pb(px(12.0))
                .bg(c(theme::BG_CONTENT))
                .flex()
                .flex_col()
                .gap(px(16.0))
                // Строка поиска 5.84.1 (`59a3245691e631a0.css`): тёмная пилюля `#141414` + outline `#4d4d4d`
                .child(
                    div()
                        .id("search-input-box")
                        .w_full()
                        .h(px(44.0))
                        .px(px(16.0))
                        .rounded(theme::radius_pill())
                        .bg(c(theme::BG_PLAYER))
                        .border_1()
                        .border_color(if focused {
                            ca(0xffffff, 0x5c)
                        } else {
                            ca(0xffffff, 0x18)
                        })
                        .hover(move |s| {
                            if focused {
                                s
                            } else {
                                s.border_color(ca(0xffffff, 0x30))
                            }
                        })
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .cursor_text()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.input_focus = InputFocus::Search;
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        }))
                        .child(icon("search_xs", 18.0, c(theme::TEXT_SECONDARY)))
                        .child(
                            div()
                                .flex_1()
                                .text_size(px(theme::TEXT_LABEL_M))
                                .text_color(if app.search_query.is_empty() {
                                    c(theme::TEXT_SECONDARY)
                                } else {
                                    c(theme::TEXT_PRIMARY)
                                })
                                .child(if app.search_query.is_empty() {
                                    "Трек, альбом, исполнитель".to_string()
                                } else if focused {
                                    format!("{}|", app.search_query)
                                } else {
                                    app.search_query.clone()
                                }),
                        )
                        .when(!app.search_query.is_empty(), |el| {
                            el.child(
                                div()
                                    .id("search-clear")
                                    .size(px(26.0))
                                    .rounded(theme::radius_pill())
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .hover(|s| s.bg(theme::surface_active()))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        cx.stop_propagation();
                                        this.search_query.clear();
                                        this.search_results = None;
                                        this.last_searched_query.clear();
                                        cx.notify();
                                    }))
                                    .child(icon("close_xxs", 14.0, c(theme::TEXT_SECONDARY))),
                            )
                        }),
                )
                .when(app.search_results.is_none(), |el| {
                    el.child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(8.0))
                            .child(search_filter_pill(
                                "tab-popular",
                                "Популярное",
                                app.search_tab == SearchTab::Popular,
                                cx.listener(|this, _, _, cx| {
                                    this.search_tab = SearchTab::Popular;
                                    cx.notify();
                                }),
                            ))
                            .child(search_filter_pill(
                                "tab-history",
                                "История",
                                app.search_tab == SearchTab::History,
                                cx.listener(|this, _, _, cx| {
                                    this.search_tab = SearchTab::History;
                                    if !this.search_history_loaded
                                        && !this.search_history_loading
                                    {
                                        this.load_search_history();
                                    }
                                    cx.notify();
                                }),
                            )),
                    )
                }),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("search-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .track_scroll(&app.main_scroll)
                        .px(px(24.0))
                        .pt(px(8.0))
                        .pb(px(32.0))
                        .flex()
                        .flex_col()
                        .gap(px(24.0))
                        .children(sections),
                )
                .child(crate::ui::scrollbar::render_vertical_scrollbar(
                    app,
                    "search-sb",
                    &app.main_scroll,
                    cx,
                )),
        )
}

fn section(title: &str, body: AnyElement) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .child(section_header(title.to_string(), None))
        .child(body)
        .into_any_element()
}

fn shelf_section(
    app: &YandexMusicApp,
    title: &str,
    shelf_key: &str,
    body: AnyElement,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    shelf_section_opts(app, title, true, shelf_key, body, cx)
}

fn shelf_section_opts(
    app: &YandexMusicApp,
    title: &str,
    more: bool,
    shelf_key: &str,
    body: AnyElement,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let key_hover = shelf_key.to_string();
    div()
        .id(SharedString::from(format!("pg-sh-wrap-{shelf_key}")))
        .flex()
        .flex_col()
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.hovered_shelf = Some(key_hover.clone());
            } else if this.hovered_shelf.as_deref() == Some(key_hover.as_str()) {
                this.hovered_shelf = None;
            }
            cx.notify();
        }))
        .child(section_header_with_arrows(
            app,
            title.to_string(),
            more,
            Some(shelf_key.to_string()),
            cx,
        ))
        .child(body)
        .into_any_element()
}

pub fn render_collection(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let mut sections: Vec<AnyElement> = Vec::new();

    if let Some(col) = app.collection.as_ref() {
        // «Мне нравится >» с настоящей обложкой 60×60 + 2-колоночная полка по 4 трека (1-в-1 скрин 5!)
        let likes_tracks = col.likes_preview.clone();
        sections.push(
            div()
                .id("col-likes-wrap")
                .flex()
                .flex_col()
                .gap(px(12.0))
                .on_hover(cx.listener(|this, hovered, _, cx| {
                    if *hovered {
                        this.hovered_shelf = Some("col-likes".into());
                    } else if this.hovered_shelf.as_deref() == Some("col-likes") {
                        this.hovered_shelf = None;
                    }
                    cx.notify();
                }))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .id("col-likes-head")
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(14.0))
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.navigate(Page::Likes);
                                    cx.notify();
                                }))
                                .child(cover_box(
                                    app,
                                    col.likes_cover.as_deref(),
                                    60.0,
                                    theme::radius_m(),
                                    Ask::Page,
                                ))
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .font_family(theme::FONT_HEADLINE)
                                                        .text_size(px(theme::TEXT_HEADLINE_M))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(c(theme::TEXT_PRIMARY))
                                                        .child("Мне нравится"),
                                                )
                                                .child(icon(
                                                    "arrowRight_xxs",
                                                    16.0,
                                                    c(theme::TEXT_SECONDARY),
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(theme::TEXT_LABEL_S))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(c(theme::TEXT_SECONDARY))
                                                .child(yamusic_core::fmt::tracks_word(col.likes_count)),
                                        ),
                                ),
                        )
                        .child(section_header_with_arrows(
                            app,
                            "",
                            false,
                            Some("col-likes".into()),
                            cx,
                        )),
                )
                .child(track_columns_shelf(
                    app,
                    "col-likes",
                    "col-like-trk",
                    &likes_tracks,
                    ListKind::Likes,
                    "likes".into(),
                    "Мне нравится".into(),
                    cx,
                ))
                .into_any_element(),
        );

        // Блоки серверного скелета Коллекции (например, «Мой 2026 >» — 1-в-1 со скриншотом 5!)
        if let Some(sk) = app.collection_skeleton.as_ref() {
            sections.push(render_skeleton_body(app, "colsk", sk, 0, false, cx));
        }

        // «Тайник»: забытые лайки
        if let Some(stash) = col.stash.as_ref() {
            if !stash.tracks.is_empty() {
                let title = stash
                    .playlist
                    .as_ref()
                    .map(|p| p.title.clone())
                    .filter(|t| !t.is_empty())
                    .unwrap_or_else(|| "Тайник".to_string());
                sections.push(shelf_section(
                    app,
                    &title,
                    "col-stash",
                    track_columns_shelf(
                        app,
                        "col-stash",
                        "col-stash-trk",
                        &stash.tracks,
                        ListKind::Tracks,
                        "stash".into(),
                        title.clone(),
                        cx,
                    ),
                    cx,
                ));
            }
        }

        for (ti, (title, pls)) in col.playlist_tabs.iter().enumerate() {
            if pls.is_empty() {
                continue;
            }
            let key = format!("col-pl-{ti}");
            sections.push(shelf_section(
                app,
                title,
                &key,
                shelf(
                    app,
                    &key,
                    pls.iter()
                        .take(20)
                        .enumerate()
                        .map(|(i, p)| {
                            card_tile(app, "col-pl", ti * 1000 + i, &playlist_card(p), cx)
                        })
                        .collect(),
                ),
                cx,
            ));
        }
        for (ti, (title, albs)) in col.album_tabs.iter().enumerate() {
            if albs.is_empty() {
                continue;
            }
            let key = format!("col-alb-{ti}");
            sections.push(shelf_section(
                app,
                title,
                &key,
                shelf(
                    app,
                    &key,
                    albs.iter()
                        .take(20)
                        .enumerate()
                        .map(|(i, a)| card_tile(app, "col-alb", ti * 1000 + i, &album_card(a), cx))
                        .collect(),
                ),
                cx,
            ));
        }
        if !col.top_artists.is_empty() {
            sections.push(shelf_section(
                app,
                "Топ исполнителей",
                "col-art",
                shelf(
                    app,
                    "col-art",
                    col.top_artists
                        .iter()
                        .take(20)
                        .enumerate()
                        .map(|(i, ta)| card_tile(app, "col-art", i, &artist_card(&ta.artist), cx))
                        .collect(),
                ),
                cx,
            ));
        }
    } else if app.collection_loading {
        sections.push(
            div()
                .text_size(px(14.0))
                .text_color(c(theme::TEXT_SECONDARY))
                .child("Загрузка коллекции...")
                .into_any_element(),
        );
    }

    // Sticky header Коллекции 5.84.1 (`CollectionPage_root_withCollectionColor__4kV02`) + контент
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_none()
                .px(px(24.0))
                .pt(px(24.0))
                .pb(px(4.0))
                .bg(c(theme::BG_CONTENT))
                .child(page_header(
                    "Коллекция",
                    Some(
                        div()
                            .flex()
                            .flex_row()
                            .text_size(px(theme::TEXT_LABEL_S))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("У вашей музыки есть ")
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(theme::collection_accent_color(app.collection_hue))
                                    .child("цвет"),
                            )
                            .into_any_element(),
                    ),
                )),
        )
        .child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("collection-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .restrict_scroll_to_axis()
                        .track_scroll(&app.main_scroll)
                        .px(px(24.0))
                        .pt(px(8.0))
                        .pb(px(32.0))
                        .flex()
                        .flex_col()
                        .gap(px(30.0))
                        .children(sections),
                )
                .child(crate::ui::scrollbar::render_vertical_scrollbar(
                    app,
                    "collection-sb",
                    &app.main_scroll,
                    cx,
                )),
        )
}

fn concert_tile(
    app: &YandexMusicApp,
    index: usize,
    card: &LCard,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let target = card.target.clone();
    div()
        .id(("concert", index))
        .w(px(270.0))
        .flex_none()
        .cursor_pointer()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .rounded(px(12.0))
        .hover(|s| s.opacity(0.92))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_target(&target);
            cx.notify();
        }))
        .child(
            div()
                .relative()
                .child(wide_cover_box(
                    app,
                    card.covers.first().map(String::as_str),
                    270.0,
                    310.0,
                    px(12.0),
                    Ask::Shown,
                ))
                // `.ConcertCard_date__ECoa3`
                .when_some(card.date.as_ref(), |el, (month, day, weekday)| {
                    el.child(
                        div()
                            .absolute()
                            .top(px(12.0))
                            .left(px(12.0))
                            .w(px(54.0))
                            .py(px(6.0))
                            .rounded(px(10.0))
                            .bg(c(theme::YELLOW))
                            .shadow(vec![gpui::BoxShadow {
                                color: ca(0x000000, 0x55).into(),
                                offset: point(px(0.0), px(2.0)),
                                blur_radius: px(10.0),
                                spread_radius: px(0.0),
                                inset: false,
                            }])
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(1.0))
                            .text_color(c(0x000000))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .line_height(px(12.0))
                                    .child(month.to_uppercase()),
                            )
                            .child(
                                div()
                                    .font_family(theme::FONT_HEADLINE)
                                    .text_size(px(22.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .line_height(px(22.0))
                                    .child(day.clone()),
                            )
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .line_height(px(12.0))
                                    .child(weekday.clone()),
                            ),
                    )
                }),
        )
        // `.ConcertCardWithImage_meta__mhsYf`
        .child(
            div()
                .min_h(px(44.0))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .text_size(px(15.5))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_WHITE))
                        .truncate()
                        .child(card.title.clone()),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .text_color(c(theme::TEXT_SECONDARY))
                        .truncate()
                        .child(if card.sub2.is_empty() {
                            card.subtitle.clone()
                        } else {
                            format!("{} · {}", card.subtitle, card.sub2)
                        }),
                ),
        )
        .into_any_element()
}

pub fn render_concerts(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let mut sections: Vec<AnyElement> = Vec::new();

    match app.concerts.as_ref() {
        Some(block) if !block.cards.is_empty() => {
            let split = block.cards.len().min(6);
            sections.push(shelf_section(
                app,
                "Топ для вас",
                "concerts-top",
                shelf(
                    app,
                    "concerts-top",
                    block
                        .cards
                        .iter()
                        .take(split)
                        .enumerate()
                        .map(|(i, card)| concert_tile(app, i, card, cx))
                        .collect(),
                ),
                cx,
            ));
            if block.cards.len() > split {
                sections.push(shelf_section(
                    app,
                    "Концерты для вас",
                    "concerts-rest",
                    shelf(
                        app,
                        "concerts-rest",
                        block
                            .cards
                            .iter()
                            .skip(split)
                            .take(24)
                            .enumerate()
                            .map(|(i, card)| concert_tile(app, 100 + i, card, cx))
                            .collect(),
                    ),
                    cx,
                ));
            }
        }
        _ if app.concerts_loading => {
            // Скелетоны `.ConcertCardWithImage_shimmer*` только во время загрузки
            sections.push(section(
                "Топ для вас",
                div()
                    .flex()
                    .flex_row()
                    .gap(px(16.0))
                    .children((0..3).map(|_| {
                        div()
                            .w(px(270.0))
                            .flex_none()
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .child(div().w(px(270.0)).h(px(310.0)).rounded(px(12.0)).bg(c(0x1f1f1f)))
                            .child(div().w(px(190.0)).h(px(15.0)).rounded(px(7.0)).bg(c(0x1f1f1f)))
                            .child(div().w(px(140.0)).h(px(12.0)).rounded(px(6.0)).bg(c(0x1a1a1a)))
                    }))
                    .into_any_element(),
            ));
        }
        _ => {
            sections.push(
                div()
                    .py(px(48.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(icon("ticket_m", 34.0, c(theme::TEXT_MUTED)))
                    .child(
                        div()
                            .text_size(px(14.5))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Концертов поблизости не найдено"),
                    )
                    .child(
                        div()
                            .id("concerts-retry-btn")
                            .px(px(18.0))
                            .py(px(9.0))
                            .rounded(theme::radius_pill())
                            .bg(ca(0xffffff, 0x12))
                            .hover(|s| s.bg(ca(0xffffff, 0x20)))
                            .cursor_pointer()
                            .text_size(px(13.5))
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(c(theme::TEXT_WHITE))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.load_concerts();
                                cx.notify();
                            }))
                            .child("Обновить"),
                    )
                    .into_any_element(),
            );
        }
    }

    div()
        .id("concerts-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .px(px(24.0))
        .py(px(22.0))
        .flex()
        .flex_col()
        .gap(px(26.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .child(nav_history_arrows(app, "concerts-nav", cx))
                .child(
                    div()
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(theme::TEXT_VIBE_M))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child("Концерты"),
                ),
        )
        .children(sections)
}

// ---------- общие помощники для Этапа 6 (PageHeaderBase 5.84.1 + MusicHistoryBlock) ----------

fn plural_ru(n: usize, one: &'static str, few: &'static str, many: &'static str) -> String {
    let m100 = n % 100;
    let m10 = n % 10;
    let word = if (11..=14).contains(&m100) {
        many
    } else if m10 == 1 {
        one
    } else if (2..=4).contains(&m10) {
        few
    } else {
        many
    };
    format!("{} {word}", group_digits(n as u64))
}

fn format_total_duration_ru(tracks: &[Track]) -> String {
    let total_secs: u64 = tracks.iter().map(|t| t.duration_ms / 1000).sum();
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    if hours > 0 {
        format!("{hours} ч {mins} мин")
    } else {
        format!("{} мин", mins.max(1))
    }
}

fn format_history_date_ru(iso: &str) -> String {
    let parts: Vec<&str> = iso.split('-').collect();
    if parts.len() == 3 {
        if let (Ok(m), Ok(d)) = (parts[1].parse::<usize>(), parts[2].parse::<u32>()) {
            let months = [
                "", "января", "февраля", "марта", "апреля", "мая", "июня", "июля", "августа",
                "сентября", "октября", "ноября", "декабря",
            ];
            if (1..=12).contains(&m) {
                return format!("{d} {}", months[m]);
            }
        }
    }
    iso.to_string()
}

fn rgb_to_u32([r, g, b]: [u8; 3]) -> u32 {
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

/// Круглая 40×40 кнопка действия в шапке сущности (`PageHeaderBase_controls`, 1-в-1 с 5.84.1).
fn entity_circle_btn(
    id: &'static str,
    icon_name: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .size(px(40.0))
        .rounded(px(20.0))
        .bg(if active {
            ca(0xffffff, 0x1a)
        } else {
            ca(0xffffff, 0x10)
        })
        .hover(|s| s.bg(ca(0xffffff, 0x1f)))
        .cursor_pointer()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .on_click(on_click)
        .child(icon(
            icon_name,
            18.0,
            if active {
                c(theme::TEXT_WHITE)
            } else {
                c(theme::TEXT_PRIMARY)
            },
        ))
        .into_any_element()
}

/// Жёлтая 40px главная кнопка «Слушать» / «Пауза» в шапке сущности (`PageHeaderBase_controls`).
fn entity_play_btn(
    id: &'static str,
    is_playing: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .h(px(40.0))
        .px(px(20.0))
        .rounded(theme::radius_pill())
        .bg(c(theme::YELLOW))
        .hover(|s| s.bg(c(theme::YELLOW_HOVER)))
        .cursor_pointer()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .on_click(on_click)
        .child(icon(
            if is_playing { "pause_xs" } else { "play_xs" },
            15.0,
            c(0x000000),
        ))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(0x000000))
                .child(if is_playing { "Пауза" } else { "Слушать" }),
        )
        .into_any_element()
}

/// Вторичная 40px пилюля с иконкой («Трейлер» / «Моя волна» в шапке сущности).
fn entity_icon_pill_btn(
    id: &'static str,
    icon_name: &'static str,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .h(px(40.0))
        .px(px(16.0))
        .rounded(theme::radius_pill())
        .bg(ca(0xffffff, 0x10))
        .hover(|s| s.bg(ca(0xffffff, 0x1f)))
        .cursor_pointer()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .on_click(on_click)
        .child(icon(icon_name, 16.0, c(theme::TEXT_WHITE)))
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(c(theme::TEXT_WHITE))
                .child(label),
        )
        .into_any_element()
}

/// Виртуализированный диапазон индексов строк треков (строка `56px` + `gap 2px` = `58px`),
/// чтобы рендер «Мне нравится» / больших плейлистов создавал только ~32 видимых элемента вместо 250–444+.
fn virtual_track_range(app: &YandexMusicApp, header_h: f32, total: usize) -> (usize, usize) {
    if total == 0 {
        return (0, 0);
    }
    let scroll_y = (-f32::from(app.main_scroll.offset().y)).max(0.0);
    let first = ((scroll_y - header_h).max(0.0) / 58.0) as usize;
    let start = first.saturating_sub(6).min(total);
    let end = (first + 28).min(total);
    (start, end)
}

/// Полоса мгновенной фильтрации треков (используется на «Мне нравится» и больших плейлистах).
fn track_filter_bar(
    app: &YandexMusicApp,
    show_sort: bool,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let focused = app.input_focus == InputFocus::LikesFilter;
    let query = app.likes_filter.clone();
    let has_query = !query.is_empty();
    let sort_mode = app.likes_sort;

    div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .id("likes-filter-input")
                .h(px(38.0))
                .w(px(300.0))
                .px(px(14.0))
                .rounded(theme::radius_pill())
                .bg(if focused {
                    ca(0xffffff, 0x14)
                } else {
                    ca(0xffffff, 0x0c)
                })
                .border_1()
                .border_color(if focused {
                    ca(0xffffff, 0x40)
                } else {
                    ca(0xffffff, 0x0a)
                })
                .cursor_text()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.input_focus = InputFocus::LikesFilter;
                    cx.notify();
                }))
                .child(icon("search_xs", 16.0, c(theme::TEXT_SECONDARY)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(13.5))
                        .text_color(if has_query {
                            c(theme::TEXT_WHITE)
                        } else {
                            c(theme::TEXT_SECONDARY)
                        })
                        .truncate()
                        .child(if has_query {
                            if focused {
                                format!("{query}|")
                            } else {
                                query
                            }
                        } else if focused {
                            "|".to_string()
                        } else {
                            "Поиск по трекам".to_string()
                        }),
                )
                .when(has_query, |el| {
                    el.child(
                        div()
                            .id("likes-filter-clear")
                            .size(px(22.0))
                            .rounded(px(11.0))
                            .hover(|s| s.bg(ca(0xffffff, 0x18)))
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .on_click(cx.listener(|this, _, _, cx| {
                                cx.stop_propagation();
                                this.likes_filter.clear();
                                cx.notify();
                            }))
                            .child(icon("close_xxs", 12.0, c(theme::TEXT_SECONDARY))),
                    )
                }),
        )
        .when(show_sort, |el| {
            el.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(6.0))
                    .child(search_filter_pill(
                        "likes-sort-new",
                        "Сначала новые",
                        sort_mode == 0,
                        cx.listener(|this, _, _, cx| {
                            this.likes_sort = 0;
                            cx.notify();
                        }),
                    ))
                    .child(search_filter_pill(
                        "likes-sort-title",
                        "По названию",
                        sort_mode == 1,
                        cx.listener(|this, _, _, cx| {
                            this.likes_sort = 1;
                            cx.notify();
                        }),
                    ))
                    .child(search_filter_pill(
                        "likes-sort-artist",
                        "По артисту",
                        sort_mode == 2,
                        cx.listener(|this, _, _, cx| {
                            this.likes_sort = 2;
                            cx.notify();
                        }),
                    )),
            )
        })
        .into_any_element()
}

fn filter_and_sort_tracks(tracks: &[Track], query: &str, sort: u8) -> Vec<Track> {
    let q = query.trim().to_lowercase();
    let mut out: Vec<Track> = if q.is_empty() {
        tracks.to_vec()
    } else {
        tracks
            .iter()
            .filter(|t| {
                t.title.to_lowercase().contains(&q) || t.artists.to_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    };
    match sort {
        1 => out.sort_by_key(|a| a.title.to_lowercase()),
        2 => out.sort_by_key(|a| a.artists.to_lowercase()),
        _ => {}
    }
    out
}

pub fn render_likes(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let all_tracks = app.likes_tracks.clone();
    let shown_tracks = filter_and_sort_tracks(&all_tracks, &app.likes_filter, app.likes_sort);
    let tracks_play = shown_tracks.clone();
    let tracks_shuf = shown_tracks.clone();
    let is_this_playing = app.state.playing
        && matches!(
            &app.state.source,
            Source::List {
                kind: ListKind::Likes,
                ..
            }
        );

    let tint = 0x8f2329u32;
    let total_count = all_tracks.len().max(app.likes_count as usize);
    let meta_text = if all_tracks.is_empty() {
        plural_ru(total_count, "трек", "трека", "треков")
    } else {
        format!(
            "{} · {}",
            plural_ru(total_count, "трек", "трека", "треков"),
            format_total_duration_ru(&all_tracks)
        )
    };

    div()
        .id("likes-scroll")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .flex()
        .flex_col()
        // Верхняя шапка с мягким фоновым градиентом цвета обложки (`PageHeaderBase`, обложка 204×204)
        .child(
            div()
                .w_full()
                .px(px(24.0))
                .pt(px(20.0))
                .pb(px(24.0))
                .bg(linear_gradient(
                    180.0,
                    linear_color_stop(ca(tint, 0x42), 0.0),
                    linear_color_stop(c(theme::BG_CONTENT), 1.0),
                ))
                .flex()
                .flex_col()
                .gap(px(20.0))
                .child(nav_history_arrows(app, "likes-nav", cx))
                .child(
                    div()
                        .flex()
                        .when(app.viewport_width < 1060.0, |d| {
                            d.flex_col().items_start().gap(px(18.0))
                        })
                        .when(app.viewport_width >= 1060.0, |d| {
                            d.flex_row().items_end().gap(px(24.0))
                        })
                        .child(cover_box(
                            app,
                            app.likes_cover().as_deref(),
                            204.0,
                            px(12.0),
                            Ask::Shown,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(c(theme::TEXT_SECONDARY))
                                        .child("Плейлист"),
                                )
                                .child(
                                    div()
                                        .font_family(theme::FONT_HEADLINE)
                                        .text_size(px(38.0))
                                        .line_height(px(42.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .child("Мне нравится"),
                                )
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .text_color(c(theme::TEXT_SECONDARY))
                                        .child(meta_text),
                                )
                                .child(
                                    div()
                                        .pt(px(8.0))
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(12.0))
                                        .child(entity_play_btn(
                                            "likes-play-all",
                                            is_this_playing,
                                            cx.listener(move |this, _, _, cx| {
                                                if is_this_playing {
                                                    this.player.send(Cmd::PlayPause);
                                                } else {
                                                    this.play_tracks(
                                                        ListKind::Likes,
                                                        "likes".into(),
                                                        "Мне нравится".into(),
                                                        tracks_play.clone(),
                                                        0,
                                                    );
                                                }
                                                cx.notify();
                                            }),
                                        ))
                                        .child(entity_icon_pill_btn(
                                            "likes-wave-btn",
                                            "vibe_xxs",
                                            "Моя волна",
                                            cx.listener(|this, _, _, cx| {
                                                this.start_wave_station(
                                                    "user:onyourwave".into(),
                                                    "Моя волна".into(),
                                                    "Мне нравится".into(),
                                                );
                                                cx.notify();
                                            }),
                                        ))
                                        .child(entity_circle_btn(
                                            "likes-shuffle-btn",
                                            "shuffle_xs",
                                            false,
                                            cx.listener(move |this, _, _, cx| {
                                                this.play_tracks_shuffled(
                                                    ListKind::Likes,
                                                    "likes".into(),
                                                    "Мне нравится".into(),
                                                    tracks_shuf.clone(),
                                                );
                                                cx.notify();
                                            }),
                                        ))
                                        .child(entity_circle_btn(
                                            "likes-share-btn",
                                            "share_xxs",
                                            false,
                                            cx.listener(|this, _, _, cx| {
                                                this.copy_entity_link("likes", cx);
                                                cx.notify();
                                            }),
                                        )),
                                ),
                        ),
                ),
        )
        // Полоса поиска/сортировки + таблица треков
        .child(
            div()
                .w_full()
                .px(px(24.0))
                .pb(px(32.0))
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(track_filter_bar(app, true, cx))
                .when(app.likes_loading && all_tracks.is_empty(), |el| {
                    el.child(
                        div()
                            .py(px(12.0))
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка любимых треков..."),
                    )
                })
                .when(
                    !app.likes_loading && shown_tracks.is_empty() && !all_tracks.is_empty(),
                    |el| {
                        el.child(
                            div()
                                .py(px(16.0))
                                .text_size(px(14.0))
                                .text_color(c(theme::TEXT_SECONDARY))
                                .child("Ничего не найдено по запросу"),
                        )
                    },
                )
                .child({
                    let total = shown_tracks.len();
                    let (v_lo, v_hi) = virtual_track_range(app, 360.0, total);
                    let shared = std::sync::Arc::new(shown_tracks);
                    let top_h = v_lo as f32 * 58.0;
                    let bot_h = (total.saturating_sub(v_hi)) as f32 * 58.0;
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .when(top_h > 0.5, |d| d.child(div().h(px(top_h)).flex_none()))
                        .children(
                            shared[v_lo..v_hi]
                                .iter()
                                .enumerate()
                                .map(|(off, t)| {
                                    let i = v_lo + off;
                                    track_row_lazy(
                                        app,
                                        "likes-row",
                                        i,
                                        true,
                                        t,
                                        ListKind::Likes,
                                        "likes".into(),
                                        "Мне нравится".into(),
                                        shared.clone(),
                                        cx,
                                    )
                                }),
                        )
                        .when(bot_h > 0.5, |d| d.child(div().h(px(bot_h)).flex_none()))
                }),
        )
}

pub fn render_playlist(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    div()
        .id("playlist-scroll")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .flex()
        .flex_col()
        .when(app.active_playlist_loading && app.active_playlist.is_none(), |el| {
            el.child(
                div()
                    .px(px(24.0))
                    .py(px(22.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(back_circle_btn("playlist-back-loading", cx))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка плейлиста..."),
                    ),
            )
        })
        .when_some(app.active_playlist.as_ref(), |el, (pl, all_tracks)| {
            let likes_cov = if pl.covers.is_empty() && (pl.kind == "3" || pl.title == "Мне нравится") {
                app.likes_cover()
            } else {
                None
            };
            let cover = pl.covers.first().map(String::as_str).or(likes_cov.as_deref());
            let shown_tracks = filter_and_sort_tracks(all_tracks, &app.likes_filter, 0);
            let tracks_play = shown_tracks.clone();
            let pl_id = format!("{}:{}", pl.uid, pl.kind);
            let pl_target = format!("playlist:{}:{}", pl.uid, pl.kind);
            let pl_title = pl.title.clone();
            let pl_id_rows = pl_id.clone();
            let pl_title_rows = pl_title.clone();
            let seed = pl.seed();
            let seed_title = pl.title.clone();
            let t_like = pl_target.clone();
            let t_share = pl_target.clone();
            let t_more = pl_target.clone();
            let title_more = pl.title.clone();
            let sub_more = pl.owner.clone();
            let cov_more = cover.map(String::from);
            let is_liked = app.liked_entities.contains(&pl_target);
            let is_this_playing = app.state.playing
                && matches!(
                    &app.state.source,
                    Source::List {
                        kind: ListKind::Playlist,
                        id,
                        ..
                    } if id == &pl_id
                );

            let tint = pl
                .color
                .map(rgb_to_u32)
                .unwrap_or_else(|| sample_cover_tint(app, cover, 400));
            let mut meta_parts = Vec::new();
            if !pl.generated && !pl.owner.is_empty() {
                meta_parts.push(pl.owner.clone());
            }
            meta_parts.push(plural_ru(all_tracks.len(), "трек", "трека", "треков"));
            if !all_tracks.is_empty() {
                meta_parts.push(format_total_duration_ru(all_tracks));
            }
            if pl.likes > 0 {
                meta_parts.push(format!("♡ {}", group_digits(pl.likes)));
            }

            el.child(
                div()
                    .w_full()
                    .px(px(24.0))
                    .pt(px(20.0))
                    .pb(px(24.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(ca(tint, 0x42), 0.0),
                        linear_color_stop(c(theme::BG_CONTENT), 1.0),
                    ))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(nav_history_arrows(app, "playlist-nav", cx))
                    .child(
                        div()
                            .flex()
                            .when(app.viewport_width < 1060.0, |d| {
                                d.flex_col().items_start().gap(px(18.0))
                            })
                            .when(app.viewport_width >= 1060.0, |d| {
                                d.flex_row().items_end().gap(px(24.0))
                            })
                            .child(cover_box(app, cover, 204.0, px(12.0), Ask::Shown))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child("Плейлист"),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(36.0))
                                            .line_height(px(40.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_WHITE))
                                            .child(pl.title.clone()),
                                    )
                                    .when(!pl.description.is_empty(), |d| {
                                        d.child(
                                            div()
                                                .text_size(px(13.5))
                                                .text_color(c(theme::TEXT_SECONDARY))
                                                .child(pl.description.clone()),
                                        )
                                    })
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child(meta_parts.join(" · ")),
                                    )
                                    .child(
                                        div()
                                            .pt(px(8.0))
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(entity_play_btn(
                                                "pl-play-all",
                                                is_this_playing,
                                                cx.listener(move |this, _, _, cx| {
                                                    if is_this_playing {
                                                        this.player.send(Cmd::PlayPause);
                                                    } else {
                                                        this.play_tracks(
                                                            ListKind::Playlist,
                                                            pl_id.clone(),
                                                            pl_title.clone(),
                                                            tracks_play.clone(),
                                                            0,
                                                        );
                                                    }
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_icon_pill_btn(
                                                "pl-wave-btn",
                                                "vibe_xxs",
                                                "Моя волна",
                                                cx.listener(move |this, _, _, cx| {
                                                    this.start_wave_station(
                                                        seed.clone(),
                                                        "Волна по плейлисту".into(),
                                                        seed_title.clone(),
                                                    );
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "pl-like-btn",
                                                if is_liked { "liked_xs" } else { "like_xs" },
                                                is_liked,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.toggle_like_entity(&t_like);
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "pl-share-btn",
                                                "share_xxs",
                                                false,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.copy_entity_link(&t_share, cx);
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "pl-more-btn",
                                                "more_xs",
                                                false,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.entity_menu = Some(
                                                        crate::app::EntityMenuTarget {
                                                            title: title_more.clone(),
                                                            subtitle: sub_more.clone(),
                                                            cover: cov_more.clone(),
                                                            target: t_more.clone(),
                                                            round: false,
                                                        },
                                                    );
                                                    cx.notify();
                                                }),
                                            )),
                                    ),
                            ),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .px(px(24.0))
                    .pb(px(32.0))
                    .flex()
                    .flex_col()
                    .gap(px(14.0))
                    .when(all_tracks.len() > 12, |d| {
                        d.child(track_filter_bar(app, false, cx))
                    })
                    .child({
                        let total = shown_tracks.len();
                        let (v_lo, v_hi) = virtual_track_range(app, 360.0, total);
                        let shared = std::sync::Arc::new(shown_tracks);
                        let top_h = v_lo as f32 * 58.0;
                        let bot_h = (total.saturating_sub(v_hi)) as f32 * 58.0;
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .when(top_h > 0.5, |d| d.child(div().h(px(top_h)).flex_none()))
                            .children(
                                shared[v_lo..v_hi]
                                    .iter()
                                    .enumerate()
                                    .map(|(off, t)| {
                                        let i = v_lo + off;
                                        track_row_lazy(
                                            app,
                                            "pl-row",
                                            i,
                                            true,
                                            t,
                                            ListKind::Playlist,
                                            pl_id_rows.clone(),
                                            pl_title_rows.clone(),
                                            shared.clone(),
                                            cx,
                                        )
                                    }),
                            )
                            .when(bot_h > 0.5, |d| d.child(div().h(px(bot_h)).flex_none()))
                    }),
            )
        })
}

pub fn render_album(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    div()
        .id("album-scroll")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .flex()
        .flex_col()
        .when(app.active_album_loading && app.active_album.is_none(), |el| {
            el.child(
                div()
                    .px(px(24.0))
                    .py(px(22.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(back_circle_btn("album-back-loading", cx))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка альбома..."),
                    ),
            )
        })
        .when_some(app.active_album.as_ref(), |el, (alb, tracks)| {
            let tracks_play = tracks.clone();
            let alb_id = alb.id.clone();
            let alb_target = format!("album:{}", alb.id);
            let alb_title = alb.title.clone();
            let alb_id_rows = alb_id.clone();
            let alb_title_rows = alb_title.clone();
            let t_like = alb_target.clone();
            let t_share = alb_target.clone();
            let t_more = alb_target.clone();
            let title_more = alb.title.clone();
            let sub_more = alb.artists.clone();
            let cov_more = alb.cover.clone();
            let is_liked = app.liked_entities.contains(&alb_target);
            let is_this_playing = app.state.playing
                && matches!(
                    &app.state.source,
                    Source::List {
                        kind: ListKind::Album,
                        id,
                        ..
                    } if id == &alb_id
                );

            let tint = sample_cover_tint(app, alb.cover.as_deref(), 400);
            let kind_label = match alb.kind.as_str() {
                "single" => "Сингл",
                "compilation" => "Сборник",
                _ => "Альбом",
            };
            let artist_count = alb.artist_list.len();
            let mut extra_meta = Vec::new();
            if let Some(y) = alb.year {
                extra_meta.push(y.to_string());
            }
            extra_meta.push(plural_ru(tracks.len(), "трек", "трека", "треков"));
            if !tracks.is_empty() {
                extra_meta.push(format_total_duration_ru(tracks));
            }

            el.child(
                div()
                    .w_full()
                    .px(px(24.0))
                    .pt(px(20.0))
                    .pb(px(24.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(ca(tint, 0x42), 0.0),
                        linear_color_stop(c(theme::BG_CONTENT), 1.0),
                    ))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(nav_history_arrows(app, "album-nav", cx))
                    .child(
                        div()
                            .flex()
                            .when(app.viewport_width < 1060.0, |d| {
                                d.flex_col().items_start().gap(px(18.0))
                            })
                            .when(app.viewport_width >= 1060.0, |d| {
                                d.flex_row().items_end().gap(px(24.0))
                            })
                            .child(cover_box(
                                app,
                                alb.cover.as_deref(),
                                204.0,
                                px(12.0),
                                Ask::Shown,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child(kind_label),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(36.0))
                                            .line_height(px(40.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_WHITE))
                                            .child(alb.title.clone()),
                                    )
                                    // Аватар исполнителя 24×24 + индивидуально кликабельные артисты + год и длительность
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(6.0))
                                            .when(alb.artist_cover.is_some(), |d| {
                                                d.child(cover_box(
                                                    app,
                                                    alb.artist_cover.as_deref(),
                                                    24.0,
                                                    px(12.0),
                                                    Ask::Page,
                                                ))
                                            })
                                            .children(alb.artist_list.iter().enumerate().map(
                                                |(ai, art)| {
                                                    let aid = art.id.clone();
                                                    let name = art.name.clone();
                                                    let comma =
                                                        if ai + 1 < artist_count { "," } else { "" };
                                                    div()
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .child(
                                                            div()
                                                                .id(("alb-art-link", ai))
                                                                .text_size(px(14.0))
                                                                .font_weight(
                                                                    gpui::FontWeight::SEMIBOLD,
                                                                )
                                                                .text_color(c(theme::TEXT_WHITE))
                                                                .hover(|s| {
                                                                    s.text_color(c(theme::YELLOW))
                                                                })
                                                                .cursor_pointer()
                                                                .on_click(cx.listener(
                                                                    move |this, _, _, cx| {
                                                                        this.navigate(
                                                                            Page::Artist {
                                                                                id: aid.clone(),
                                                                            },
                                                                        );
                                                                        cx.notify();
                                                                    },
                                                                ))
                                                                .child(name),
                                                        )
                                                        .when(!comma.is_empty(), |d2| {
                                                            d2.child(
                                                                div()
                                                                    .text_size(px(14.0))
                                                                    .text_color(c(
                                                                        theme::TEXT_SECONDARY,
                                                                    ))
                                                                    .child(comma),
                                                            )
                                                        })
                                                },
                                            ))
                                            .when(alb.artist_list.is_empty(), |d| {
                                                d.child(
                                                    div()
                                                        .text_size(px(14.0))
                                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                                        .text_color(c(theme::TEXT_WHITE))
                                                        .child(alb.artists.clone()),
                                                )
                                            })
                                            .child(
                                                div()
                                                    .text_size(px(13.5))
                                                    .text_color(c(theme::TEXT_SECONDARY))
                                                    .child(format!("· {}", extra_meta.join(" · "))),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .pt(px(8.0))
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(12.0))
                                            .child(entity_play_btn(
                                                "alb-play-all",
                                                is_this_playing,
                                                cx.listener(move |this, _, _, cx| {
                                                    if is_this_playing {
                                                        this.player.send(Cmd::PlayPause);
                                                    } else {
                                                        this.play_tracks(
                                                            ListKind::Album,
                                                            alb_id.clone(),
                                                            alb_title.clone(),
                                                            tracks_play.clone(),
                                                            0,
                                                        );
                                                    }
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "alb-like-btn",
                                                if is_liked { "liked_xs" } else { "like_xs" },
                                                is_liked,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.toggle_like_entity(&t_like);
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "alb-share-btn",
                                                "share_xxs",
                                                false,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.copy_entity_link(&t_share, cx);
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "alb-more-btn",
                                                "more_xs",
                                                false,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.entity_menu = Some(
                                                        crate::app::EntityMenuTarget {
                                                            title: title_more.clone(),
                                                            subtitle: sub_more.clone(),
                                                            cover: cov_more.clone(),
                                                            target: t_more.clone(),
                                                            round: false,
                                                        },
                                                    );
                                                    cx.notify();
                                                }),
                                            )),
                                    ),
                            ),
                    ),
            )
            // Таблица треков альбома (`TrackAlbum`: нумерация `1, 2, 3...` без дублирования обложки)
            .child({
                let shared = std::sync::Arc::new(tracks.clone());
                div()
                    .w_full()
                    .px(px(24.0))
                    .pb(px(32.0))
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(shared.iter().enumerate().map(|(i, t)| {
                        track_row_numbered(
                            app,
                            "alb-row",
                            i,
                            i + 1,
                            t,
                            ListKind::Album,
                            alb_id_rows.clone(),
                            alb_title_rows.clone(),
                            shared.clone(),
                            cx,
                        )
                    }))
                    .when(!alb.label.is_empty(), |d| {
                        let copy_line = match alb.year {
                            Some(y) => format!("© {y} {}", alb.label),
                            None => format!("© {}", alb.label),
                        };
                        d.child(
                            div()
                                .pt(px(20.0))
                                .px(px(8.0))
                                .text_size(px(12.5))
                                .text_color(c(theme::TEXT_MUTED))
                                .child(copy_line),
                        )
                    })
            })
        })
}

pub fn render_artist(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    div()
        .id("artist-scroll")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .flex()
        .flex_col()
        .when(app.active_artist_loading && app.active_artist.is_none(), |el| {
            el.child(
                div()
                    .px(px(24.0))
                    .py(px(22.0))
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(back_circle_btn("artist-back-loading", cx))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка страницы исполнителя..."),
                    ),
            )
        })
        .when_some(app.active_artist.as_ref(), |el, art| {
            let pop = art.popular.clone();
            let pop_play = pop.clone();
            let art_id = art.id.clone();
            let art_target = format!("artist:{}", art.id);
            let art_name = art.name.clone();
            let art_target_trl = art_target.clone();
            let art_name_trl = art_name.clone();
            let art_id_rows = art_id.clone();
            let art_name_rows = art_name.clone();
            let t_like = art_target.clone();
            let t_pin = art_target.clone();
            let t_more = art_target.clone();
            let title_more = art.name.clone();
            let cov_more = art.cover.clone();
            let is_liked = app.liked_entities.contains(&art_target);
            let is_pinned = app.is_target_pinned(&art_target);
            let is_this_playing = app.state.playing
                && matches!(
                    &app.state.source,
                    Source::List {
                        kind: ListKind::Artist,
                        id,
                        ..
                    } if id == &art_id
                );

            let tint = art
                .color
                .map(rgb_to_u32)
                .unwrap_or_else(|| sample_cover_tint(app, art.cover.as_deref(), 400));

            let compact_hdr = app.viewport_width < 1060.0;
            let show_all_pop = app.artist_show_all_popular;
            let visible_pop_len = if show_all_pop {
                pop.len()
            } else {
                pop.len().min(5)
            };

            let main_albums = if !art.studio.is_empty() {
                &art.studio
            } else {
                &art.albums
            };
            let extra_releases = if !art.compilations.is_empty() {
                &art.compilations
            } else if !art.studio.is_empty() && !art.albums.is_empty() {
                &art.albums
            } else {
                &[][..]
            };

            el.child(
                div()
                    .w_full()
                    .px(px(24.0))
                    .pt(px(20.0))
                    .pb(px(24.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(ca(tint, 0x48), 0.0),
                        linear_color_stop(c(theme::BG_CONTENT), 1.0),
                    ))
                    .flex()
                    .flex_col()
                    .gap(px(20.0))
                    .child(nav_history_arrows(app, "artist-nav", cx))
                    .child(
                        div()
                            .flex()
                            .when(compact_hdr, |d| d.flex_col().items_start().gap(px(18.0)))
                            .when(!compact_hdr, |d| d.flex_row().items_end().gap(px(24.0)))
                            .child(cover_box(
                                app,
                                art.cover.as_deref(),
                                204.0,
                                px(102.0),
                                Ask::Shown,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child("Исполнитель"),
                                    )
                                    .child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(42.0))
                                            .line_height(px(46.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_WHITE))
                                            .child(art.name.clone()),
                                    )
                                    // Пилюля «7 567 560 слушателей в месяц» 1-в-1 с оригиналом 5.84.1!
                                    .when_some(art.listeners, |d, l| {
                                        d.child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .child(
                                                    div()
                                                        .h(px(28.0))
                                                        .px(px(12.0))
                                                        .rounded(theme::radius_pill())
                                                        .bg(ca(0xffffff, 0x0e))
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .gap(px(6.0))
                                                        .child(icon(
                                                            "artist_xxs",
                                                            14.0,
                                                            c(theme::TEXT_PRIMARY),
                                                        ))
                                                        .child(
                                                            div()
                                                                .text_size(px(13.0))
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(c(theme::TEXT_PRIMARY))
                                                                .child(format!(
                                                                    "{} слушателей в месяц",
                                                                    group_digits(l)
                                                                )),
                                                        ),
                                                ),
                                        )
                                    })
                                    // Точный ряд из 5 кнопок 5.84.1: [Слушать] [Трейлер] [♡] [Pin] [...]
                                    .child(
                                        div()
                                            .pt(px(10.0))
                                            .flex()
                                            .flex_row()
                                            .flex_wrap()
                                            .items_center()
                                            .gap(px(10.0))
                                            .child(entity_play_btn(
                                                "art-play-pop",
                                                is_this_playing,
                                                cx.listener(move |this, _, _, cx| {
                                                    if is_this_playing {
                                                        this.player.send(Cmd::PlayPause);
                                                    } else {
                                                        this.play_tracks(
                                                            ListKind::Artist,
                                                            art_id.clone(),
                                                            art_name.clone(),
                                                            pop_play.clone(),
                                                            0,
                                                        );
                                                    }
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_icon_pill_btn(
                                                "art-trailer-btn",
                                                "trailer_xxs",
                                                "Трейлер",
                                                cx.listener(move |this, _, _, cx| {
                                                    this.start_entity_trailer(
                                                        &art_target_trl,
                                                        &art_name_trl,
                                                    );
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "art-like-btn",
                                                if is_liked { "liked_xs" } else { "like_xs" },
                                                is_liked,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.toggle_like_entity(&t_like);
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "art-pin-btn",
                                                if is_pinned {
                                                    "pin_filled_xs"
                                                } else {
                                                    "pin_xs"
                                                },
                                                is_pinned,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.toggle_pin_target(&t_pin);
                                                    cx.notify();
                                                }),
                                            ))
                                            .child(entity_circle_btn(
                                                "art-more-btn",
                                                "more_xs",
                                                false,
                                                cx.listener(move |this, _, _, cx| {
                                                    this.entity_menu = Some(
                                                        crate::app::EntityMenuTarget {
                                                            title: title_more.clone(),
                                                            subtitle: "Исполнитель".into(),
                                                            cover: cov_more.clone(),
                                                            target: t_more.clone(),
                                                            round: true,
                                                        },
                                                    );
                                                    cx.notify();
                                                }),
                                            )),
                                    ),
                            ),
                    ),
            )
            // Секции страницы исполнителя
            .child(
                div()
                    .w_full()
                    .px(px(24.0))
                    .pb(px(36.0))
                    .flex()
                    .flex_col()
                    .gap(px(28.0))
                    // «Новый релиз» — вертикальная квадратная карточка 204×204 1-в-1 с 5.84.1!
                    .when_some(art.release.as_ref(), |d, rel| {
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(14.0))
                                .child(
                                    div()
                                        .font_family(theme::FONT_HEADLINE)
                                        .text_size(px(theme::TEXT_HEADLINE_M))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .child("Новый релиз"),
                                )
                                .child(card_tile(app, "art-new-rel", 0, rel, cx)),
                        )
                    })
                    // Популярные треки (5 по умолчанию + «Показать всё» 1-в-1 с 5.84.1)
                    .when(!pop.is_empty(), |d| {
                        d.child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(section_header("Популярные треки", None))
                                .child({
                                    let shared = std::sync::Arc::new(pop.clone());
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .children(
                                            shared.iter().take(visible_pop_len).enumerate().map(
                                                |(i, t)| {
                                                    track_row(
                                                        app,
                                                        "art-pop",
                                                        i,
                                                        t,
                                                        ListKind::Artist,
                                                        art_id_rows.clone(),
                                                        art_name_rows.clone(),
                                                        shared.clone(),
                                                        cx,
                                                    )
                                                },
                                            ),
                                        )
                                })
                                .when(pop.len() > 5, |el| {
                                    el.child(
                                        div().pt(px(8.0)).child(search_filter_pill(
                                            "art-pop-toggle",
                                            if show_all_pop {
                                                "Свернуть"
                                            } else {
                                                "Показать всё"
                                            },
                                            false,
                                            cx.listener(|this, _, _, cx| {
                                                this.artist_show_all_popular =
                                                    !this.artist_show_all_popular;
                                                cx.notify();
                                            }),
                                        )),
                                    )
                                }),
                        )
                    })
                    // Блок «Знакомое вам >» 1-в-1 с media_1798533886912_29e80880.png!
                    .when(art.familiar_tracks > 0 || art.familiar_albums > 0, |d| {
                        let fam_art_id = art.id.clone();
                        let fam_art_name = art.name.clone();
                        let fam_sub = match (art.familiar_tracks, art.familiar_albums) {
                            (t, 0) => plural_ru(t as usize, "трек", "трека", "треков"),
                            (0, a) => plural_ru(a as usize, "альбом", "альбома", "альбомов"),
                            (t, a) => format!(
                                "{} · {}",
                                plural_ru(t as usize, "трек", "трека", "треков"),
                                plural_ru(a as usize, "альбом", "альбома", "альбомов")
                            ),
                        };
                        d.child(
                            div()
                                .id("art-familiar-block")
                                .max_w(px(360.0))
                                .p(px(6.0))
                                .rounded(px(14.0))
                                .hover(|s| s.bg(ca(0xffffff, 0x0a)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(14.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.navigate(Page::ArtistFamiliar {
                                        id: fam_art_id.clone(),
                                        name: fam_art_name.clone(),
                                    });
                                    cx.notify();
                                }))
                                // Значок «Знакомое вам» 68×68 (тёмно-розовый квадрат со слоёными карточками 1-в-1!)
                                .child(
                                    div()
                                        .relative()
                                        .size(px(68.0))
                                        .rounded(px(10.0))
                                        .bg(c(0x2c1f22))
                                        .flex_none()
                                        .overflow_hidden()
                                        .child(
                                            div()
                                                .absolute()
                                                .top(px(8.0))
                                                .left(px(8.0))
                                                .size(px(36.0))
                                                .rounded(px(7.0))
                                                .bg(ca(0xf5a3a9, 0xd8)),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .top(px(15.0))
                                                .left(px(17.0))
                                                .size(px(36.0))
                                                .rounded(px(7.0))
                                                .bg(ca(0xf2938c, 0xc8))
                                                .border_1()
                                                .border_color(ca(0xffffff, 0x30)),
                                        )
                                        .child(
                                            div()
                                                .absolute()
                                                .top(px(22.0))
                                                .left(px(26.0))
                                                .size(px(36.0))
                                                .rounded(px(7.0))
                                                .bg(c(0xea857c))
                                                .border_1()
                                                .border_color(ca(0xffffff, 0x26)),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(3.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .child(
                                                    div()
                                                        .font_family(theme::FONT_HEADLINE)
                                                        .text_size(px(20.0))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(c(theme::TEXT_WHITE))
                                                        .child("Знакомое вам"),
                                                )
                                                .child(icon(
                                                    "arrowRight_xxs",
                                                    16.0,
                                                    c(theme::TEXT_SECONDARY),
                                                )),
                                        )
                                        .child(
                                            div()
                                                .text_size(px(13.5))
                                                .text_color(c(theme::TEXT_SECONDARY))
                                                .child(fam_sub),
                                        ),
                                ),
                        )
                    })
                    // Полка «Популярные альбомы» со стрелками `<` `>`
                    .when(!main_albums.is_empty(), |d| {
                        let key = format!("art-albums-{}", art.id);
                        let key_h = key.clone();
                        let items: Vec<AnyElement> = main_albums
                            .iter()
                            .take(20)
                            .enumerate()
                            .map(|(i, c)| card_tile(app, "art-alb", i, c, cx))
                            .collect();
                        d.child(
                            div()
                                .id(SharedString::from(format!("sec-{key}")))
                                .flex()
                                .flex_col()
                                .on_hover(cx.listener(move |this, hovered, _, cx| {
                                    if *hovered {
                                        this.hovered_shelf = Some(key_h.clone());
                                    } else if this.hovered_shelf.as_deref() == Some(key_h.as_str())
                                    {
                                        this.hovered_shelf = None;
                                    }
                                    cx.notify();
                                }))
                                .child(section_header_with_arrows(
                                    app,
                                    "Популярные альбомы",
                                    true,
                                    Some(key.clone()),
                                    cx,
                                ))
                                .child(shelf(app, &key, items)),
                        )
                    })
                    // Полка «Синглы и сборники»
                    .when(!extra_releases.is_empty(), |d| {
                        let key = format!("art-comp-{}", art.id);
                        let key_h = key.clone();
                        let items: Vec<AnyElement> = extra_releases
                            .iter()
                            .take(20)
                            .enumerate()
                            .map(|(i, c)| card_tile(app, "art-cmp", i, c, cx))
                            .collect();
                        d.child(
                            div()
                                .id(SharedString::from(format!("sec-{key}")))
                                .flex()
                                .flex_col()
                                .on_hover(cx.listener(move |this, hovered, _, cx| {
                                    if *hovered {
                                        this.hovered_shelf = Some(key_h.clone());
                                    } else if this.hovered_shelf.as_deref() == Some(key_h.as_str())
                                    {
                                        this.hovered_shelf = None;
                                    }
                                    cx.notify();
                                }))
                                .child(section_header_with_arrows(
                                    app,
                                    "Синглы и сборники",
                                    false,
                                    Some(key.clone()),
                                    cx,
                                ))
                                .child(shelf(app, &key, items)),
                        )
                    })
                    // Полка «Плейлисты»
                    .when(!art.playlists.is_empty(), |d| {
                        let key = format!("art-pls-{}", art.id);
                        let key_h = key.clone();
                        let items: Vec<AnyElement> = art
                            .playlists
                            .iter()
                            .take(16)
                            .enumerate()
                            .map(|(i, c)| card_tile(app, "art-pl", i, c, cx))
                            .collect();
                        d.child(
                            div()
                                .id(SharedString::from(format!("sec-{key}")))
                                .flex()
                                .flex_col()
                                .on_hover(cx.listener(move |this, hovered, _, cx| {
                                    if *hovered {
                                        this.hovered_shelf = Some(key_h.clone());
                                    } else if this.hovered_shelf.as_deref() == Some(key_h.as_str())
                                    {
                                        this.hovered_shelf = None;
                                    }
                                    cx.notify();
                                }))
                                .child(section_header_with_arrows(
                                    app,
                                    "Плейлисты",
                                    false,
                                    Some(key.clone()),
                                    cx,
                                ))
                                .child(shelf(app, &key, items)),
                        )
                    })
                    // Полка «Похожие исполнители»
                    .when(!art.similar.is_empty(), |d| {
                        let key = format!("art-sim-{}", art.id);
                        let key_h = key.clone();
                        let items: Vec<AnyElement> = art
                            .similar
                            .iter()
                            .take(16)
                            .enumerate()
                            .map(|(i, c)| card_tile(app, "art-sim", i, c, cx))
                            .collect();
                        d.child(
                            div()
                                .id(SharedString::from(format!("sec-{key}")))
                                .flex()
                                .flex_col()
                                .on_hover(cx.listener(move |this, hovered, _, cx| {
                                    if *hovered {
                                        this.hovered_shelf = Some(key_h.clone());
                                    } else if this.hovered_shelf.as_deref() == Some(key_h.as_str())
                                    {
                                        this.hovered_shelf = None;
                                    }
                                    cx.notify();
                                }))
                                .child(section_header_with_arrows(
                                    app,
                                    "Похожие исполнители",
                                    false,
                                    Some(key.clone()),
                                    cx,
                                ))
                                .child(shelf(app, &key, items)),
                        )
                    }),
            )
        })
}

/// Страница «Знакомое вам» у исполнителя 1-в-1 с оригиналом (`/artists/{id}/familiar-you`):
/// чистая шапка `< Знакомое вам` + две вкладки («У вас в Коллекции» / «Слушали в Моей волне») + список треков.
pub fn render_artist_familiar(
    app: &YandexMusicApp,
    artist_id: &str,
    artist_name: &str,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let tab = app.familiar_tab.min(1);
    let tracks_vec = if tab == 0 {
        app.familiar_collection_tracks.clone()
    } else {
        app.familiar_wave_tracks.clone()
    };
    let total = tracks_vec.len();
    let shared = std::sync::Arc::new(tracks_vec);
    let list_id = if tab == 0 {
        format!("familiar:{artist_id}:collection")
    } else {
        format!("familiar:{artist_id}:wave")
    };
    let list_title = if tab == 0 {
        format!("{artist_name} · У вас в Коллекции")
    } else {
        format!("{artist_name} · Слушали в Моей волне")
    };
    let art_id_retry = artist_id.to_string();

    div()
        .id("familiar-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .px(px(24.0))
        .py(px(22.0))
        .flex()
        .flex_col()
        .gap(px(18.0))
        // Шапка 1-в-1: `<` + крупный заголовок `Знакомое вам`
        .child(subpage_header("familiar-back-btn", "Знакомое вам", cx))
        // Две пилюли-вкладки: «У вас в Коллекции» | «Слушали в Моей волне»
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(pill_tab(
                    "fam-tab-collection",
                    "У вас в Коллекции",
                    tab == 0,
                    cx.listener(|this, _, _, cx| {
                        this.familiar_tab = 0;
                        cx.notify();
                    }),
                ))
                .child(pill_tab(
                    "fam-tab-wave",
                    "Слушали в Моей волне",
                    tab == 1,
                    cx.listener(|this, _, _, cx| {
                        this.familiar_tab = 1;
                        cx.notify();
                    }),
                )),
        )
        // Список треков выбранной вкладки / скелетон / пустое состояние
        .when(app.familiar_loading, |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .children((0..8).map(|_| {
                        div()
                            .h(px(56.0))
                            .w_full()
                            .rounded(theme::radius_m())
                            .bg(c(0x1f1f1f))
                    })),
            )
        })
        .when(!app.familiar_loading && total == 0, |el| {
            el.child(
                div()
                    .py(px(36.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child(
                                app.familiar_error
                                    .as_ref()
                                    .map(|e| format!("Не удалось загрузить: {e}"))
                                    .unwrap_or_else(|| {
                                        if tab == 0 {
                                            "В вашей коллекции нет треков этого исполнителя"
                                                .to_string()
                                        } else {
                                            "В Моей волне вы ещё не слушали этого исполнителя"
                                                .to_string()
                                        }
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .id("familiar-retry-btn")
                            .px(px(18.0))
                            .py(px(9.0))
                            .rounded(theme::radius_pill())
                            .bg(ca(0xffffff, 0x12))
                            .hover(|s| s.bg(ca(0xffffff, 0x20)))
                            .cursor_pointer()
                            .text_size(px(13.5))
                            .text_color(c(theme::TEXT_WHITE))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.familiar_artist_id.clear();
                                this.load_artist_familiar(art_id_retry.clone());
                                cx.notify();
                            }))
                            .child("Обновить"),
                    ),
            )
        })
        .when(!app.familiar_loading && total > 0, |el| {
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .children(shared.iter().enumerate().map(|(i, t)| {
                        track_row_with_id(
                            app,
                            "fam-row",
                            tab * 10_000 + i,
                            i,
                            t,
                            ListKind::Tracks,
                            list_id.clone(),
                            list_title.clone(),
                            shared.clone(),
                            cx,
                        )
                    })),
            )
        })
}

pub fn render_history(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let active_tab = app.history_day_tab;

    div()
        .id("history-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .px(px(24.0))
        .py(px(22.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
        // Шапка `MusicHistoryPage_header`: Назад + «История» + вкладки по дням
        .child(subpage_header("history-back-btn", "История", cx))
        .when(app.history_days.len() > 1, |el| {
            el.child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.0))
                    .child(search_filter_pill(
                        "hist-tab-all",
                        "Все дни",
                        active_tab == 0,
                        cx.listener(|this, _, _, cx| {
                            this.history_day_tab = 0;
                            cx.notify();
                        }),
                    ))
                    .children(app.history_days.iter().take(7).enumerate().map(|(di, day)| {
                        let tab_idx = di + 1;
                        let lbl = format_history_date_ru(&day.date);
                        pill_tab(
                            ("hist-day-tab", di),
                            lbl,
                            active_tab == tab_idx,
                            cx.listener(move |this, _, _, cx| {
                                this.history_day_tab = tab_idx;
                                cx.notify();
                            }),
                        )
                    })),
            )
        })
        .when(app.history_loading && app.history_days.is_empty(), |el| {
            el.child(
                div()
                    .text_size(px(14.0))
                    .text_color(c(theme::TEXT_SECONDARY))
                    .child("Загрузка истории..."),
            )
        })
        // Блоки по дням и контекстным группам (`MusicHistoryBlock_vibeHeader` 70px + 58px обложка)
        .children(
            app.history_days
                .iter()
                .enumerate()
                .filter(|(di, _)| active_tab == 0 || active_tab == di + 1)
                .map(|(di, day)| {
                    let day_label = format_history_date_ru(&day.date);
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(16.0))
                        .child(
                            div()
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(20.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(theme::TEXT_WHITE))
                                .child(day_label),
                        )
                        .children(day.groups.iter().enumerate().map(|(gi, grp)| {
                            let grp_tracks = grp.tracks.clone();
                            let grp_tracks_play = grp_tracks.clone();
                            let grp_target = grp.target.clone();
                            let grp_title = if grp.title.is_empty() {
                                "Прослушанное".to_string()
                            } else {
                                grp.title.clone()
                            };
                            let grp_title_play = grp_title.clone();
                            let grp_title_rows = grp_title.clone();
                            let grp_id = format!("history:{di}:{gi}");
                            let is_wave = grp.kind == HistoryKind::Wave;
                            let is_artist = grp.kind == HistoryKind::Artist;
                            let wave_bg = grp.bg.map(rgb_to_u32).unwrap_or(0x4c2a85);

                            div()
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                // Заголовок контекста (`MusicHistoryBlock_vibeHeader`: 70px, обложка 58×58)
                                .child(
                                    div()
                                        .id(("hist-grp-hdr", di * 100 + gi))
                                        .h(px(70.0))
                                        .px(px(8.0))
                                        .rounded(px(10.0))
                                        .hover(|s| s.bg(ca(0xffffff, 0x0a)))
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(14.0))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if !grp_target.is_empty() {
                                                this.open_target(&grp_target);
                                                cx.notify();
                                            }
                                        }))
                                        .child(if is_wave && grp.cover.is_none() {
                                            div()
                                                .size(px(58.0))
                                                .rounded(px(10.0))
                                                .bg(linear_gradient(
                                                    135.0,
                                                    linear_color_stop(c(wave_bg), 0.0),
                                                    linear_color_stop(c(0x1f1f26), 1.0),
                                                ))
                                                .flex_none()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(icon(
                                                    "vibe_xxs",
                                                    26.0,
                                                    c(theme::TEXT_WHITE),
                                                ))
                                                .into_any_element()
                                        } else {
                                            cover_box(
                                                app,
                                                grp.cover.as_deref(),
                                                58.0,
                                                if is_artist { px(29.0) } else { px(8.0) },
                                                Ask::Shown,
                                            )
                                        })
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .flex()
                                                .flex_col()
                                                .gap(px(3.0))
                                                .child(
                                                    div()
                                                        .text_size(px(16.0))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(c(theme::TEXT_WHITE))
                                                        .truncate()
                                                        .child(grp_title),
                                                )
                                                .when(!grp.subtitle.is_empty(), |d| {
                                                    d.child(
                                                        div()
                                                            .text_size(px(13.0))
                                                            .text_color(c(theme::TEXT_SECONDARY))
                                                            .truncate()
                                                            .child(grp.subtitle.clone()),
                                                    )
                                                }),
                                        )
                                        .when(!grp_tracks.is_empty(), |d| {
                                            let gid_p = grp_id.clone();
                                            d.child(
                                                div()
                                                    .id(("hist-grp-play", di * 100 + gi))
                                                    .size(px(36.0))
                                                    .rounded(px(18.0))
                                                    .bg(ca(0xffffff, 0x10))
                                                    .hover(|s| s.bg(c(theme::YELLOW)))
                                                    .flex_none()
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .pl(px(2.0))
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.play_tracks(
                                                                ListKind::Tracks,
                                                                gid_p.clone(),
                                                                grp_title_play.clone(),
                                                                grp_tracks_play.clone(),
                                                                0,
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child(icon(
                                                        "play_xxs",
                                                        14.0,
                                                        c(theme::TEXT_WHITE),
                                                    )),
                                            )
                                        }),
                                )
                                // Треки внутри этой контекстной группы
                                .child({
                                    let shared = std::sync::Arc::new(grp_tracks);
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .children(shared.iter().take(40).enumerate().map(
                                            |(i, t)| {
                                                track_row_with_id(
                                                    app,
                                                    "hist-row",
                                                    di * 10_000 + gi * 100 + i,
                                                    i,
                                                    t,
                                                    ListKind::Tracks,
                                                    grp_id.clone(),
                                                    grp_title_rows.clone(),
                                                    shared.clone(),
                                                    cx,
                                                )
                                            },
                                        ))
                                })
                        }))
                }),
        )
}

/// Вкладка поиска 5.84.1 (`media_1798484492423_36c396db.jpg` слева):
/// без жёлтой обводки; активная — мягкая заливка `rgba(255,255,255,0.08)` + белый текст,
/// неактивная — прозрачный фон + серый текст.
fn search_filter_pill(
    id: &'static str,
    label: &'static str,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .h(px(34.0))
        .px(px(14.0))
        .rounded(theme::radius_pill())
        .bg(if active {
            ca(0xffffff, 0x14)
        } else {
            ca(0x000000, 0x00)
        })
        .hover(move |s| {
            if active {
                s.bg(ca(0xffffff, 0x1a))
            } else {
                s.bg(ca(0xffffff, 0x0a)).text_color(c(theme::TEXT_PRIMARY))
            }
        })
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(theme::TEXT_LABEL_M))
        .font_weight(if active {
            gpui::FontWeight::BOLD
        } else {
            gpui::FontWeight::MEDIUM
        })
        .text_color(if active {
            c(theme::TEXT_WHITE)
        } else {
            c(theme::TEXT_SECONDARY)
        })
        .on_click(on_click)
        .child(label)
        .into_any_element()
}

