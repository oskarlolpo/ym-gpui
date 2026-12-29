//! Экран «Главная», «Книги и подкасты» и универсальный рендер серверных скелетов 5.84.1
//! (работает 1-в-1 для `main`, `non_music`, `Search` и `web_collection`).

use crate::app::{Page, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::{
    cover_box, icon, lcard_tile, mix_card_tile, nav_history_arrows, pill_tab,
    section_header_with_arrows, shelf, track_columns_shelf, wide_cover_box,
};
use crate::vibe;
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, Corners, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, canvas, div, px,
};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use yamusic_core::api::landing::{LBlock, LCard, Skeleton};
use yamusic_core::data::images::Ask;
use yamusic_core::player::{ListKind, Source};

static BLOCK_TABS: OnceLock<Mutex<HashMap<String, usize>>> = OnceLock::new();

fn get_block_tab(key: &str) -> usize {
    BLOCK_TABS
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()
        .and_then(|m| m.get(key).copied())
        .unwrap_or(0)
}

fn set_block_tab(key: String, idx: usize) {
    if let Ok(mut m) = BLOCK_TABS.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        m.insert(key, idx);
    }
}

fn rgb_hex([r, g, b]: [u8; 3]) -> u32 {
    (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b)
}

pub fn render_home(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    let wave_active = matches!(app.state.source, Source::Wave | Source::Seed { .. });
    let wave_playing = wave_active && app.state.playing;

    div()
        .id("home-scroll")
        .relative()
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&app.main_scroll)
        .bg(c(theme::BG_CONTENT))
        .flex()
        .flex_col()
        // HERO «МОЯ ВОЛНА» (`vibe_layout.md`: 56vh / ~576px, чтобы «Для вас/Тренды» и «Мне нравится/История»
        // закрывали первый экран, а «Свели в AI-сет» уходило под сгиб 1-в-1 с 5.84.1)
        .child(
            div()
                .relative()
                .w_full()
                .h(px(576.0))
                .flex_none()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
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
                                    )
                                    .min(f32::from(bounds.size.width) * 1.65);
                                    let cx = f32::from(bounds.origin.x)
                                        + f32::from(bounds.size.width) * 0.5;
                                    let cy = f32::from(bounds.origin.y)
                                        + f32::from(bounds.size.height) * 0.5;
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
                .child(
                    div()
                        .relative()
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(px(20.0))
                        .child(
                            div()
                                .id("vibe-hero-play")
                                .px(px(16.0))
                                .py(px(6.0))
                                .rounded(px(16.0))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(14.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.toggle_wave();
                                    cx.notify();
                                }))
                                .child(icon(
                                    if wave_playing {
                                        "pauseVibe_s"
                                    } else {
                                        "playVibe_s"
                                    },
                                    24.0,
                                    c(theme::TEXT_WHITE),
                                ))
                                .child(
                                    div()
                                        .font_family(theme::FONT_HEADLINE)
                                        .text_size(px(theme::TEXT_VIBE_M))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .child("Моя волна"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .id("vibe-settings-btn")
                                        .px(px(16.0))
                                        .py(px(8.0))
                                        .rounded(px(99.0))
                                        .bg(ca(0xffffff, 0x1e))
                                        .hover(|s| s.bg(ca(0xffffff, 0x2c)))
                                        .cursor_pointer()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(7.0))
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.wave_settings_open = !this.wave_settings_open;
                                            cx.notify();
                                        }))
                                        .child(icon("filter_xxs", 14.0, c(theme::TEXT_WHITE)))
                                        .child(
                                            div()
                                                .text_size(px(theme::TEXT_LABEL_M))
                                                .font_weight(gpui::FontWeight::MEDIUM)
                                                .text_color(c(theme::TEXT_WHITE))
                                                .child("Настроить"),
                                        ),
                                )
                                .when(!app.selected_wave_seeds.is_empty(), |el| {
                                    let count = app.selected_wave_seeds.len();
                                    let label = app
                                        .wave_groups
                                        .iter()
                                        .flat_map(|g| g.options.iter())
                                        .find(|it| app.selected_wave_seeds.contains(&it.seed))
                                        .map(|it| {
                                            if count > 1 {
                                                format!("{} +{}", it.name, count - 1)
                                            } else {
                                                it.name.clone()
                                            }
                                        })
                                        .unwrap_or_else(|| format!("Фильтры: {count}"));
                                    el.child(
                                        div()
                                            .id("vibe-clear-seeds-chip")
                                            .px(px(14.0))
                                            .py(px(8.0))
                                            .rounded(px(99.0))
                                            .bg(ca(0xffffff, 0x26))
                                            .hover(|s| s.bg(ca(0xffffff, 0x38)))
                                            .cursor_pointer()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(6.0))
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.selected_wave_seeds.clear();
                                                this.player.send(
                                                    yamusic_core::player::Cmd::TuneWave(Vec::new()),
                                                );
                                                cx.notify();
                                            }))
                                            .child(
                                                div()
                                                    .text_size(px(theme::TEXT_LABEL_M))
                                                    .font_weight(gpui::FontWeight::MEDIUM)
                                                    .text_color(c(theme::TEXT_WHITE))
                                                    .child(label),
                                            )
                                            .child(icon("close_xxs", 12.0, ca(0xffffff, 0xc0))),
                                    )
                                }),
                        ),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .min_w_0()
                .px(px(24.0))
                .pb(px(36.0))
                .flex()
                .flex_col()
                .gap(px(28.0))
                .when(app.home_loading && app.home_skeleton.is_none(), |el| {
                    el.child(
                        div()
                            .py(px(18.0))
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Загрузка главной ленты..."),
                    )
                })
                .when_some(app.home_skeleton.as_ref(), |el, sk| {
                    el.child(render_skeleton_body(app, "home", sk, app.home_tab, false, cx))
                }),
        )
        // Ненавязчивый бейдж версии `5.84.1` в левом верхнем углу (1-в-1 с оригиналом)
        .child(
            div()
                .id("badge-version")
                .absolute()
                .top(px(14.0))
                .left(px(18.0))
                .px(px(11.0))
                .py(px(4.0))
                .rounded(theme::radius_pill())
                .bg(ca(0xffffff, 0x10))
                .hover(|s| s.bg(ca(0xffffff, 0x1c)))
                .cursor_pointer()
                .text_size(px(theme::TEXT_LABEL_XS))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(theme::TEXT_SECONDARY))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.navigate(Page::Settings);
                    cx.notify();
                }))
                .child("5.84.1"),
        )
}

