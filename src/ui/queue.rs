//! Полноэкранный плеер с очередью (`FullscreenPlayerDesktop` + `PlayQueue_root__ponhw`)
//! и компактная правая панель очереди 1-в-1 с Яндекс Музыкой 5.84.1 (`tools/spec/queue.md`,
//! скриншот `media_1798446724929_9c1a29d3.jpg` слева).

use crate::app::YandexMusicApp;
use crate::theme::{self, c, ca};
use crate::ui::{cover_box, format_ms, icon};
use gpui::prelude::FluentBuilder;
use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px,
};
use yamusic_core::data::images::Ask;
use yamusic_core::player::{Cmd, Source};

fn source_labels(source: &Source) -> (String, String) {
    match source {
        Source::Wave => ("Сейчас играет Моя волна".into(), "Моя волна".into()),
        Source::Seed { header, title, .. } => {
            let h = if header.is_empty() {
                "Сейчас играет Моя волна".into()
            } else {
                format!("Сейчас играет {header}")
            };
            let t = if title.is_empty() {
                "Моя волна".into()
            } else {
                title.clone()
            };
            (h, t)
        }
        Source::List { title, .. } => (
            "Сейчас играет".into(),
            if title.is_empty() {
                "Очередь".into()
            } else {
                title.clone()
            },
        ),
    }
}

/// Полноэкранный плеер с 2-колоночным видом очереди (`media_1798446724929_9c1a29d3.jpg` слева).
pub fn render_fullscreen_queue(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let track = app.state.track.as_ref();
    let bg = theme::fullscreen_lyrics_bg(track.and_then(|t| t.color));
    let mut bg_clear = bg;
    bg_clear.a = 0.0;
    let (eyebrow, heading) = source_labels(&app.state.source);
    let open = app.queue_fullscreen;
    let t = app.anim_queue_fs.clamp(0.0, 1.0);
    let slide_y = (1.0 - t) * 44.0;

    div()
        .id("fullscreen-queue-root")
        .absolute()
        .top(px(theme::TITLEBAR_HEIGHT + slide_y))
        .when(open, |el| el.occlude())
        .left_0()
        .right_0()
        .bottom_0()
        .opacity(t)
        .bg(bg)
        .overflow_hidden()
        .flex()
        .flex_row()
        .items_center()
        .px(px(52.0))
        .gap(px(40.0))
        .when(open, |el| {
            el.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        // ЛЕВАЯ КОЛОНКА: общий 1-в-1 постер `384×384` с hover-оверлеем и интерактивным прогрессбаром
        .child(crate::ui::drawers::render_fullscreen_poster_column(
            app, true, false, cx,
        ))
        // ПРАВАЯ КОЛОНКА (`PlayQueue_root__ponhw`): «Сейчас играет» + текущий трек + «Далее в очереди»
        .child(
            div()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .overflow_hidden()
                .child(
            div()
                .id("fs-queue-scroll")
                .size_full()
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&app.queue_scroll)
                .py(px(72.0))
                .pr(px(24.0))
                .flex()
                .flex_col()
                // Блок «Сейчас играет»
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(13.0))
                                .font_weight(gpui::FontWeight::NORMAL)
                                .text_color(ca(0xffffff, 0x8c))
                                .child(eyebrow),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .mb(px(16.0))
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(22.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(theme::TEXT_WHITE))
                                .child(heading),
                        )
                        .when_some(track, |el, cur| {
                            let playing = app.state.playing;
                            el.child(
                                div()
                                    .id("fs-queue-current")
                                    .h(px(52.0))
                                    .px(px(8.0))
                                    .py(px(6.0))
                                    .rounded(px(8.0))
                                    .hover(|s| s.bg(ca(0xffffff, 0x14)))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.player.send(Cmd::PlayPause);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .relative()
                                            .size(px(40.0))
                                            .rounded(px(6.0))
                                            .overflow_hidden()
                                            .flex_none()
                                            .child(cover_box(
                                                app,
                                                cur.cover_url(100).as_deref(),
                                                40.0,
                                                px(6.0),
                                                Ask::Never,
                                            ))
                                            .child(
                                                div()
                                                    .absolute()
                                                    .inset_0()
                                                    .bg(ca(0x000000, 0x40))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .child(
                                                        div()
                                                            .size(px(24.0))
                                                            .rounded(px(12.0))
                                                            .bg(c(theme::TEXT_WHITE))
                                                            .flex()
                                                            .items_center()
                                                            .justify_center()
                                                            .child(icon(
                                                                if playing {
                                                                    "pause_xxs"
                                                                } else {
                                                                    "play_xxs"
                                                                },
                                                                14.0,
                                                                c(0x141414),
                                                            )),
                                                    ),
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
                                                    .gap(px(5.0))
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .text_size(px(14.0))
                                                            .font_weight(gpui::FontWeight::BOLD)
                                                            .text_color(c(theme::TEXT_WHITE))
                                                            .truncate()
                                                            .child(cur.title.clone()),
                                                    )
                                                    .when(cur.explicit, |r| {
                                                        r.child(icon(
                                                            "exclamation_xxs",
                                                            14.0,
                                                            ca(0xffffff, 0x80),
                                                        ))
                                                    }),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(13.0))
                                                    .text_color(ca(0xffffff, 0x8c))
                                                    .truncate()
                                                    .child(cur.artists.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w(px(46.0))
                                            .text_right()
                                            .text_size(px(13.0))
                                            .text_color(ca(0xffffff, 0x8c))
                                            .child(format_ms(cur.duration_ms)),
                                    ),
                            )
                        }),
                )
                // Секция «Далее в очереди»
                .when(!app.state.upcoming.is_empty(), |el| {
                    el.child(
                        div()
                            .mt(px(24.0))
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .mb(px(10.0))
                                    .text_size(px(14.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(c(theme::TEXT_WHITE))
                                    .child("Далее в очереди"),
                            )
                            .children(app.state.upcoming.iter().take(50).enumerate().map(
                                |(i, t)| {
                                    div()
                                        .id(("fs-queue-up", i))
                                        .h(px(52.0))
                                        .px(px(8.0))
                                        .py(px(6.0))
                                        .rounded(px(8.0))
                                        .hover(|s| s.bg(ca(0xffffff, 0x14)))
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(12.0))
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.player.send(Cmd::Jump(i));
                                            cx.notify();
                                        }))
                                        .child(cover_box(
                                            app,
                                            t.cover_url(100).as_deref(),
                                            40.0,
                                            px(6.0),
                                            Ask::Shown,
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
                                                                .text_size(px(14.0))
                                                                .font_weight(
                                                                    gpui::FontWeight::MEDIUM,
                                                                )
                                                                .text_color(c(0xe6e6e6))
                                                                .truncate()
                                                                .child(t.title.clone()),
                                                        )
                                                        .when(t.explicit, |r| {
                                                            r.child(icon(
                                                                "exclamation_xxs",
                                                                14.0,
                                                                ca(0xffffff, 0x80),
                                                            ))
                                                        }),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .text_color(ca(0xffffff, 0x8c))
                                                        .truncate()
                                                        .child(t.artists.clone()),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .w(px(46.0))
                                                .text_right()
                                                .text_size(px(13.0))
                                                .text_color(ca(0xffffff, 0x8c))
                                                .child(format_ms(t.duration_ms)),
                                        )
                                },
                            )),
                    )
                }),
                )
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
        // Круглая кнопка свернуть (40×40px, стрелка вниз) последним слоем над маской!
        .child(
            div()
                .id("close-fullscreen-queue")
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
                    this.queue_fullscreen = false;
                    cx.notify();
                }))
                .child(icon("arrowDown_xs", 20.0, c(theme::TEXT_WHITE))),
        )
}

