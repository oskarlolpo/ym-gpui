//! Правая плавающая карточка «О треке» (`TrackAboutModalDesktop`) 1-в-1 с Яндекс Музыкой 5.84.1
//! (`tools/spec/track_panel.md` и скриншот `media_1798446697796_84fc0c5a.jpg`).

use crate::app::{Page, RightDrawer, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::{cover_box, format_ms, icon};
use gpui::prelude::FluentBuilder;
use gpui::{
    BoxShadow, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, point, px,
};
use yamusic_core::data::images::Ask;
use yamusic_core::player::{After, Cmd, ListKind, Source};

fn plural_tracks(n: usize) -> String {
    let mod100 = n % 100;
    let mod10 = n % 10;
    let word = if (11..=14).contains(&mod100) {
        "треков"
    } else if mod10 == 1 {
        "трек"
    } else if (2..=4).contains(&mod10) {
        "трека"
    } else {
        "треков"
    };
    format!("{n} {word}")
}

pub fn render_track_panel(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let Some(trk) = app.track_info_track.clone() else {
        return div().into_any_element();
    };

    let is_this_playing = app.state.playing
        && app
            .state
            .track
            .as_ref()
            .is_some_and(|cur| cur.id == trk.id);
    let is_this_current = app
        .state
        .track
        .as_ref()
        .is_some_and(|cur| cur.id == trk.id);
    let is_liked = app.player.is_liked(&trk.id);
    let first_artist_id = trk.artist_list.first().map(|a| a.id.clone());

    let album_id = trk
        .album_id
        .clone()
        .or_else(|| app.track_info_album.as_ref().map(|(a, _)| a.id.clone()));
    let album_title = app
        .track_info_album
        .as_ref()
        .map(|(a, _)| a.title.clone())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| trk.album_title.clone());
    let album_cover = app
        .track_info_album
        .as_ref()
        .and_then(|(a, _)| a.cover.as_deref().map(|u| yamusic_core::api::pic(u, 200)))
        .or_else(|| trk.cover_url(200));
    let album_subtitle = match &app.track_info_album {
        Some((_, count)) if *count > 0 => plural_tracks(*count),
        Some((a, _)) if a.year.is_some() => a.year.unwrap().to_string(),
        _ => trk.year.map(|y| y.to_string()).unwrap_or_default(),
    };

    let trk_play = trk.clone();
    let trk_like = trk.clone();
    let trk_more = trk.clone();
    let open = app.drawer == RightDrawer::TrackInfo;
    let t = app.anim_track_panel.clamp(0.0, 1.0);
    let slide_x = (1.0 - t) * 32.0;

    div()
        .id("track-about-panel")
        .absolute()
        .top(px(40.0))
        .right(px(12.0 - slide_x))
        .bottom(px(96.0))
        .w(px(430.0))
        .opacity(t)
        .rounded(px(20.0))
        .bg(c(theme::BG_POPOVER))
        .border_1()
        .border_color(ca(0xffffff, 0x0a))
        .shadow(vec![BoxShadow {
            color: ca(0x000000, 0x66).into(),
            offset: point(px(0.0), px(8.0)),
            blur_radius: px(28.0),
            spread_radius: px(0.0),
            inset: false,
        }])
        .overflow_hidden()
        .flex()
        .flex_col()
        .when(open, |el| {
            el.occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        .child(
            div()
                .id("track-about-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .restrict_scroll_to_axis()
                .track_scroll(&app.track_info_scroll)
                .px(px(24.0))
                .py(px(20.0))
                .flex()
                .flex_col()
                // HEADER: «Трек» + explicit + круглая кнопка ×
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .text_size(px(12.0))
                                        .font_weight(gpui::FontWeight::NORMAL)
                                        .text_color(ca(0xffffff, 0x80))
                                        .child("Трек"),
                                )
                                .when(trk.explicit, |el| {
                                    el.child(icon("exclamation_xxxs", 13.0, ca(0xffffff, 0x80)))
                                }),
                        )
                        .child(
                            div()
                                .id("track-about-close")
                                .size(px(36.0))
                                .rounded(px(18.0))
                                .bg(ca(0xffffff, 0x14))
                                .hover(|s| s.bg(ca(0xffffff, 0x24)))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.drawer = RightDrawer::None;
                                    cx.notify();
                                }))
                                .child(icon("close_xs", 16.0, c(0xe6e6e6))),
                        ),
                )
                // Большое название трека (YS Music Headline 34px Black)
                .child(
                    div()
                        .mt(px(4.0))
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(34.0))
                        .line_height(px(37.0))
                        .font_weight(gpui::FontWeight::BLACK)
                        .text_color(c(theme::TEXT_WHITE))
                        .child(trk.title.clone()),
                )
                // Исполнитель (кликабельная ссылка)
                .child(
                    div()
                        .id("track-about-artist")
                        .mt(px(6.0))
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(ca(0xffffff, 0x80))
                        .when_some(first_artist_id, |el, aid| {
                            el.cursor_pointer()
                                .hover(|s| s.text_color(c(0xe6e6e6)))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.drawer = RightDrawer::None;
                                    this.navigate(Page::Artist { id: aid.clone() });
                                    cx.notify();
                                }))
                        })
                        .child(trk.artists.clone()),
                )
                // Панель действий: жёлтая пилюля «▶ Слушать» + круглое сердце + круглое `...`
                .child(
                    div()
                        .mt(px(16.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .id("track-about-play")
                                .h(px(40.0))
                                .px(px(20.0))
                                .rounded(px(100.0))
                                .bg(c(theme::YELLOW))
                                .hover(|s| s.bg(c(0xffd966)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if is_this_current {
                                        this.player.send(Cmd::PlayPause);
                                    } else {
                                        this.player.send(Cmd::PlayList {
                                            source: Source::List {
                                                kind: ListKind::Playlist,
                                                id: trk_play.id.clone(),
                                                title: trk_play.title.clone(),
                                            },
                                            tracks: vec![trk_play.clone()],
                                            start: 0,
                                            after: After::Wave(Source::Wave),
                                        });
                                    }
                                    cx.notify();
                                }))
                                .child(icon(
                                    if is_this_playing {
                                        "pause_xxs"
                                    } else {
                                        "play_xxs"
                                    },
                                    16.0,
                                    c(0x000000),
                                ))
                                .child(
                                    div()
                                        .text_size(px(14.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(c(0x000000))
                                        .child(if is_this_playing {
                                            "Пауза"
                                        } else {
                                            "Слушать"
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .id("track-about-like")
                                .size(px(40.0))
                                .rounded(px(20.0))
                                .bg(ca(0xffffff, 0x14))
                                .hover(|s| s.bg(ca(0xffffff, 0x24)))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.player.send(Cmd::LikeTrack(trk_like.clone(), None));
                                    cx.notify();
                                }))
                                .child(icon(
                                    if is_liked { "liked_xxs" } else { "like_xxs" },
                                    20.0,
                                    if is_liked {
                                        c(theme::YELLOW)
                                    } else {
                                        c(0xe6e6e6)
                                    },
                                )),
                        )
                        .child(
                            div()
                                .id("track-about-more")
                                .size(px(40.0))
                                .rounded(px(20.0))
                                .bg(ca(0xffffff, 0x14))
                                .hover(|s| s.bg(ca(0xffffff, 0x24)))
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.track_menu_open = false;
                                    this.track_menu_submenu = None;
                                    this.row_menu_track = Some(trk_more.clone());
                                    cx.notify();
                                }))
                                .child(icon("more_xxs", 20.0, c(0xe6e6e6))),
                        ),
                )
                // Блок 1: Альбом
                .when(!album_title.is_empty() || album_id.is_some(), |el| {
                    el.child(
                        div()
                            .mt(px(24.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
                                    .font_family(theme::FONT_HEADLINE)
                                    .text_size(px(20.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(c(0xe6e6e6))
                                    .child("Альбом"),
                            )
                            .child(
                                div()
                                    .id("track-about-album-row")
                                    .p(px(6.0))
                                    .mx(px(-6.0))
                                    .rounded(px(10.0))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12.0))
                                    .when_some(album_id.clone(), |row, alid| {
                                        row.cursor_pointer()
                                            .hover(|s| s.bg(ca(0xffffff, 0x14)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.drawer = RightDrawer::None;
                                                this.navigate(Page::Album { id: alid.clone() });
                                                cx.notify();
                                            }))
                                    })
                                    .child(cover_box(
                                        app,
                                        album_cover.as_deref(),
                                        52.0,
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
                                                    .gap(px(4.0))
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .text_size(px(16.0))
                                                            .font_weight(gpui::FontWeight::BOLD)
                                                            .text_color(c(theme::TEXT_WHITE))
                                                            .truncate()
                                                            .child(album_title),
                                                    )
                                                    .child(icon(
                                                        "arrowRight_xxs",
                                                        14.0,
                                                        ca(0xffffff, 0x80),
                                                    )),
                                            )
                                            .when(!album_subtitle.is_empty(), |col| {
                                                col.child(
                                                    div()
                                                        .text_size(px(13.0))
                                                        .text_color(ca(0xffffff, 0x80))
                                                        .child(album_subtitle),
                                                )
                                            }),
                                    ),
                            ),
                    )
                })
                // Блок 2: Похожие треки
                .child(
                    div()
                        .mt(px(24.0))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(20.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(0xe6e6e6))
                                .child("Похожие треки"),
                        )
                        .when(
                            app.track_info_loading && app.track_info_similar.is_empty(),
                            |el| {
                                el.child(
                                    div()
                                        .py(px(12.0))
                                        .text_size(px(13.5))
                                        .text_color(ca(0xffffff, 0x80))
                                        .child("Загрузка похожих треков..."),
                                )
                            },
                        )
                        .when(
                            !app.track_info_loading && app.track_info_similar.is_empty(),
                            |el| {
                                el.child(
                                    div()
                                        .py(px(12.0))
                                        .text_size(px(13.5))
                                        .text_color(ca(0xffffff, 0x66))
                                        .child("Похожие треки не найдены"),
                                )
                            },
                        )
                        .children(app.track_info_similar.iter().take(12).enumerate().map(
                            |(i, sim)| {
                                let sim_liked = app.player.is_liked(&sim.id);
                                let sim_like = sim.clone();
                                let all_similar = app.track_info_similar.clone();
                                let src_title = format!("Похожие на {}", trk.title);
                                let src_id = trk.id.clone();

                                div()
                                    .id(("track-about-sim", i))
                                    .h(px(56.0))
                                    .px(px(8.0))
                                    .mx(px(-8.0))
                                    .py(px(4.0))
                                    .rounded(px(8.0))
                                    .hover(|s| s.bg(ca(0xffffff, 0x14)))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12.0))
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.player.send(Cmd::PlayList {
                                            source: Source::List {
                                                kind: ListKind::Playlist,
                                                id: src_id.clone(),
                                                title: src_title.clone(),
                                            },
                                            tracks: all_similar.clone(),
                                            start: i,
                                            after: After::Wave(Source::Wave),
                                        });
                                        cx.notify();
                                    }))
                                    .child(cover_box(
                                        app,
                                        sim.cover_url(100).as_deref(),
                                        44.0,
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
                                                    .gap(px(4.0))
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .text_size(px(14.0))
                                                            .font_weight(gpui::FontWeight::MEDIUM)
                                                            .text_color(c(0xe6e6e6))
                                                            .truncate()
                                                            .child(sim.title.clone()),
                                                    )
                                                    .when(sim.explicit, |r| {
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
                                                    .text_color(ca(0xffffff, 0x80))
                                                    .truncate()
                                                    .child(sim.artists.clone()),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .id(("track-about-sim-like", i))
                                            .size(px(28.0))
                                            .rounded(px(14.0))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .hover(|s| s.bg(ca(0xffffff, 0x18)))
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                cx.stop_propagation();
                                                this.player.send(Cmd::LikeTrack(
                                                    sim_like.clone(),
                                                    None,
                                                ));
                                                cx.notify();
                                            }))
                                            .child(icon(
                                                if sim_liked { "liked_xxs" } else { "like_xxs" },
                                                18.0,
                                                if sim_liked {
                                                    c(theme::YELLOW)
                                                } else {
                                                    ca(0xffffff, 0x80)
                                                },
                                            )),
                                    )
                                    .child(
                                        div()
                                            .w(px(42.0))
                                            .text_right()
                                            .text_size(px(13.0))
                                            .text_color(ca(0xffffff, 0x80))
                                            .child(format_ms(sim.duration_ms)),
                                    )
                            },
                        )),
                ),
        )
        .into_any_element()
}