/// Страница «Книги и подкасты» (`/landing/skeleton/non_music`, `.NonMusicPage_root__IPKkH`).
pub fn render_nonmusic(app: &YandexMusicApp, cx: &mut Context<YandexMusicApp>) -> impl IntoElement {
    div()
        .id("nonmusic-scroll")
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
        .gap(px(4.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .mb(px(16.0))
                .child(nav_history_arrows(app, "nonmusic-nav", cx))
                .child(
                    div()
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(theme::TEXT_VIBE_M))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child("Книги и подкасты"),
                ),
        )
        .when(app.nonmusic_loading && app.nonmusic_skeleton.is_none(), |el| {
            // Скелетоны загрузки как в 5.84.1 (`NonMusicPage`)
            el.child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(24.0))
                    .child(
                        div()
                            .h(px(88.0))
                            .w_full()
                            .rounded(theme::radius_xl())
                            .bg(c(0x1f1f1f)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(14.0))
                            .child(div().flex_1().h(px(68.0)).rounded(theme::radius_xl()).bg(c(0x1f1f1f)))
                            .child(div().flex_1().h(px(68.0)).rounded(theme::radius_xl()).bg(c(0x1f1f1f))),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(px(16.0))
                            .children((0..2).map(|_| {
                                div()
                                    .w(px(415.0))
                                    .flex_none()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(div().w(px(415.0)).h(px(250.0)).rounded(px(12.0)).bg(c(0x1f1f1f)))
                                    .child(div().w(px(220.0)).h(px(15.0)).rounded(px(7.0)).bg(c(0x1f1f1f)))
                                    .child(div().w(px(160.0)).h(px(12.0)).rounded(px(6.0)).bg(c(0x1a1a1a)))
                            })),
                    ),
            )
        })
        .when(!app.nonmusic_loading && app.nonmusic_skeleton.is_none(), |el| {
            el.child(
                div()
                    .py(px(40.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(12.0))
                    .child(icon("non_music_m", 32.0, c(theme::TEXT_MUTED)))
                    .child(
                        div()
                            .text_size(px(14.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child("Не удалось загрузить «Книги и подкасты»"),
                    )
                    .child(
                        div()
                            .id("nonmusic-retry-btn")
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
                                this.load_nonmusic();
                                cx.notify();
                            }))
                            .child("Повторить"),
                    ),
            )
        })
        .when_some(app.nonmusic_skeleton.as_ref(), |el, sk| {
            el.child(render_skeleton_body(app, "nm", sk, app.nonmusic_tab, true, cx))
        })
}