/// Компактное тело правой панели очереди (`RightDrawer::Queue`, ширина `360px`).
pub fn render_compact_queue_body(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    div()
        .id("drawer-queue-scroll")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .track_scroll(&app.drawer_scroll)
        .p(px(12.0))
        .flex()
        .flex_col()
        .gap(px(6.0))
        .when_some(app.state.track.as_ref(), |el, cur| {
            el.child(
                div()
                    .px(px(6.0))
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(ca(0xffffff, 0x8c))
                    .child("Сейчас играет"),
            )
            .child(
                div()
                    .h(px(52.0))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .bg(ca(0xffffff, 0x14))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(cover_box(
                        app,
                        cur.cover_url(100).as_deref(),
                        40.0,
                        px(6.0),
                        Ask::Never,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(14.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_WHITE))
                                            .truncate()
                                            .child(cur.title.clone()),
                                    )
                                    .when(cur.explicit, |r| {
                                        r.child(icon("exclamation_xxs", 14.0, ca(0xffffff, 0x80)))
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(ca(0xffffff, 0x8c))
                                    .truncate()
                                    .child(cur.artists.clone()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(ca(0xffffff, 0x8c))
                            .child(format_ms(cur.duration_ms)),
                    ),
            )
        })
        .when(!app.state.upcoming.is_empty(), |el| {
            el.child(
                div()
                    .px(px(6.0))
                    .pt(px(10.0))
                    .text_size(px(12.0))
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(ca(0xffffff, 0x8c))
                    .child("Далее в очереди"),
            )
            .children(app.state.upcoming.iter().take(40).enumerate().map(|(i, t)| {
                div()
                    .id(("queue-item", i))
                    .h(px(52.0))
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .hover(|s| s.bg(ca(0xffffff, 0x14)))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.player.send(Cmd::Jump(i));
                        cx.notify();
                    }))
                    .child(cover_box(
                        app,
                        t.cover_url(100).as_deref(),
                        40.0,
                        px(6.0),
                        Ask::Shown,
                    ))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(4.0))
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(13.5))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(c(0xe6e6e6))
                                            .truncate()
                                            .child(t.title.clone()),
                                    )
                                    .when(t.explicit, |r| {
                                        r.child(icon("exclamation_xxs", 14.0, ca(0xffffff, 0x80)))
                                    }),
                            )
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .text_color(ca(0xffffff, 0x8c))
                                    .truncate()
                                    .child(t.artists.clone()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(ca(0xffffff, 0x8c))
                            .child(format_ms(t.duration_ms)),
                    )
            }))
        })
}
