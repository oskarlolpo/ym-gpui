//! Левая навигационная панель 5.84.1 (1-в-1 масштаб: 76px rail, логотип 40px, иконки 27px,
//! закреплённые обложки 48×48, реальный аватар пользователя с кольцом Плюса внизу).

use crate::app::{InputFocus, Page, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::{cover_box, icon};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, linear_color_stop, linear_gradient, px,
};
use yamusic_core::data::images::Ask;

pub fn render_sidebar(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let collapsed = app.sidebar_collapsed;
    let width = app.anim_sidebar_w;

    div()
        .w(px(width))
        .h_full()
        .flex_none()
        .flex()
        .flex_col()
        .justify_between()
        .pt(px(2.0))
        .pb(px(10.0))
        .px(px(6.0))
        .bg(c(theme::BG_BASIC))
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .when(!collapsed, |el| el.items_stretch())
                .gap(px(4.0))
                .min_h_0()
                .flex_1()
                .overflow_hidden()
                // Красная звезда Яндекс Музыки (`40×40px` — 1-в-1 с media_1798530938164)
                .child(
                    div()
                        .id("brand-logo")
                        .flex_none()
                        .h(px(44.0))
                        .mt(px(4.0))
                        .mb(px(14.0))
                        .px(px(6.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .when(!collapsed, |el| el.justify_between())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if this.page == Page::Home {
                                this.sidebar_collapsed = !this.sidebar_collapsed;
                                this.config.navbar_collapsed = this.sidebar_collapsed;
                                this.config.save();
                            } else {
                                this.navigate(Page::Home);
                            }
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .child(icon(
                                    "musicLogo",
                                    40.0,
                                    if app.mod_settings.disable_per_track_colors {
                                        c(theme::LOGO_RED)
                                    } else {
                                        let rgb = app.state.track.as_ref().and_then(|t| {
                                            t.color.or_else(|| {
                                                let cov = t.cover_url(200)?;
                                                let hex = crate::ui::sample_cover_tint(
                                                    app,
                                                    Some(cov.as_str()),
                                                    200,
                                                );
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
                                        theme::logo_tint(rgb)
                                    },
                                ))
                                .when(!collapsed, |el| {
                                    el.child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(18.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_PRIMARY))
                                            .child("Музыка"),
                                    )
                                }),
                        ),
                )
                .child(nav_item(
                    "nav-search",
                    "Поиск",
                    if app.page == Page::Search {
                        "search_selected_m"
                    } else {
                        "search_m"
                    },
                    app.page == Page::Search,
                    collapsed,
                    98.0,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.navigate(Page::Search);
                        this.input_focus = InputFocus::Search;
                        cx.notify();
                    }),
                ))
                .child(nav_item(
                    "nav-home",
                    "Главная",
                    if app.page == Page::Home {
                        "home_selected_m"
                    } else {
                        "home_m"
                    },
                    app.page == Page::Home,
                    collapsed,
                    146.0,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.navigate(Page::Home);
                        cx.notify();
                    }),
                ))
                .child(nav_item(
                    "nav-concerts",
                    "Концерты",
                    if app.page == Page::Concerts {
                        "ticket_selected_m"
                    } else {
                        "ticket_m"
                    },
                    app.page == Page::Concerts,
                    collapsed,
                    194.0,
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.navigate(Page::Concerts);
                        cx.notify();
                    }),
                ))
                .when(!app.config.hide_nav_nonmusic, |el| {
                    el.child(nav_item(
                        "nav-nonmusic",
                        "Книги и подкасты",
                        if app.page == Page::NonMusic {
                            "non_music_selected_m"
                        } else {
                            "non_music_m"
                        },
                        app.page == Page::NonMusic,
                        collapsed,
                        242.0,
                        cx,
                        cx.listener(|this, _, _, cx| {
                            this.navigate(Page::NonMusic);
                            cx.notify();
                        }),
                    ))
                })
                .child(nav_item(
                    "nav-collection",
                    "Коллекция",
                    if matches!(
                        app.page,
                        Page::Collection | Page::Likes | Page::Playlist { .. } | Page::Album { .. }
                    ) {
                        "collections_selected_m"
                    } else {
                        "collections_m"
                    },
                    matches!(app.page, Page::Collection | Page::Likes),
                    collapsed,
                    if app.config.hide_nav_nonmusic {
                        242.0
                    } else {
                        290.0
                    },
                    cx,
                    cx.listener(|this, _, _, cx| {
                        this.navigate(Page::Collection);
                        cx.notify();
                    }),
                ))
                // Закреплённые обложки `40×40` (`radius 8px`, `gap 16px`, скролл + нижний fade-градиент — 1-в-1 с media_1798530938164!)
                .when(!app.pins.is_empty(), |el| {
                    let mut bg_clear = c(theme::BG_BASIC);
                    bg_clear.a = 0.0;
                    el.child(
                        div()
                            .relative()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .mt(px(24.0))
                            .overflow_hidden()
                            .child(
                                div()
                                    .id("sidebar-pins-scroll")
                                    .flex_1()
                                    .min_h_0()
                                    .w_full()
                                    .overflow_y_scroll()
                                    .restrict_scroll_to_axis()
                                    .track_scroll(&app.pins_scroll)
                                    .child(
                                        div()
                                            .w_full()
                                            .pb(px(38.0))
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .when(!collapsed, |d| d.items_stretch())
                                            .gap(px(16.0))
                                            .children(app.pins.iter().enumerate().map(
                                                |(i, pin)| {
                                                    let target = pin.target.clone();
                                                    let radius = if pin.round {
                                                        px(20.0)
                                                    } else {
                                                        px(8.0)
                                                    };
                                                    div()
                                                        .id(("pin-item", i))
                                                        .flex_none()
                                                        .rounded(theme::radius_m())
                                                        .when(!collapsed, |d| {
                                                            d.px(px(6.0)).py(px(4.0))
                                                        })
                                                        .flex()
                                                        .flex_row()
                                                        .items_center()
                                                        .justify_center()
                                                        .when(!collapsed, |d| d.justify_start())
                                                        .gap(px(10.0))
                                                        .hover(|s| s.bg(theme::surface_hover()))
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                this.open_target(&target);
                                                                cx.notify();
                                                            },
                                                        ))
                                                        .child(cover_box(
                                                            app,
                                                            pin.cover.as_deref(),
                                                            40.0,
                                                            radius,
                                                            Ask::Never,
                                                        ))
                                                        .when(!collapsed, |d| {
                                                            d.child(
                                                                div()
                                                                    .flex_1()
                                                                    .min_w_0()
                                                                    .flex()
                                                                    .flex_col()
                                                                    .child(
                                                                        div()
                                                                            .text_size(px(13.5))
                                                                            .text_color(c(
                                                                                theme::TEXT_PRIMARY,
                                                                            ))
                                                                            .truncate()
                                                                            .child(
                                                                                pin.title.clone(),
                                                                            ),
                                                                    )
                                                                    .when(
                                                                        !pin.subtitle.is_empty(),
                                                                        |d2| {
                                                                            d2.child(
                                                                                div()
                                                                                    .text_size(px(
                                                                                        11.5,
                                                                                    ))
                                                                                    .text_color(c(
                                                                                        theme::TEXT_SECONDARY,
                                                                                    ))
                                                                                    .truncate()
                                                                                    .child(
                                                                                        pin.subtitle
                                                                                            .clone(),
                                                                                    ),
                                                                            )
                                                                        },
                                                                    ),
                                                            )
                                                        })
                                                },
                                            )),
                                    ),
                            )
                            // Нижнее плавное затухание списка пинов перед аватаркой (`--bottom-fade-height`)
                            .child(
                                div()
                                    .absolute()
                                    .bottom_0()
                                    .left_0()
                                    .right_0()
                                    .h(px(40.0))
                                    .bg(linear_gradient(
                                        180.0,
                                        linear_color_stop(bg_clear, 0.0),
                                        linear_color_stop(c(theme::BG_BASIC), 1.0),
                                    )),
                            ),
                    )
                }),
        )
        // Низ: аватар `42×42` в градиентном `2px` кольце Яндекс Плюса с `2px` тёмным зазором (1-в-1 с media_1798530938164!)
        .child({
            let plus_ring_bg = linear_gradient(
                135.0,
                linear_color_stop(c(0xff5c4d), 0.0),
                linear_color_stop(c(0x3f68f9), 1.0),
            );
            div()
                .flex_none()
                .pt(px(8.0))
                .flex()
                .flex_col()
                .items_center()
                .when(!collapsed, |el| el.items_stretch())
                .child(
                    div()
                        .id("nav-profile")
                        .p(px(2.0))
                        .rounded(px(99.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_center()
                        .when(!collapsed, |d| d.justify_start().px(px(8.0)))
                        .gap(px(10.0))
                        .hover(|s| s.bg(theme::surface_hover()))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.eq_modal_open = false;
                            this.track_menu_open = false;
                            this.volume_popover_open = false;
                            this.account_menu_open = !this.account_menu_open;
                            cx.notify();
                        }))
                        .child(
                            div()
                                .size(px(42.0))
                                .rounded(px(21.0))
                                .p(px(2.0))
                                .when(app.state.has_plus, |el| el.bg(plus_ring_bg))
                                .when(!app.state.has_plus, |el| el.bg(ca(0xffffff, 0x24)))
                                .flex()
                                .items_center()
                                .justify_center()
                                .flex_none()
                                .child(
                                    div()
                                        .size(px(38.0))
                                        .rounded(px(19.0))
                                        .p(px(2.0))
                                        .bg(c(theme::BG_BASIC))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(if let Some(av) = app.user_avatar.as_deref() {
                                            cover_box(app, Some(av), 34.0, px(17.0), Ask::Never)
                                        } else {
                                            div()
                                                .size(px(34.0))
                                                .rounded(px(17.0))
                                                .bg(c(0x1f1f24))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_size(px(13.0))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(c(theme::TEXT_WHITE))
                                                .child(
                                                    app.state
                                                        .login
                                                        .chars()
                                                        .next()
                                                        .map(|ch| ch.to_uppercase().to_string())
                                                        .unwrap_or_else(|| "Я".into()),
                                                )
                                                .into_any_element()
                                        }),
                                ),
                        )
                        .when(!collapsed, |d| {
                            d.child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(c(theme::TEXT_PRIMARY))
                                            .truncate()
                                            .child(if app.state.login.is_empty() {
                                                "Профиль".to_string()
                                            } else {
                                                app.state.login.clone()
                                            }),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(11.5))
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child("Настройки и ОЗУ"),
                                    ),
                            )
                        }),
                )
        })
}