fn block_cards(block: &LBlock) -> &[LCard] {
    if !block.cards.is_empty() {
        &block.cards
    } else {
        block.tabs.first().map_or(&[][..], |t| &t.2[..])
    }
}

/// Компактные карточки «Мне нравится» и «История» (76px высота, 54×54 обложка).
fn render_shortcuts(
    app: &YandexMusicApp,
    bi: usize,
    cards: &[LCard],
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .gap(px(16.0))
        .children(cards.iter().enumerate().map(|(i, card)| {
            let target = card.target.clone();
            let cover = card.covers.first().filter(|s| !s.is_empty()).cloned();
            div()
                .id(("shortcut", bi * 100 + i))
                .flex_1()
                .max_w(px(460.0))
                .h(px(76.0))
                .px(px(12.0))
                .rounded(theme::radius_xl())
                .bg(c(theme::BG_POPOVER))
                .border_1()
                .border_color(theme::border_popover())
                .hover(|s| s.bg(c(theme::BG_ELEVATED)))
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(14.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_target(&target);
                    cx.notify();
                }))
                .child(match cover {
                    Some(url) => {
                        cover_box(app, Some(url.as_str()), 54.0, theme::radius_m(), Ask::Page)
                    }
                    None => div()
                        .size(px(54.0))
                        .rounded(theme::radius_m())
                        .bg(c(theme::BG_PILL_SELECTED))
                        .flex()
                        .items_center()
                        .justify_center()
                        .flex_none()
                        .child(icon("history_m", 28.0, c(theme::TEXT_PRIMARY)))
                        .into_any_element(),
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(18.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(theme::TEXT_PRIMARY))
                                .truncate()
                                .child(card.title.clone()),
                        )
                        .child(
                            div()
                                .text_size(px(theme::TEXT_LABEL_S))
                                .text_color(c(theme::TEXT_SECONDARY))
                                .truncate()
                                .child(card.subtitle.clone()),
                        ),
                )
        }))
        .into_any_element()
}

