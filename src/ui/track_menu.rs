//! Контекстное меню трека (`...`) 1-в-1 с Яндекс Музыкой 5.84.1 (`tools/spec/track_menu.md`):
//! 11 пунктов с оригинальными иконками из `sprite.svg`, живыми подменю («Добавить в плейлист» и «Поделиться»)
//! и реальной привязкой к `yamusic-core`. Единый компонент для плеер-бара, строк треков и панели «О треке».

use crate::app::{Page, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::icon;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, BoxShadow, ClickEvent, Context, InteractiveElement, IntoElement, MouseButton,
    ParentElement, SharedString, StatefulInteractiveElement, Styled, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use yamusic_core::api::Track;
use yamusic_core::player::{Cmd, Source};

thread_local! {
    static LAST_ROW_MENU_TRACK: RefCell<Option<Track>> = const { RefCell::new(None) };
    static LAST_MENU_WAS_ROW: Cell<bool> = const { Cell::new(false) };
    static FS_MORE_BOUNDS: Cell<Option<gpui::Bounds<gpui::Pixels>>> = const { Cell::new(None) };
}

pub fn set_fs_more_bounds(bounds: Option<gpui::Bounds<gpui::Pixels>>) {
    FS_MORE_BOUNDS.with(|b| b.set(bounds));
}

pub fn last_menu_was_row() -> bool {
    LAST_MENU_WAS_ROW.with(Cell::get)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrackMenuSubmenu {
    Playlists,
    Share,
    Artists,
}

/// Контекстное меню трека, заякоренное над кнопкой `...` в плеер-баре (плавный fade + slide 6px).
pub fn render_player_bar_track_menu(
    app: &YandexMusicApp,
    trk: Track,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let open = app.track_menu_open;
    if open {
        LAST_MENU_WAS_ROW.with(|f| f.set(false));
    }
    let t = app.anim_track_menu_pop.clamp(0.0, 1.0);
    let slide = (1.0 - t) * 6.0;

    div()
        .id("player-track-menu-anchor")
        .absolute()
        .bottom(px(86.0 - slide))
        .left(px(136.0))
        .opacity(t)
        .when(open, |el| {
            el.occlude()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_hover(cx.listener(|this, hovered, _, cx| {
                    if *hovered {
                        this.player_controls_zones |= 16;
                    } else {
                        this.player_controls_zones &= !16;
                    }
                    cx.notify();
                }))
        })
        .child(render_track_menu_card(app, trk, "ptm", cx))
}

/// Контекстное меню трека для строк треков и кнопки `...` в панели «О треке» (заменяет старый `render_row_track_menu`).
pub fn render_row_track_menu(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let open = app.row_menu_track.is_some();
    let trk = if let Some(active) = app.row_menu_track.clone() {
        LAST_MENU_WAS_ROW.with(|f| f.set(true));
        LAST_ROW_MENU_TRACK.with(|c| *c.borrow_mut() = Some(active.clone()));
        active
    } else if last_menu_was_row() && app.anim_track_menu_pop > 0.01 {
        let Some(cached) = LAST_ROW_MENU_TRACK.with(|c| c.borrow().clone()) else {
            return div().into_any_element();
        };
        cached
    } else {
        return div().into_any_element();
    };
    let t = app.anim_track_menu_pop.clamp(0.0, 1.0);
    let slide = (1.0 - t) * 6.0;
    let in_fs = app.lyrics_fullscreen || app.queue_fullscreen || app.fullscreen_vibe;
    let fs_anchor = if in_fs {
        FS_MORE_BOUNDS.with(Cell::get)
    } else {
        None
    };

    if let Some(b) = fs_anchor {
        let menu_x = f32::from(b.origin.x + b.size.width) + 8.0;
        let menu_y = (f32::from(b.origin.y) - 420.0).max(40.0);
        return div()
            .id("row-track-menu-backdrop")
            .absolute()
            .inset_0()
            .opacity(t)
            .when(open, |el| {
                el.occlude().on_click(cx.listener(|this, _, _, cx| {
                    this.row_menu_track = None;
                    this.track_menu_submenu = None;
                    cx.notify();
                }))
            })
            .child(
                div()
                    .absolute()
                    .left(px(menu_x))
                    .top(px(menu_y + slide))
                    .when(open, |el| {
                        el.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    })
                    .child(render_track_menu_card(app, trk, "rtm", cx)),
            )
            .into_any_element();
    }

    div()
        .id("row-track-menu-backdrop")
        .absolute()
        .inset_0()
        .opacity(t)
        .flex()
        .items_center()
        .justify_center()
        .when(open, |el| {
            el.occlude().on_click(cx.listener(|this, _, _, cx| {
                this.row_menu_track = None;
                this.track_menu_submenu = None;
                cx.notify();
            }))
        })
        .child(
            div()
                .mt(px(slide))
                .when(open, |el| {
                    el.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                })
                .child(render_track_menu_card(app, trk, "rtm", cx)),
        )
        .into_any_element()
}

/// Карточка меню трека (`256px`, `#1a1a1a`, радиус `16px`, 11 пунктов по `40px` + подменю справа).
pub fn render_track_menu_card(
    app: &YandexMusicApp,
    trk: Track,
    prefix: &'static str,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let is_liked = app.player.is_liked(&trk.id);
    let is_disliked = app.player.is_disliked(&trk.id);
    let is_current = app
        .state
        .track
        .as_ref()
        .is_some_and(|cur| cur.id == trk.id);
    let is_saved = yamusic_core::data::save::saved_already(
        &app.download_dir(),
        &trk,
        yamusic_core::data::save::Naming::Plain,
    );
    let album_id = trk.album_id.clone();
    let multi_artists = trk.artist_list.len() > 1;
    let first_artist_id = trk.artist_list.first().map(|a| a.id.clone());
    let submenu = app.track_menu_submenu;

    let trk_like = trk.clone();
    let trk_trailer = trk.clone();
    let trk_wave = trk.clone();
    let trk_dl = trk.clone();
    let trk_next = trk.clone();
    let trk_last = trk.clone();
    let trk_dislike = trk.clone();
    let trk_lyrics = trk.clone();
    let trk_info = trk.clone();

    let shadow = vec![BoxShadow {
        color: ca(0x000000, 0x73).into(),
        offset: point(px(0.0), px(4.0)),
        blur_radius: px(16.0),
        spread_radius: px(0.0),
        inset: false,
    }];

    div()
        .id(SharedString::from(format!("{prefix}-menu-wrap")))
        .relative()
        .child(
            div()
                .id(SharedString::from(format!("{prefix}-menu-card")))
                .w(px(268.0))
                .py(px(8.0))
                .rounded(px(16.0))
                .bg(c(theme::BG_POPOVER))
                .border_1()
                .border_color(ca(0xffffff, 0x0f))
                .shadow(shadow.clone())
                .flex()
                .flex_col()
                // 1. Нравится
                .child(menu_item(
                    SharedString::from(format!("{prefix}-like")),
                    if is_liked { "liked_xxs" } else { "like_xxs" },
                    if is_liked {
                        c(theme::YELLOW)
                    } else {
                        c(0xe6e6e6)
                    },
                    "Нравится",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        this.player.send(Cmd::LikeTrack(trk_like.clone(), None));
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 2. Трейлер
                .child(menu_item(
                    SharedString::from(format!("{prefix}-trailer")),
                    "trailer_xxs",
                    c(0xe6e6e6),
                    "Трейлер",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        this.start_track_trailer(trk_trailer.clone());
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 3. Моя волна по треку
                .child(menu_item(
                    SharedString::from(format!("{prefix}-wave")),
                    "vibe_xxs",
                    c(0xe6e6e6),
                    "Моя волна по треку",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        this.player.send(Cmd::Wave(Source::Seed {
                            station: format!("track:{}", trk_wave.id),
                            header: "Моя волна по треку".into(),
                            title: trk_wave.title.clone(),
                        }));
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 4. Скачать
                .child(menu_item(
                    SharedString::from(format!("{prefix}-download")),
                    if is_saved {
                        "downloaded_xxs"
                    } else {
                        "download_xxs"
                    },
                    c(0xe6e6e6),
                    "Скачать",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        this.download_track(trk_dl.clone());
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 5. Играть следующим
                .child(menu_item(
                    SharedString::from(format!("{prefix}-play-next")),
                    "playNext_xxs",
                    c(0xe6e6e6),
                    "Играть следующим",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        this.player.send(Cmd::Enqueue {
                            tracks: vec![trk_next.clone()],
                            next: true,
                        });
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 6. Добавить в конец очереди
                .child(menu_item(
                    SharedString::from(format!("{prefix}-play-last")),
                    "playLast_xxs",
                    c(0xe6e6e6),
                    "Добавить в конец очереди",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        this.player.send(Cmd::Enqueue {
                            tracks: vec![trk_last.clone()],
                            next: false,
                        });
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 7. Не нравится
                .child(menu_item(
                    SharedString::from(format!("{prefix}-dislike")),
                    if is_disliked {
                        "disliked_xxs"
                    } else {
                        "dislike_xxs"
                    },
                    c(0xe6e6e6),
                    "Не нравится",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.close_track_menus();
                        if is_current {
                            this.player.send(Cmd::Dislike(None));
                        } else {
                            this.player
                                .send(Cmd::DislikeTrack(trk_dislike.clone(), None));
                        }
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 8. Добавить в плейлист ▸
                .child(menu_item(
                    SharedString::from(format!("{prefix}-add-playlist")),
                    "addToPlaylist_xxs",
                    c(0xe6e6e6),
                    "Добавить в плейлист",
                    true,
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.ensure_user_playlists();
                        this.track_menu_submenu = Some(TrackMenuSubmenu::Playlists);
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered {
                            this.ensure_user_playlists();
                            if this.track_menu_submenu != Some(TrackMenuSubmenu::Playlists) {
                                this.track_menu_submenu = Some(TrackMenuSubmenu::Playlists);
                                cx.notify();
                            }
                        }
                    }),
                ))
                // 9. Показать текст песни
                .child(menu_item(
                    SharedString::from(format!("{prefix}-lyrics")),
                    "lyrics_xxs",
                    c(0xe6e6e6),
                    "Показать текст песни",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.open_lyrics_for_track(&trk_lyrics);
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 10. Поделиться ▸
                .child(menu_item(
                    SharedString::from(format!("{prefix}-share")),
                    "share_xxs",
                    c(0xe6e6e6),
                    "Поделиться",
                    true,
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.track_menu_submenu = Some(TrackMenuSubmenu::Share);
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu != Some(TrackMenuSubmenu::Share) {
                            this.track_menu_submenu = Some(TrackMenuSubmenu::Share);
                            cx.notify();
                        }
                    }),
                ))
                // 11. Перейти к альбому
                .child(menu_item(
                    SharedString::from(format!("{prefix}-album")),
                    "album_xxs",
                    if album_id.is_some() {
                        c(0xe6e6e6)
                    } else {
                        c(0x4d4d4d)
                    },
                    "Перейти к альбому",
                    false,
                    album_id.is_none(),
                    cx.listener(move |this, _, _, cx| {
                        if let Some(id) = album_id.clone() {
                            this.close_track_menus();
                            this.navigate(Page::Album { id });
                            cx.notify();
                        }
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 12. Перейти к исполнителю / исполнителям ▸
                .child(menu_item(
                    SharedString::from(format!("{prefix}-artist")),
                    "artist_xxs",
                    if first_artist_id.is_some() {
                        c(0xe6e6e6)
                    } else {
                        c(0x4d4d4d)
                    },
                    if multi_artists {
                        "Перейти к исполнителям"
                    } else {
                        "Перейти к исполнителю"
                    },
                    multi_artists,
                    first_artist_id.is_none(),
                    cx.listener(move |this, _, _, cx| {
                        if multi_artists {
                            this.track_menu_submenu = Some(TrackMenuSubmenu::Artists);
                            cx.notify();
                        } else if let Some(id) = first_artist_id.clone() {
                            this.close_track_menus();
                            this.navigate(Page::Artist { id });
                            cx.notify();
                        }
                    }),
                    cx.listener(move |this, hovered: &bool, _, cx| {
                        if *hovered {
                            if multi_artists {
                                if this.track_menu_submenu != Some(TrackMenuSubmenu::Artists) {
                                    this.track_menu_submenu = Some(TrackMenuSubmenu::Artists);
                                    cx.notify();
                                }
                            } else if this.track_menu_submenu.is_some() {
                                this.track_menu_submenu = None;
                                cx.notify();
                            }
                        }
                    }),
                ))
                // 13. О треке
                .child(menu_item(
                    SharedString::from(format!("{prefix}-info")),
                    "info_xxs",
                    c(0xe6e6e6),
                    "О треке",
                    false,
                    false,
                    cx.listener(move |this, _, _, cx| {
                        this.open_track_info(trk_info.clone());
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                ))
                // 14. Сообщить о проблеме
                .child(menu_item(
                    SharedString::from(format!("{prefix}-report")),
                    "flag_xxs",
                    c(0xe6e6e6),
                    "Сообщить о проблеме",
                    false,
                    false,
                    cx.listener(|this, _, _, cx| {
                        this.close_track_menus();
                        this.open_external_url(
                            "https://yandex.ru/support/music/troubleshooting.html",
                        );
                        cx.notify();
                    }),
                    cx.listener(|this, hovered: &bool, _, cx| {
                        if *hovered && this.track_menu_submenu.is_some() {
                            this.track_menu_submenu = None;
                            cx.notify();
                        }
                    }),
                )),
        )
        // Подменю «Добавить в плейлист»
        .when(submenu == Some(TrackMenuSubmenu::Playlists), |el| {
            el.child(render_playlists_submenu(
                app,
                trk.clone(),
                prefix,
                shadow.clone(),
                cx,
            ))
        })
        // Подменю «Поделиться»
        .when(submenu == Some(TrackMenuSubmenu::Share), |el| {
            el.child(render_share_submenu(trk.clone(), prefix, shadow.clone(), cx))
        })
        // Подменю «Перейти к исполнителям»
        .when(submenu == Some(TrackMenuSubmenu::Artists), |el| {
            el.child(render_artists_submenu(trk, prefix, shadow, cx))
        })
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn menu_item(
    id: SharedString,
    icon_name: &'static str,
    icon_color: gpui::Rgba,
    label: &'static str,
    has_submenu: bool,
    disabled: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    on_hover: impl Fn(&bool, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    let text_color = if disabled { c(0x4d4d4d) } else { c(0xe6e6e6) };

    div()
        .id(id)
        .h(px(40.0))
        .px(px(16.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .on_hover(on_hover)
        .when(!disabled, |el| {
            el.cursor_pointer()
                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                .on_click(on_click)
        })
        .child(icon(icon_name, 20.0, icon_color))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(text_color)
                .truncate()
                .child(label),
        )
        .when(has_submenu, |el| {
            el.child(icon("menuArrow_xxs", 12.0, ca(0xffffff, 0x80)))
        })
}

fn render_playlists_submenu(
    app: &YandexMusicApp,
    trk: Track,
    prefix: &'static str,
    shadow: Vec<BoxShadow>,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let playlists: Vec<_> = app
        .user_playlists
        .iter()
        .filter(|p| !p.generated)
        .cloned()
        .collect();
    let loading = app.user_playlists_loading;

    div()
        .id(SharedString::from(format!("{prefix}-sub-playlists")))
        .absolute()
        .left(px(272.0))
        .top(px(240.0))
        .w(px(220.0))
        .max_h(px(320.0))
        .py(px(8.0))
        .rounded(px(16.0))
        .bg(c(theme::BG_POPOVER))
        .border_1()
        .border_color(ca(0xffffff, 0x0f))
        .shadow(shadow)
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .when(loading && playlists.is_empty(), |el| {
            el.child(
                div()
                    .h(px(40.0))
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .text_size(px(13.5))
                    .text_color(ca(0xffffff, 0x80))
                    .child("Загрузка плейлистов..."),
            )
        })
        .when(!loading && playlists.is_empty(), |el| {
            el.child(
                div()
                    .h(px(40.0))
                    .px(px(16.0))
                    .flex()
                    .items_center()
                    .text_size(px(13.5))
                    .text_color(ca(0xffffff, 0x80))
                    .child("Нет плейлистов"),
            )
        })
        .children(playlists.into_iter().enumerate().map(|(i, pl)| {
            let kind = pl.kind.clone();
            let title = pl.title.clone();
            let trk_add = trk.clone();
            div()
                .id((SharedString::from(format!("{prefix}-sub-pl")), i))
                .h(px(40.0))
                .px(px(16.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .cursor_pointer()
                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_track_menus();
                    this.add_track_to_playlist(kind.clone(), title.clone(), trk_add.clone());
                    cx.notify();
                }))
                .child(icon("playlist_xs", 18.0, ca(0xffffff, 0x99)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(14.0))
                        .text_color(c(0xe6e6e6))
                        .truncate()
                        .child(pl.title),
                )
        }))
}

fn render_share_submenu(
    trk: Track,
    prefix: &'static str,
    shadow: Vec<BoxShadow>,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let url = yamusic_core::api::links::track_link(&trk);
    let url_embed = url.clone();
    let embed_path = match &trk.album_id {
        Some(a) => format!("iframe/album/{a}/track/{}", trk.id),
        None => format!("iframe/track/{}", trk.id),
    };

    div()
        .id(SharedString::from(format!("{prefix}-sub-share")))
        .absolute()
        .left(px(272.0))
        .top(px(340.0))
        .w(px(220.0))
        .py(px(8.0))
        .rounded(px(16.0))
        .bg(c(theme::BG_POPOVER))
        .border_1()
        .border_color(ca(0xffffff, 0x0f))
        .shadow(shadow)
        .flex()
        .flex_col()
        .child(
            div()
                .id(SharedString::from(format!("{prefix}-share-link")))
                .h(px(40.0))
                .px(px(16.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .cursor_pointer()
                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_track_menus();
                    this.copy_to_clipboard(url.clone(), "Ссылка скопирована", cx);
                    cx.notify();
                }))
                .child(icon("link_xxs", 20.0, c(0xe6e6e6)))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(c(0xe6e6e6))
                        .child("Скопировать ссылку"),
                ),
        )
        .child(
            div()
                .id(SharedString::from(format!("{prefix}-share-embed")))
                .h(px(40.0))
                .px(px(16.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .cursor_pointer()
                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_track_menus();
                    let code = yamusic_core::api::links::iframe_code(
                        &embed_path,
                        614,
                        244,
                        &url_embed,
                    );
                    this.copy_to_clipboard(code, "Код для вставки скопирован", cx);
                    cx.notify();
                }))
                .child(icon("share_xxs", 20.0, c(0xe6e6e6)))
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(c(0xe6e6e6))
                        .child("Код для вставки"),
                ),
        )
}

fn render_artists_submenu(
    trk: Track,
    prefix: &'static str,
    shadow: Vec<BoxShadow>,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    div()
        .id(SharedString::from(format!("{prefix}-sub-artists")))
        .absolute()
        .left(px(272.0))
        .top(px(410.0))
        .w(px(220.0))
        .max_h(px(260.0))
        .py(px(8.0))
        .rounded(px(16.0))
        .bg(c(theme::BG_POPOVER))
        .border_1()
        .border_color(ca(0xffffff, 0x0f))
        .shadow(shadow)
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .children(trk.artist_list.into_iter().enumerate().map(|(i, art)| {
            let aid = art.id;
            let name = art.name;
            div()
                .id((SharedString::from(format!("{prefix}-sub-art")), i))
                .h(px(40.0))
                .px(px(16.0))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .cursor_pointer()
                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.close_track_menus();
                    this.navigate(Page::Artist { id: aid.clone() });
                    cx.notify();
                }))
                .child(icon("artist_xxs", 18.0, ca(0xffffff, 0x99)))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(px(14.0))
                        .text_color(c(0xe6e6e6))
                        .truncate()
                        .child(name),
                )
        }))
}