#[allow(clippy::too_many_arguments)]
fn nav_item(
    id: &'static str,
    label: &'static str,
    icon_name: &'static str,
    active: bool,
    collapsed: bool,
    tooltip_y: f32,
    cx: &mut Context<YandexMusicApp>,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id)
        .flex_none()
        .h(px(44.0))
        .w(if collapsed { px(48.0) } else { px(196.0) })
        .px(if collapsed { px(0.0) } else { px(10.0) })
        .rounded(theme::radius_m())
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .when(!collapsed, |el| el.justify_start())
        .gap(px(12.0))
        .hover(|s| s.bg(theme::surface_hover()))
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered && this.sidebar_collapsed {
                this.sidebar_tooltip = Some((label, tooltip_y));
                cx.notify();
            } else if this.sidebar_tooltip.is_some_and(|(l, _)| l == label) {
                this.sidebar_tooltip = None;
                cx.notify();
            }
        }))
        .cursor_pointer()
        .on_click(on_click)
        .child(icon(
            icon_name,
            30.0,
            if active {
                c(theme::TEXT_WHITE)
            } else {
                ca(0xffffff, 0x80)
            },
        ))
        .when(!collapsed, |el| {
            el.child(
                div()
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
                    .child(label),
            )
        })
        .into_any_element()
}