/// Горизонтальные баннеры «Свели в AI-сет» / «Вайбы» (`SETS_BY_WAVES` / `EDITORIAL_WAVES`) 1-в-1 с 5.84.1:
/// 4 вкладки-пилюли (`топ`, `по жанру`, `под настроение`, `под занятие`) + горизонтальные `VibeButton`
/// (`320×68px`, `radius: 16px`, центрированные 2 строки: подзаголовок + `▶ Название`, без дубля текста снизу).
fn render_wave_cards(
    app: &YandexMusicApp,
    shelf_key: &str,
    bi: usize,
    block: &LBlock,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let palette = [0x594a96, 0x8f6b32, 0x3b6e8c, 0x4f7539, 0x7a3e6b, 0x396b5c];
    let has_tabs = block.tabs.len() > 1;
    let active_tab = if block.tabs.is_empty() {
        0
    } else {
        get_block_tab(shelf_key).min(block.tabs.len().saturating_sub(1))
    };
    let cards: &[LCard] = if !block.tabs.is_empty() {
        &block.tabs[active_tab].2
    } else {
        &block.cards
    };

    let banner_shelf = shelf(
        app,
        shelf_key,
        cards
            .iter()
            .take(18)
            .enumerate()
            .map(|(ci, card)| {
                let target = card.target.clone();
                let bg_hex = theme::wave_banner_bg(card.bg, palette[ci % palette.len()]);
                let cover = card.covers.first().filter(|s| !s.is_empty()).cloned();
                let card_key = format!("wave-card-{bi}-{active_tab}-{ci}");
                let is_hovered = app.hovered_card.as_deref() == Some(card_key.as_str());
                let card_key_hover = card_key.clone();

                let baked = crate::ui::wave_banner_render_image(
                    app,
                    cover.as_deref(),
                    bg_hex,
                    316,
                    64,
                    16.0,
                );

                div()
                    .id((
                        SharedString::from(format!("wave-card-{bi}-{active_tab}")),
                        ci,
                    ))
                    .relative()
                    .w(px(316.0))
                    .h(px(64.0))
                    .flex_none()
                    .rounded(theme::radius_xl())
                    .when(baked.is_none(), |d| d.bg(c(bg_hex)))
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .px(px(16.0))
                    .on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered {
                            this.hovered_card = Some(card_key_hover.clone());
                        } else if this.hovered_card.as_deref() == Some(card_key_hover.as_str()) {
                            this.hovered_card = None;
                        }
                        cx.notify();
                    }))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_target(&target);
                        cx.notify();
                    }))
                    // Запечённый 2× HiDPI фон (`mix-blend-mode: luminosity; opacity: 0.5` + сглаженные 4 угла 16px)
                    .when_some(baked, |el, ri| {
                        el.child(
                            gpui::img(gpui::ImageSource::Render(ri))
                                .absolute()
                                .inset_0()
                                .size_full(),
                        )
                    })
                    // Подсветка при наведении (`brightness(1.15)`)
                    .when(is_hovered, |el| {
                        el.child(
                            div()
                                .absolute()
                                .inset_0()
                                .rounded(theme::radius_xl())
                                .bg(ca(0xffffff, 0x16)),
                        )
                    })
                    // Центрированный двухстрочный контент (`сет под настроение` + `▶ Энергичное`)
                    .child(
                        div()
                            .relative()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .justify_center()
                            .gap(px(2.0))
                            .when(!card.extra.is_empty(), |d| {
                                d.child(
                                    div()
                                        .max_w_full()
                                        .text_size(px(theme::TEXT_LABEL_XS))
                                        .line_height(px(14.0))
                                        .font_weight(gpui::FontWeight::MEDIUM)
                                        .text_color(ca(0xffffff, 0xc0))
                                        .truncate()
                                        .child(card.extra.clone()),
                                )
                            })
                            .child(
                                div()
                                    .max_w_full()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_center()
                                    .gap(px(4.0))
                                    .child(icon("play_xs", 12.0, c(theme::TEXT_PRIMARY)))
                                    .child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(19.0))
                                            .line_height(px(22.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_PRIMARY))
                                            .truncate()
                                            .child(card.title.clone()),
                                    ),
                            ),
                    )
                    .into_any_element()
            })
            .collect(),
    );

    if !has_tabs {
        return banner_shelf;
    }

    let key_owned = shelf_key.to_string();
    div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .children(block.tabs.iter().enumerate().map(|(ti, (tab_title, _, _))| {
                    let key_for_click = key_owned.clone();
                    pill_tab(
                        (SharedString::from(format!("wave-tab-{bi}")), ti),
                        tab_title.clone(),
                        ti == active_tab,
                        cx.listener(move |_, _, _, cx| {
                            set_block_tab(key_for_click.clone(), ti);
                            cx.notify();
                        }),
                    )
                })),
        )
        .child(banner_shelf)
        .into_any_element()
}

/// Круглые карточки «Новые релизы» (`NEW_RELEASES`: фото артиста в круге 204×204 + релиз).
fn render_new_releases(
    app: &YandexMusicApp,
    shelf_key: &str,
    bi: usize,
    cards: &[LCard],
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    shelf(
        app,
        shelf_key,
        cards
            .iter()
            .take(14)
            .enumerate()
            .map(|(ci, card)| {
                let target = card.target.clone();
                let artist_img = card.covers.first().map(String::as_str);
                let album_img = card.covers.get(1).map(String::as_str);
                div()
                    .id(("new-rel", bi * 100 + ci))
                    .w(px(204.0))
                    .min_w_0()
                    .rounded(theme::radius_l())
                    .hover(|s| s.bg(theme::surface_hover()))
                    .cursor_pointer()
                    .flex_none()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_target(&target);
                        cx.notify();
                    }))
                    .child(
                        div()
                            .relative()
                            .size(px(204.0))
                            .child(cover_box(app, artist_img, 204.0, px(102.0), Ask::Shown))
                            .when_some(album_img, |el, alb| {
                                el.child(
                                    div()
                                        .absolute()
                                        .bottom(px(4.0))
                                        .right(px(4.0))
                                        .rounded(px(8.0))
                                        .border_2()
                                        .border_color(c(theme::BG_CONTENT))
                                        .child(cover_box(app, Some(alb), 52.0, px(6.0), Ask::Shown)),
                                )
                            }),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .text_size(px(14.5))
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
                                    .child(card.subtitle.clone()),
                            )
                            .when(!card.sub2.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(12.0))
                                        .text_color(c(theme::TEXT_MUTED))
                                        .truncate()
                                        .child(card.sub2.clone()),
                                )
                            }),
                    )
                    .into_any_element()
            })
            .collect(),
    )
}

/// «Продолжить слушать» + «Моя полка» / «Новые выпуски» (1-в-1 со скриншотом Книги и подкасты).
fn render_continue(
    app: &YandexMusicApp,
    bi: usize,
    cards: &[LCard],
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let last = cards.iter().find(|c| c.extra == "last");
    let colored: Vec<&LCard> = cards
        .iter()
        .filter(|c| c.extra != "last" && c.bg.is_some())
        .collect();

    div()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .when_some(last, |el, card| {
            let target = card.target.clone();
            let bg_hex = card.bg.map(rgb_hex).unwrap_or(0x3a3a3a);
            el.child(
                div()
                    .id(("continue-last", bi))
                    .h(px(86.0))
                    .px(px(14.0))
                    .rounded(px(14.0))
                    .bg(ca(bg_hex, 0xd8))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(14.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_target(&target);
                        cx.notify();
                    }))
                    .child(cover_box(
                        app,
                        card.covers.first().map(String::as_str),
                        60.0,
                        px(8.0),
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
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(18.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_WHITE))
                                            .truncate()
                                            .child(card.title.clone()),
                                    )
                                    .child(icon("arrowRight_xxs", 14.0, c(theme::TEXT_WHITE))),
                            )
                            .child(
                                div()
                                    .text_size(px(13.5))
                                    .text_color(ca(0xffffff, 0xaa))
                                    .child(card.subtitle.clone()),
                            ),
                    )
                    .child(
                        div()
                            .size(px(40.0))
                            .rounded(px(20.0))
                            .bg(ca(0xffffff, 0xd8))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_none()
                            .child(icon("play_xs", 17.0, c(0x121212))),
                    ),
            )
        })
        .when(!colored.is_empty(), |el| {
            el.child(
                div()
                    .flex()
                    .flex_row()
                    .gap(px(10.0))
                    .children(colored.iter().enumerate().map(|(i, card)| {
                        let target = card.target.clone();
                        let bg_hex = card.bg.map(rgb_hex).unwrap_or(0x60357e);
                        div()
                            .id(("continue-tint", bi * 100 + i))
                            .flex_1()
                            .h(px(86.0))
                            .px(px(16.0))
                            .rounded(px(14.0))
                            .bg(c(bg_hex))
                            .cursor_pointer()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.open_target(&target);
                                cx.notify();
                            }))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .font_family(theme::FONT_HEADLINE)
                                            .text_size(px(18.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(theme::TEXT_WHITE))
                                            .child(card.title.clone()),
                                    )
                                    .child(icon("arrowRight_xxs", 14.0, c(theme::TEXT_WHITE))),
                            )
                            .child(cover_box(
                                app,
                                card.covers.first().map(String::as_str),
                                60.0,
                                px(8.0),
                                Ask::Page,
                            ))
                    })),
            )
        })
        .into_any_element()
}

/// Широкие промо-карточки «Актуальное» (415×250 — ровно 2 крупные карточки в ряд как на скрине 4!).
fn render_promos(
    app: &YandexMusicApp,
    shelf_key: &str,
    bi: usize,
    cards: &[LCard],
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    shelf(
        app,
        shelf_key,
        cards
            .iter()
            .take(12)
            .enumerate()
            .map(|(i, card)| {
                let target = card.target.clone();
                div()
                    .id(("promo", bi * 100 + i))
                    .w(px(415.0))
                    .flex_none()
                    .cursor_pointer()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_target(&target);
                        cx.notify();
                    }))
                    .child(wide_cover_box(
                        app,
                        card.covers.first().map(String::as_str),
                        415.0,
                        250.0,
                        px(12.0),
                        Ask::Shown,
                    ))
                    .child(
                        div()
                            .text_size(px(15.0))
                            .font_weight(gpui::FontWeight::BOLD)
                            .text_color(c(theme::TEXT_WHITE))
                            .truncate()
                            .child(card.title.clone()),
                    )
                    .when(!card.subtitle.is_empty(), |el| {
                        el.child(
                            div()
                                .text_size(px(13.0))
                                .text_color(c(theme::TEXT_SECONDARY))
                                .truncate()
                                .child(card.subtitle.clone()),
                        )
                    })
                    .into_any_element()
            })
            .collect(),
    )
}

#[allow(clippy::too_many_arguments)]
/// Горизонтальные карточки «Артист рекомендует» (`ALBUM_PROMO` / `SIMPLE_ALBUM_PROMO`, 1-в-1 с `media_1798484492423_36c396db.jpg`).
fn render_album_promo(
    app: &YandexMusicApp,
    shelf_key: &str,
    bi: usize,
    cards: &[LCard],
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    shelf(
        app,
        shelf_key,
        cards
            .iter()
            .take(16)
            .enumerate()
            .map(|(ci, card)| {
                let target = card.target.clone();
                let bg = card
                    .bg
                    .map(|[r, g, b]| {
                        let dr = ((u32::from(r) * 58 + 26 * 42) / 100).min(255);
                        let dg = ((u32::from(g) * 58 + 26 * 42) / 100).min(255);
                        let db = ((u32::from(b) * 58 + 26 * 42) / 100).min(255);
                        (dr << 16) | (dg << 8) | db
                    })
                    .unwrap_or(0x2a2a2e);
                div()
                    .id(("apromo", bi * 1000 + ci))
                    .w(px(304.0))
                    .h(px(80.0))
                    .flex_none()
                    .px(px(10.0))
                    .rounded(px(12.0))
                    .bg(c(bg))
                    .border_1()
                    .border_color(ca(0xffffff, 0x0d))
                    .hover(|s| s.border_color(ca(0xffffff, 0x22)))
                    .cursor_pointer()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(12.0))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_target(&target);
                        cx.notify();
                    }))
                    .child(cover_box(
                        app,
                        card.covers.first().map(String::as_str),
                        60.0,
                        theme::radius_s(),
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
                                    .text_size(px(14.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(c(theme::TEXT_WHITE))
                                    .truncate()
                                    .child(card.title.clone()),
                            )
                            .when(!card.subtitle.is_empty(), |el| {
                                el.child(
                                    div()
                                        .text_size(px(13.0))
                                        .text_color(ca(0xffffff, 0xb3))
                                        .truncate()
                                        .child(card.subtitle.clone()),
                                )
                            }),
                    )
                    .when(card.explicit, |el| {
                        el.child(icon("exclamation_xxs", 14.0, ca(0xffffff, 0x99)))
                    })
                    .child(
                        div()
                            .size(px(32.0))
                            .rounded(px(16.0))
                            .bg(c(theme::TEXT_WHITE))
                            .hover(|s| s.bg(c(0xe6e6e6)))
                            .flex_none()
                            .flex()
                            .items_center()
                            .justify_center()
                            .pl(px(2.0))
                            .child(icon("play_xxs", 14.0, c(0x141414))),
                    )
                    .into_any_element()
            })
            .collect(),
    )
}

#[allow(clippy::too_many_arguments)]
fn render_block(
    app: &YandexMusicApp,
    scope: &str,
    bi: usize,
    kind: &str,
    title: &str,
    desc: &str,
    more: bool,
    block: &LBlock,
    cx: &mut Context<YandexMusicApp>,
) -> Option<AnyElement> {
    let cards = block_cards(block);
    let has_tracks = !block.tracks.is_empty();
    if cards.is_empty() && !has_tracks {
        return None;
    }

    // Карточки быстрого доступа «Мне нравится» + «История»
    if kind == "LIKES_AND_HISTORY"
        || cards
            .iter()
            .any(|c| c.target == "likes" || c.target == "history")
    {
        return Some(render_shortcuts(app, bi, cards, cx));
    }

    let shelf_key = format!("{scope}-{bi}");
    let effective_title = if kind == "CONTINUE_LISTEN" && title.is_empty() {
        "Продолжить слушать"
    } else {
        title
    };

    // Открытый плейлист (например, «Мой 2026 >» в Коллекции): обложка + заголовок + 2 колонки по 4 трека
    if has_tracks && cards.is_empty() {
        let title_owned = effective_title.to_string();
        let target_opt = block.target.clone();
        let key_hover = shelf_key.clone();
        return Some(
            div()
                .id(SharedString::from(format!("op-wrap-{shelf_key}")))
                .flex()
                .flex_col()
                .gap(px(10.0))
                .on_hover(cx.listener(move |this, hovered, _, cx| {
                    if *hovered {
                        this.hovered_shelf = Some(key_hover.clone());
                    } else if this.hovered_shelf.as_deref() == Some(key_hover.as_str()) {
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
                                .id(gpui::SharedString::from(format!("op-head-{shelf_key}")))
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(14.0))
                                .when_some(target_opt, |el, tgt| {
                                    el.cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                        this.open_target(&tgt);
                                        cx.notify();
                                    }))
                                })
                                .when_some(block.cover.as_deref(), |el, cov| {
                                    el.child(cover_box(app, Some(cov), 58.0, px(29.0), Ask::Page))
                                })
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
                                                        .text_size(px(26.0))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(c(theme::TEXT_WHITE))
                                                        .child(title_owned.clone()),
                                                )
                                                .child(icon(
                                                    "arrowRight_xxs",
                                                    16.0,
                                                    c(theme::TEXT_SECONDARY),
                                                )),
                                        )
                                        .when(!desc.is_empty(), |el| {
                                            el.child(
                                                div()
                                                    .text_size(px(13.0))
                                                    .text_color(c(theme::TEXT_SECONDARY))
                                                    .child(desc.to_string()),
                                            )
                                        }),
                                ),
                        )
                        .child(section_header_with_arrows(app, "", false, Some(shelf_key.clone()), cx)),
                )
                .child(track_columns_shelf(
                    app,
                    &shelf_key,
                    "lblock-trk",
                    &block.tracks,
                    ListKind::Tracks,
                    format!("lblock:{bi}"),
                    title_owned,
                    cx,
                ))
                .into_any_element(),
        );
    }

    let is_mixes_kind = kind.starts_with("MIXES");
    let show_arrows = kind != "CONTINUE_LISTEN";
    let header = (!effective_title.is_empty()).then(|| {
        section_header_with_arrows(
            app,
            effective_title.to_string(),
            more,
            show_arrows.then(|| shelf_key.clone()),
            cx,
        )
    });

    let body: AnyElement = match kind {
        "CONTINUE_LISTEN" => render_continue(app, bi, cards, cx),
        "EDITORIAL_PROMOTIONS" => render_promos(app, &shelf_key, bi, cards, cx),
        "SETS_BY_WAVES" | "WAVES" | "EDITORIAL_WAVES" | "META_TAG_WAVE" | "NEUROMUSIC" => {
            render_wave_cards(app, &shelf_key, bi, block, cx)
        }
        "NEW_RELEASES" | "EDITORIAL_NEW_RELEASES" => {
            render_new_releases(app, &shelf_key, bi, cards, cx)
        }
        "ALBUM_PROMO" | "SIMPLE_ALBUM_PROMO" => render_album_promo(app, &shelf_key, bi, cards, cx),
        _ if is_mixes_kind => shelf(
            app,
            &shelf_key,
            cards
                .iter()
                .take(14)
                .enumerate()
                .map(|(ci, card)| {
                    mix_card_tile(
                        app,
                        "lblock-mix",
                        bi * 1000 + ci,
                        &card.title,
                        card.covers.first().map(String::as_str),
                        card.bg,
                        &card.target,
                        cx,
                    )
                })
                .collect(),
        ),
        _ => shelf(
            app,
            &shelf_key,
            cards
                .iter()
                .take(16)
                .enumerate()
                .map(|(ci, card)| lcard_tile(app, "lblock-card", bi * 1000 + ci, card, cx))
                .collect(),
        ),
    };

    let shelf_key_hover = shelf_key.clone();
    Some(
        div()
            .id(SharedString::from(format!("blk-wrap-{shelf_key}")))
            .flex()
            .flex_col()
            .on_hover(cx.listener(move |this, hovered, _, cx| {
                if *hovered {
                    this.hovered_shelf = Some(shelf_key_hover.clone());
                } else if this.hovered_shelf.as_deref() == Some(shelf_key_hover.as_str()) {
                    this.hovered_shelf = None;
                }
                cx.notify();
            }))
            .when_some(header, |el, h| el.child(h))
            .child(body)
            .into_any_element(),
    )
}

fn render_tabs(
    app: &YandexMusicApp,
    sk: &Skeleton,
    tab_idx: usize,
    is_nonmusic: bool,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(12.0))
        .children(sk.tabs.iter().enumerate().map(|(i, tab)| {
            let active = i == tab_idx;
            let cov1 = tab.covers.first().map(String::as_str);
            let cov2 = tab.covers.get(1).map(String::as_str);
            div()
                .id((if is_nonmusic { "nm-tab" } else { "home-tab" }, i))
                .h(px(60.0))
                .pl(px(10.0))
                .pr(px(22.0))
                .rounded(px(30.0))
                .bg(if active {
                    ca(0xffffff, 0x1a)
                } else {
                    ca(0xffffff, 0x00)
                })
                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(12.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if is_nonmusic {
                        this.select_nonmusic_tab(i);
                    } else {
                        this.select_home_tab(i);
                    }
                    cx.notify();
                }))
                .when(cov1.is_some(), |d| {
                    d.child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .child(cover_box(app, cov1, 40.0, px(20.0), Ask::Page))
                            .when_some(cov2, |d2, c2| {
                                d2.child(
                                    div()
                                        .ml(px(-14.0))
                                        .rounded(px(22.0))
                                        .border_2()
                                        .border_color(c(theme::BG_CONTENT))
                                        .child(cover_box(app, Some(c2), 40.0, px(20.0), Ask::Page)),
                                )
                            }),
                    )
                })
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .max_w(px(220.0))
                        .child(
                            div()
                                .font_family(theme::FONT_HEADLINE)
                                .text_size(px(18.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(theme::TEXT_WHITE))
                                .truncate()
                                .child(tab.title.clone()),
                        )
                        .when(!tab.subtitle.is_empty(), |d2| {
                            d2.child(
                                div()
                                    .text_size(px(13.0))
                                    .font_weight(gpui::FontWeight::BOLD)
                                    .text_color(c(theme::TEXT_SECONDARY))
                                    .truncate()
                                    .child(tab.subtitle.clone()),
                            )
                        }),
                )
        }))
        .into_any_element()
}

pub fn render_skeleton_body(
    app: &YandexMusicApp,
    scope: &str,
    sk: &Skeleton,
    selected_tab: usize,
    is_nonmusic: bool,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let tab_idx = selected_tab.min(sk.tabs.len().saturating_sub(1));
    let mut sections: Vec<AnyElement> = Vec::new();

    for (bi, def) in sk.head.iter().enumerate() {
        let block = sk
            .inline
            .get(&def.id)
            .or_else(|| def.uri.as_ref().and_then(|u| app.landing_blocks.get(u)));
        if let Some(block) = block {
            if let Some(el) = render_block(
                app, scope, bi, &def.kind, &def.title, &def.desc, def.more, block, cx,
            ) {
                sections.push(el);
            }
        }
    }

    if sk.tabs.len() > 1 && scope != "search" {
        sections.push(render_tabs(app, sk, tab_idx, is_nonmusic, cx));
    }

    if let Some(tab) = sk.tabs.get(tab_idx) {
        for (i, def) in tab.blocks.iter().enumerate() {
            let bi = 100 + i;
            let block = sk
                .inline
                .get(&def.id)
                .or_else(|| def.uri.as_ref().and_then(|u| app.landing_blocks.get(u)));
            if let Some(block) = block {
                if let Some(el) = render_block(
                    app, scope, bi, &def.kind, &def.title, &def.desc, def.more, block, cx,
                ) {
                    sections.push(el);
                }
            }
        }
    }

    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(28.0))
        .children(sections)
        .into_any_element()
}
