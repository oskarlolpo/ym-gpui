//! Модули интерфейса 5.84.1 и общие визуальные примитивы (1-в-1 масштаб и графика).

pub mod account_menu;
pub mod drawers;
pub mod home;
pub mod pages;
pub mod player_bar;
pub mod queue;
pub mod scrollbar;
pub mod settings;
pub mod sidebar;
pub mod titlebar;
pub mod track_menu;
pub mod track_panel;

pub use titlebar::render_titlebar;

use crate::app::{Page, YandexMusicApp};
use crate::theme::{self, c, ca};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, Context, ElementId, ImageSource, InteractiveElement, IntoElement, ObjectFit,
    ParentElement, Pixels, Rgba, SharedString, StatefulInteractiveElement, Styled, StyledImage,
    div, img, px, svg,
};
use yamusic_core::api::landing::LCard;
use yamusic_core::api::{Card, Track, pic, pic_wide};
use yamusic_core::data::images::Ask;
use yamusic_core::fmt::group_digits;
use yamusic_core::player::{Cmd, ListKind};

/// Отрисовка оригинальной векторной иконки из sprite.svg 5.84.1.
pub fn icon(name: &str, size_px: f32, color: Rgba) -> impl IntoElement {
    svg()
        .path(SharedString::from(format!("icons/{name}.svg")))
        .size(px(size_px))
        .text_color(color)
        .flex_none()
}

pub fn resolve_cover_url(u: &str, fetch_px: u32) -> String {
    if u.contains("/get-afishanew/") {
        return format!(
            "https://{}",
            u.trim_start_matches("https://")
                .trim_start_matches("http://")
                .replace("%%", "400x400")
        );
    }
    if u.contains("%%") || !u.starts_with("http") {
        pic(u, fetch_px)
    } else {
        u.to_string()
    }
}

/// Отрисовка обложки с фоновой подгрузкой и аккуратной заглушкой.
/// Размер загрузки квантуется в `{100, 200, 400}`, чтобы плавные `scale`-анимации (например, `132 -> 139px`)
/// никогда не порождали новые ключи кэша и не вызывали мигание в серую ноту!
pub fn cover_box(
    app: &YandexMusicApp,
    url: Option<&str>,
    size_px: f32,
    radius: Pixels,
    ask: Ask,
) -> AnyElement {
    cover_box_opt(app, url, size_px, radius, Some(ask))
}

/// Отрисовка обложки с опциональной сетевой загрузкой: `ask = None` читает только готовый кэш (`peek`),
/// не ставя оффскрин-строки в очередь загрузки и исключая вытеснение видимых обложек в больших плейлистах.
pub fn cover_box_opt(
    app: &YandexMusicApp,
    url: Option<&str>,
    size_px: f32,
    radius: Pixels,
    ask: Option<Ask>,
) -> AnyElement {
    let fetch_px = if size_px <= 56.0 {
        100
    } else if size_px <= 115.0 {
        200
    } else {
        400
    };
    if let Some(u) = url.filter(|s| !s.is_empty()) {
        let full = resolve_cover_url(u, fetch_px);
        let hit = match ask {
            Some(a) => app.covers.get(&full, fetch_px, a),
            None => app.covers.peek(&full, fetch_px),
        };
        if let Some(ri) = hit {
            return img(ImageSource::Render(ri))
                .size(px(size_px))
                .object_fit(ObjectFit::Cover)
                .rounded(radius)
                .flex_none()
                .into_any_element();
        }
    }
    div()
        .size(px(size_px))
        .rounded(radius)
        .bg(c(theme::BG_ELEVATED))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .child(icon("note_s", (size_px * 0.38).clamp(14.0, 44.0), c(theme::TEXT_MUTED)))
        .into_any_element()
}

/// Формат времени с ведущим нулём (02:39 — как в оригинале 5.84.1).
pub fn format_secs(sec: f32) -> String {
    let total = sec.max(0.0) as u64;
    let mins = total / 60;
    let secs = total % 60;
    format!("{mins:02}:{secs:02}")
}

pub fn format_ms(ms: u64) -> String {
    format_secs(ms as f32 / 1000.0)
}

pub fn render_page_content(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let raw = app.anim_page_fade.clamp(0.0, 1.0);
    let eased = 1.0 - (1.0 - raw).powi(3);
    let page_el = match &app.page {
        Page::Home => home::render_home(app, cx).into_any_element(),
        Page::NonMusic => home::render_nonmusic(app, cx).into_any_element(),
        Page::Concerts => pages::render_concerts(app, cx).into_any_element(),
        Page::Search => pages::render_search(app, cx).into_any_element(),
        Page::Collection => pages::render_collection(app, cx).into_any_element(),
        Page::Likes => pages::render_likes(app, cx).into_any_element(),
        Page::Playlist { .. } => pages::render_playlist(app, cx).into_any_element(),
        Page::Album { .. } => pages::render_album(app, cx).into_any_element(),
        Page::Artist { .. } => pages::render_artist(app, cx).into_any_element(),
        Page::ArtistFamiliar { id, name } => {
            pages::render_artist_familiar(app, id, name, cx).into_any_element()
        }
        Page::History => pages::render_history(app, cx).into_any_element(),
        Page::Settings => settings::render_settings(app, cx).into_any_element(),
    };
    div()
        .flex_1()
        .min_h_0()
        .min_w_0()
        .flex()
        .flex_col()
        .opacity(eased)
        .child(page_el)
        .into_any_element()
}

/// Пара круглых кнопок навигации `<` и `>` 5.84.1 (`36×36px`, `gap: 8px`) в шапках страниц сущностей.
pub fn nav_history_arrows(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let can_back = !app.back_stack.is_empty();
    let can_fwd = !app.forward_stack.is_empty();
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-back")))
                .size(px(36.0))
                .rounded(theme::radius_pill())
                .bg(if can_back {
                    ca(0xffffff, 0x14)
                } else {
                    ca(0xffffff, 0x08)
                })
                .when(can_back, |el| {
                    el.hover(|s| s.bg(ca(0xffffff, 0x22)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.go_back();
                            cx.notify();
                        }))
                })
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(
                    "arrowLeft_xxs",
                    16.0,
                    if can_back {
                        c(theme::TEXT_PRIMARY)
                    } else {
                        ca(0xffffff, 0x38)
                    },
                )),
        )
        .child(
            div()
                .id(SharedString::from(format!("{id_prefix}-fwd")))
                .size(px(36.0))
                .rounded(theme::radius_pill())
                .bg(if can_fwd {
                    ca(0xffffff, 0x14)
                } else {
                    ca(0xffffff, 0x08)
                })
                .when(can_fwd, |el| {
                    el.hover(|s| s.bg(ca(0xffffff, 0x22)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.go_forward();
                            cx.notify();
                        }))
                })
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(icon(
                    "arrowRight_xxs",
                    16.0,
                    if can_fwd {
                        c(theme::TEXT_PRIMARY)
                    } else {
                        ca(0xffffff, 0x38)
                    },
                )),
        )
        .into_any_element()
}

/// Круглая кнопка «Назад» 5.84.1 (`36×36px`, `rgba(255,255,255,0.08)`, `arrowLeft_xxs`),
/// единая для подстраниц `Settings`, `Playlist`, `Album`, `Artist`, `Likes`, `History`, `Concerts`.
pub fn back_circle_btn(
    id: impl Into<ElementId>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    div()
        .id(id.into())
        .size(px(36.0))
        .rounded(theme::radius_pill())
        .bg(ca(0xffffff, 0x14))
        .hover(|s| s.bg(ca(0xffffff, 0x22)))
        .cursor_pointer()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .on_click(cx.listener(|this, _, _, cx| {
            this.go_back();
            cx.notify();
        }))
        .child(icon("arrowLeft_xxs", 16.0, c(theme::TEXT_PRIMARY)))
        .into_any_element()
}

/// Заголовок подстраницы с круглой кнопкой «Назад» 36×36 слева.
pub fn subpage_header(
    id: impl Into<ElementId>,
    title: impl Into<SharedString>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(14.0))
        .mb(px(6.0))
        .child(back_circle_btn(id, cx))
        .child(
            div()
                .font_family(theme::FONT_HEADLINE)
                .text_size(px(theme::TEXT_VIBE_M))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(theme::TEXT_PRIMARY))
                .child(title.into()),
        )
        .into_any_element()
}

/// Крупный заголовок страницы 5.84.1 (YS Music Headline 34px Bold, `#e6e6e6`).
pub fn page_header(title: impl Into<SharedString>, subtitle: Option<AnyElement>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .mb(px(20.0))
        .child(
            div()
                .font_family(theme::FONT_HEADLINE)
                .text_size(px(theme::TEXT_VIBE_M))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(theme::TEXT_PRIMARY))
                .child(title.into()),
        )
        .when_some(subtitle, |el, sub| el.child(sub))
}

/// Оригинальный iOS-style переключатель 5.84.1 (`rqUESGQ8jp3tbDawOzuG`):
/// 32×20px, radius 100px; OFF `rgba(255,255,255,0.08)` + knob `rgba(255,255,255,0.5)`;
/// ON `#ffcc33` + knob `#000000` справа.
pub fn ios_toggle(on: bool) -> AnyElement {
    div()
        .w(px(32.0))
        .h(px(20.0))
        .rounded(theme::radius_pill())
        .p(px(2.0))
        .bg(if on {
            c(theme::YELLOW)
        } else {
            theme::surface_hover()
        })
        .hover(|s| {
            s.bg(if on {
                c(theme::YELLOW_HOVER)
            } else {
                theme::surface_active()
            })
        })
        .flex()
        .flex_row()
        .items_center()
        .when(on, |el| el.justify_end())
        .flex_none()
        .child(
            div()
                .size(px(16.0))
                .rounded(theme::radius_pill())
                .bg(if on {
                    c(0x000000)
                } else {
                    ca(0xffffff, 0x80)
                }),
        )
        .into_any_element()
}

/// Единая пилюля-вкладка 5.84.1 (`TabCarousel` / `Для вас` / `Тренды` / фильтры):
/// активная — `#292929` + `#e6e6e6` bold, неактивная — прозрачная + вторичный текст.
pub fn pill_tab(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    active: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id.into())
        .h(px(34.0))
        .px(px(14.0))
        .rounded(theme::radius_pill())
        .bg(if active {
            c(theme::BG_PILL_SELECTED)
        } else {
            ca(0xffffff, 0x00)
        })
        .hover(|s| {
            s.bg(if active {
                c(theme::BG_CONTROL_DISABLED)
            } else {
                theme::surface_hover()
            })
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
            c(theme::TEXT_PRIMARY)
        } else {
            c(theme::TEXT_SECONDARY)
        })
        .on_click(on_click)
        .child(label.into())
        .into_any_element()
}

/// Единая главная жёлтая CTA-кнопка 5.84.1 (`Слушать`, `Войти`).
#[allow(dead_code)]
pub fn primary_cta_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    icon_name: Option<&'static str>,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id.into())
        .h(px(40.0))
        .px(px(22.0))
        .rounded(theme::radius_pill())
        .bg(c(theme::YELLOW))
        .hover(|s| s.bg(c(theme::YELLOW_HOVER)))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .on_click(on_click)
        .when_some(icon_name, |el, ic| el.child(icon(ic, 15.0, c(0x000000))))
        .child(
            div()
                .text_size(px(theme::TEXT_LABEL_M))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(0x000000))
                .child(label.into()),
        )
        .into_any_element()
}

/// Единая вторичная кнопка 5.84.1 (`Похожие треки`, `Моя волна по артисту`).
#[allow(dead_code)]
pub fn secondary_cta_btn(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> AnyElement {
    div()
        .id(id.into())
        .h(px(40.0))
        .px(px(18.0))
        .rounded(theme::radius_pill())
        .bg(theme::surface_hover())
        .hover(|s| s.bg(theme::surface_active()))
        .border_1()
        .border_color(theme::border_popover())
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(theme::TEXT_LABEL_M))
        .font_weight(gpui::FontWeight::MEDIUM)
        .text_color(c(theme::TEXT_PRIMARY))
        .on_click(on_click)
        .child(label.into())
        .into_any_element()
}

/// Заголовок секции 5.84.1 с опциональными стрелками прокрутки `<` `>` справа (`shelf_arrows.md`).
pub fn section_header_with_arrows(
    app: &YandexMusicApp,
    title: impl Into<SharedString>,
    more: bool,
    shelf_key: Option<String>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .mb(px(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(theme::TEXT_HEADLINE_S))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child(title.into()),
                )
                .when(more, |el| {
                    el.child(icon("arrowRight_xxs", 16.0, c(theme::TEXT_SECONDARY)))
                }),
        )
        .when_some(shelf_key, |el, key| {
            let shelf_hovered = app.hovered_shelf.as_deref() == Some(key.as_str());
            let handle = app.shelf_scroll_handle(&key);
            let cur_x = f32::from(handle.offset().x);
            let max_x = f32::from(handle.max_offset().x);
            let target_pos = app
                .shelf_scroll_anims
                .borrow()
                .get(&key)
                .map(|&(_, t)| t)
                .unwrap_or((-cur_x).max(0.0));
            let can_left = target_pos > 2.0;
            let can_right = max_x <= 1.0 || target_pos < max_x - 2.0;

            let key_l = key.clone();
            let key_r = key.clone();
            let key_h = key.clone();

            let arrow_style = |enabled: bool| -> (Rgba, Rgba, Rgba) {
                if !enabled {
                    (ca(0x000000, 0x00), ca(0xffffff, 0x20), ca(0xffffff, 0x33))
                } else {
                    (ca(0x000000, 0x24), ca(0xffffff, 0x4d), c(theme::TEXT_WHITE))
                }
            };
            let (l_bg, l_border, l_icon) = arrow_style(can_left);
            let (r_bg, r_border, r_icon) = arrow_style(can_right);

            el.child(
                div()
                    .id(SharedString::from(format!("sh-btns-{key}")))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .opacity(if shelf_hovered { 1.0 } else { 0.0 })
                    .on_hover(cx.listener(move |this, hovered, _, cx| {
                        if *hovered {
                            this.hovered_shelf = Some(key_h.clone());
                        } else if this.hovered_shelf.as_deref() == Some(key_h.as_str()) {
                            this.hovered_shelf = None;
                        }
                        cx.notify();
                    }))
                    .child(
                        div()
                            .id(SharedString::from(format!("sh-l-{key}")))
                            .size(px(36.0))
                            .rounded(theme::radius_pill())
                            .bg(l_bg)
                            .border(px(1.5))
                            .border_color(l_border)
                            .when(can_left, |d| {
                                d.hover(|s| {
                                    s.bg(ca(0xffffff, 0x18))
                                        .border_color(ca(0xffffff, 0x99))
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.scroll_shelf(&key_l, 520.0);
                                    cx.notify();
                                }))
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("arrowLeft_xxs", 16.0, l_icon)),
                    )
                    .child(
                        div()
                            .id(SharedString::from(format!("sh-r-{key}")))
                            .size(px(36.0))
                            .rounded(theme::radius_pill())
                            .bg(r_bg)
                            .border(px(1.5))
                            .border_color(r_border)
                            .when(can_right, |d| {
                                d.hover(|s| {
                                    s.bg(ca(0xffffff, 0x18))
                                        .border_color(ca(0xffffff, 0x99))
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.scroll_shelf(&key_r, -520.0);
                                    cx.notify();
                                }))
                            })
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(icon("arrowRight_xxs", 16.0, r_icon)),
                    ),
            )
        })
        .into_any_element()
}

pub fn section_header(title: impl Into<SharedString>, subtitle: Option<String>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .mb(px(14.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(
                    div()
                        .font_family(theme::FONT_HEADLINE)
                        .text_size(px(theme::TEXT_HEADLINE_S))
                        .font_weight(gpui::FontWeight::BOLD)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .child(title.into()),
                )
                .child(icon("arrowRight_xxs", 16.0, c(theme::TEXT_SECONDARY))),
        )
        .when_some(subtitle, |el, sub| {
            el.child(
                div()
                    .text_size(px(theme::TEXT_LABEL_S))
                    .text_color(c(theme::TEXT_SECONDARY))
                    .child(sub),
            )
        })
}

/// Горизонтальная полка с привязкой к ScrollHandle (для плавных стрелок `<` `>`).
/// `.restrict_scroll_to_axis()` гарантирует, что вертикальное колесо мыши крутит страницу вниз,
/// а НЕ уводит полку вбок (вбок листают кнопки `<` `>` или реальный горизонтальный скролл).
pub fn shelf(
    app: &YandexMusicApp,
    key: &str,
    items: Vec<AnyElement>,
) -> AnyElement {
    let handle = app.shelf_scroll_handle(key);
    div()
        .id(ElementId::Name(SharedString::from(format!("shelf-{key}"))))
        .w_full()
        .min_w_0()
        .overflow_x_scroll()
        .restrict_scroll_to_axis()
        .track_scroll(&handle)
        .flex()
        .flex_row()
        .gap(px(16.0))
        .py(px(4.0))
        .pr(px(24.0))
        .children(items)
        .into_any_element()
}

/// Строка трека 1-в-1 со скриншотом 5.84.1 (`HorizontalCardContainer_root`, 56px):
/// обложка 44×44 (или номер трека `1, 2, 3...` на странице альбома), индивидуально кликабельные артисты,
/// оригинальная иконка `exclamation_xxs`, сердечко, hover `...` и время `02:39`.
/// `all_tracks` передаётся через `Arc`, чтобы рендер списка из сотен треков не клонировал вектор на каждую строку.
#[allow(clippy::too_many_arguments)]
pub fn track_row(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    track: &Track,
    list_kind: ListKind,
    list_id: String,
    list_title: String,
    all_tracks: std::sync::Arc<Vec<Track>>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    track_row_inner(
        app,
        id_prefix,
        index,
        index,
        None,
        true,
        track,
        list_kind,
        list_id,
        list_title,
        all_tracks,
        cx,
    )
}

/// Строка трека с отдельным уникальным `id_key` (для группированных списков вроде «История»,
/// где GPUI ElementId должен быть уникален между группами, а `track_index` — реальный индекс в `all_tracks`).
#[allow(clippy::too_many_arguments)]
pub fn track_row_with_id(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    id_key: usize,
    track_index: usize,
    track: &Track,
    list_kind: ListKind,
    list_id: String,
    list_title: String,
    all_tracks: std::sync::Arc<Vec<Track>>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    track_row_inner(
        app,
        id_prefix,
        id_key,
        track_index,
        None,
        true,
        track,
        list_kind,
        list_id,
        list_title,
        all_tracks,
        cx,
    )
}

/// Строка трека с управлением сетевой загрузкой обложки (`fetch_cover = false` для строк далеко вне экрана,
/// исключает переполнение очереди `Loader` и мигание обложек в «Мне нравится» и больших плейлистах).
#[allow(clippy::too_many_arguments)]
pub fn track_row_lazy(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    fetch_cover: bool,
    track: &Track,
    list_kind: ListKind,
    list_id: String,
    list_title: String,
    all_tracks: std::sync::Arc<Vec<Track>>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    track_row_inner(
        app,
        id_prefix,
        index,
        index,
        None,
        fetch_cover,
        track,
        list_kind,
        list_id,
        list_title,
        all_tracks,
        cx,
    )
}

/// Строка трека альбома (`TrackAlbum_root`): слева номер трека (`1, 2, 3...`) вместо повторяющейся обложки,
/// который при наведении или воспроизведении превращается в белую круглую кнопку Play/Pause.
#[allow(clippy::too_many_arguments)]
pub fn track_row_numbered(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    track_number: usize,
    track: &Track,
    list_kind: ListKind,
    list_id: String,
    list_title: String,
    all_tracks: std::sync::Arc<Vec<Track>>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    track_row_inner(
        app,
        id_prefix,
        index,
        index,
        Some(track_number),
        false,
        track,
        list_kind,
        list_id,
        list_title,
        all_tracks,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
fn track_row_inner(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    id_key: usize,
    track_index: usize,
    track_number: Option<usize>,
    fetch_cover: bool,
    track: &Track,
    list_kind: ListKind,
    list_id: String,
    list_title: String,
    all_tracks: std::sync::Arc<Vec<Track>>,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let is_current = app
        .state
        .track
        .as_ref()
        .is_some_and(|cur| cur.id == track.id);
    let is_playing = is_current && app.state.playing;
    let is_liked = app.player.is_liked(&track.id);
    let cover_url = track.cover_url(100);
    let track_for_like = track.clone();

    let row_key = format!("{id_prefix}-{id_key}");
    let row_hovered = app.hovered_track_row.as_deref() == Some(row_key.as_str());
    let row_key_hover = row_key.clone();
    div()
        .id((id_prefix, id_key))
        .h(px(56.0))
        .w_full()
        .px(px(8.0))
        .rounded(theme::radius_m())
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .when(is_current, |el| el.bg(ca(0xffffff, 0x12)))
        .hover(|s| s.bg(theme::surface_hover()))
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.hovered_track_row = Some(row_key_hover.clone());
            } else if this.hovered_track_row.as_deref() == Some(row_key_hover.as_str()) {
                this.hovered_track_row = None;
            }
            cx.notify();
        }))
        .cursor_pointer()
        .on_click(cx.listener(move |this, _, _, cx| {
            if is_current {
                this.player.send(Cmd::PlayPause);
            } else {
                this.play_tracks(
                    list_kind,
                    list_id.clone(),
                    list_title.clone(),
                    (*all_tracks).clone(),
                    track_index,
                );
            }
            cx.notify();
        }))
        // Левый слот: либо номер трека `TrackAlbum` (`36px`), либо обложка `44×44` с hover Play/Pause
        .child(if let Some(num) = track_number {
            div()
                .w(px(36.0))
                .h(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(if is_current || row_hovered {
                    div()
                        .size(px(30.0))
                        .rounded(px(15.0))
                        .bg(c(theme::TEXT_WHITE))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .when(!(is_current && is_playing), |d| d.pl(px(1.5)))
                                .child(icon(
                                    if is_current && is_playing {
                                        "pause_m"
                                    } else {
                                        "play_m"
                                    },
                                    13.0,
                                    c(0x121212),
                                )),
                        )
                        .into_any_element()
                } else {
                    div()
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(c(theme::TEXT_SECONDARY))
                        .child(num.to_string())
                        .into_any_element()
                })
                .into_any_element()
        } else {
            div()
                .relative()
                .size(px(44.0))
                .flex_none()
                .child(cover_box_opt(
                    app,
                    cover_url.as_deref(),
                    44.0,
                    theme::radius_s(),
                    if fetch_cover { Some(Ask::Shown) } else { None },
                ))
                .when(is_current || row_hovered, |el| {
                    el.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(theme::radius_s())
                            .bg(ca(0x000000, 0x70))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .size(px(28.0))
                                    .rounded(px(14.0))
                                    .bg(c(theme::TEXT_WHITE))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        div()
                                            .when(!(is_current && is_playing), |d| d.pl(px(1.5)))
                                            .child(icon(
                                                if is_current && is_playing {
                                                    "pause_m"
                                                } else {
                                                    "play_m"
                                                },
                                                13.0,
                                                c(0x121212),
                                            )),
                                    ),
                            ),
                    )
                })
                .into_any_element()
        })
        // Название + версия + explicit_xxs + индивидуально кликабельные артисты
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
                                .text_size(px(14.5))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(if is_current {
                                    c(theme::YELLOW)
                                } else {
                                    c(theme::TEXT_WHITE)
                                })
                                .truncate()
                                .child(track.title.clone()),
                        )
                        .when(!track.version.is_empty(), |el| {
                            el.child(
                                div()
                                    .text_size(px(13.5))
                                    .text_color(c(theme::TEXT_SECONDARY))
                                    .truncate()
                                    .child(track.version.clone()),
                            )
                        })
                        .when(track.explicit, |el| {
                            el.child(icon("exclamation_xxs", 14.0, c(theme::TEXT_SECONDARY)))
                        }),
                )
                .child(if track.artist_list.is_empty() {
                    div()
                        .text_size(px(13.0))
                        .text_color(c(theme::TEXT_SECONDARY))
                        .truncate()
                        .child(track.artists.clone())
                        .into_any_element()
                } else {
                    let count = track.artist_list.len();
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .min_w_0()
                        .overflow_hidden()
                        .children(track.artist_list.iter().enumerate().map(|(ai, art)| {
                            let aid = art.id.clone();
                            let name = art.name.clone();
                            let comma = if ai + 1 < count { ", " } else { "" };
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .flex_none()
                                .child(
                                    div()
                                        .id((
                                            SharedString::from(format!(
                                                "{id_prefix}-art-{id_key}-{ai}"
                                            )),
                                            ai,
                                        ))
                                        .text_size(px(13.0))
                                        .text_color(c(theme::TEXT_SECONDARY))
                                        .hover(|s| s.text_color(c(theme::TEXT_WHITE)))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            cx.stop_propagation();
                                            this.navigate(Page::Artist { id: aid.clone() });
                                            cx.notify();
                                        }))
                                        .child(name),
                                )
                                .when(!comma.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(px(13.0))
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .child(comma),
                                    )
                                })
                        }))
                        .into_any_element()
                }),
        )
        // Сердечко в стиле 5.84.1 (нейтрально-серое заполненное, как на скриншоте Коллекции)
        .child(
            div()
                .id((SharedString::from(format!("{id_prefix}-like")), id_key))
                .size(px(32.0))
                .rounded(px(16.0))
                .flex()
                .items_center()
                .justify_center()
                .hover(|s| s.bg(theme::surface_active()))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    let was_liked = this.player.is_liked(&track_for_like.id);
                    this.player
                        .send(Cmd::LikeTrack(track_for_like.clone(), None));
                    this.notify_track_like(&track_for_like, !was_liked);
                    cx.notify();
                }))
                .child(icon(
                    if is_liked { "liked_xxs" } else { "like_xxs" },
                    16.0,
                    if is_liked {
                        c(theme::TEXT_SECONDARY)
                    } else {
                        c(theme::TEXT_MUTED)
                    },
                )),
        )
        // Кнопка `...` (контекстное меню трека — появляется при наведении 1-в-1 со скрином Коллекции!)
        .when(row_hovered, |el| {
            let trk_menu = track.clone();
            el.child(
                div()
                    .id((SharedString::from(format!("{id_prefix}-more")), id_key))
                    .size(px(30.0))
                    .rounded(px(15.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .hover(|s| s.bg(theme::surface_active()))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        cx.stop_propagation();
                        this.row_menu_track = Some(trk_menu.clone());
                        cx.notify();
                    }))
                    .child(icon("more_xxs", 16.0, c(theme::TEXT_SECONDARY))),
            )
        })
        // Длительность `02:39`
        .child(
            div()
                .w(px(46.0))
                .text_right()
                .text_size(px(13.0))
                .text_color(c(theme::TEXT_SECONDARY))
                .child(format_ms(track.duration_ms)),
        )
        .into_any_element()
}

/// Двухколоночная полка по 4 трека в колонке (как «Мне нравится» и «Мой 2026» на скриншоте Коллекции!).
#[allow(clippy::too_many_arguments)]
pub fn track_columns_shelf(
    app: &YandexMusicApp,
    shelf_key: &str,
    id_prefix: &'static str,
    tracks: &[Track],
    list_kind: ListKind,
    list_id: String,
    list_title: String,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let all = std::sync::Arc::new(tracks.to_vec());
    let cols: Vec<AnyElement> = tracks
        .chunks(4)
        .take(4)
        .enumerate()
        .map(|(ci, chunk)| {
            div()
                .w(px(560.0))
                .flex_none()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .children(chunk.iter().enumerate().map(|(ti, t)| {
                    track_row(
                        app,
                        id_prefix,
                        ci * 4 + ti,
                        t,
                        list_kind,
                        list_id.clone(),
                        list_title.clone(),
                        all.clone(),
                        cx,
                    )
                }))
                .into_any_element()
        })
        .collect();
    shelf(app, shelf_key, cols)
}

/// Карточка 5.84.1 в реальном масштабе 204×204 + счётчик лайков `♡ 231 390`.
pub fn card_tile(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    card: &Card,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    render_card_raw(
        app,
        id_prefix,
        index,
        &card.title,
        if !card.subtitle.is_empty() {
            &card.subtitle
        } else {
            &card.year
        },
        card.covers.first().map(String::as_str),
        card.round,
        card.likes,
        &card.target,
        cx,
    )
}

pub fn lcard_tile(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    card: &LCard,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    render_card_raw(
        app,
        id_prefix,
        index,
        &card.title,
        if !card.subtitle.is_empty() {
            &card.subtitle
        } else {
            &card.sub2
        },
        card.covers.first().map(String::as_str),
        card.round,
        card.likes,
        &card.target,
        cx,
    )
}

#[allow(clippy::too_many_arguments)]
fn render_card_raw(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    title: &str,
    subtitle: &str,
    cover_url: Option<&str>,
    round: bool,
    likes: Option<u64>,
    target: &str,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let target_owned = target.to_string();
    let target_play = target.to_string();
    let target_pin = target.to_string();
    let target_trailer = target.to_string();
    let target_like = target.to_string();
    let target_more = target.to_string();
    let title_more = title.to_string();
    let subtitle_more = subtitle.to_string();
    let cover_more = cover_url.map(String::from);
    let title_play = title.to_string();
    let title_trailer = title.to_string();
    let cover_size = 204.0;
    let radius = if round {
        px(cover_size * 0.5)
    } else {
        theme::radius_m()
    };
    let card_key = format!("{id_prefix}-{index}");
    let hover_t = app
        .anim_card_hovers
        .get(&card_key)
        .copied()
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    let card_key_hover = card_key.clone();
    let is_pinned = app.is_target_pinned(target);
    let is_liked = app.liked_entities.contains(target);
    let supports_entity_actions = target.starts_with("playlist:")
        || target.starts_with("album:")
        || target.starts_with("artist:");
    let overlay_pad = if round { 22.0 } else { 10.0 };

    div()
        .id((id_prefix, index))
        .w(px(cover_size))
        .min_w_0()
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.hovered_card = Some(card_key_hover.clone());
                this.anim_card_hovers.entry(card_key_hover.clone()).or_insert(0.0);
            } else if this.hovered_card.as_deref() == Some(card_key_hover.as_str()) {
                this.hovered_card = None;
            }
            cx.notify();
        }))
        .cursor_pointer()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .flex_none()
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_target(&target_owned);
            cx.notify();
        }))
        .child(
            div()
                .relative()
                .size(px(cover_size))
                .child(cover_box(app, cover_url, cover_size, radius, Ask::Shown))
                // Оверлей `EntityCardControls` 1-в-1 с 5.84.1 (`media_1798525080603_bc108fda.png`):
                // правый верх: Pin; левый низ: Trailer над белой Play `44px`; правый низ: `...` + `♡`.
                .when(hover_t > 0.01, |el| {
                    el.child(
                        div()
                            .absolute()
                            .inset_0()
                            .rounded(radius)
                            .opacity(hover_t)
                            .bg(ca(0x000000, 0x6a))
                            .p(px(overlay_pad))
                            .flex()
                            .flex_col()
                            .justify_between()
                            // Верхний ряд: кнопка Закрепить (`pin`) справа сверху
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .justify_end()
                                    .when(supports_entity_actions, |row| {
                                        row.child(
                                            div()
                                                .id((
                                                    SharedString::from(format!("{id_prefix}-pin")),
                                                    index,
                                                ))
                                                .size(px(36.0))
                                                .rounded(px(18.0))
                                                .bg(ca(0x141414, 0xc4))
                                                .hover(|s| s.bg(ca(0x282828, 0xe8)))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .cursor_pointer()
                                                .on_click(cx.listener(move |this, _, _, cx| {
                                                    cx.stop_propagation();
                                                    this.toggle_pin_target(&target_pin);
                                                    cx.notify();
                                                }))
                                                .child(icon(
                                                    if is_pinned {
                                                        "pin_filled_xxs"
                                                    } else {
                                                        "pin_xxs"
                                                    },
                                                    16.0,
                                                    c(theme::TEXT_WHITE),
                                                )),
                                        )
                                    }),
                            )
                            // Нижний ряд: слева [Trailer над белой Play 44px], справа [`...` + `♡`]
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .items_end()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(px(8.0))
                                            .when(supports_entity_actions, |col| {
                                                col.child(
                                                    div()
                                                        .id((
                                                            SharedString::from(format!(
                                                                "{id_prefix}-trl"
                                                            )),
                                                            index,
                                                        ))
                                                        .size(px(36.0))
                                                        .rounded(px(18.0))
                                                        .bg(ca(0x141414, 0xc4))
                                                        .hover(|s| s.bg(ca(0x282828, 0xe8)))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                cx.stop_propagation();
                                                                this.start_entity_trailer(
                                                                    &target_trailer,
                                                                    &title_trailer,
                                                                );
                                                                cx.notify();
                                                            },
                                                        ))
                                                        .child(icon(
                                                            "trailer_xxs",
                                                            16.0,
                                                            c(theme::TEXT_WHITE),
                                                        )),
                                                )
                                            })
                                            .child(
                                                div()
                                                    .id((
                                                        SharedString::from(format!(
                                                            "{id_prefix}-play"
                                                        )),
                                                        index,
                                                    ))
                                                    .size(px(44.0))
                                                    .rounded(px(22.0))
                                                    .bg(c(0xe6e6e6))
                                                    .hover(|s| s.bg(c(0xffffff)))
                                                    .flex()
                                                    .items_center()
                                                    .justify_center()
                                                    .pl(px(2.0))
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            cx.stop_propagation();
                                                            this.play_target(
                                                                &target_play,
                                                                &title_play,
                                                            );
                                                            cx.notify();
                                                        },
                                                    ))
                                                    .child(icon("play_m", 18.0, c(0x141414))),
                                            ),
                                    )
                                    .when(supports_entity_actions, |row| {
                                        row.child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(8.0))
                                                .child(
                                                    div()
                                                        .id((
                                                            SharedString::from(format!(
                                                                "{id_prefix}-more"
                                                            )),
                                                            index,
                                                        ))
                                                        .size(px(36.0))
                                                        .rounded(px(18.0))
                                                        .bg(ca(0x141414, 0xc4))
                                                        .hover(|s| s.bg(ca(0x282828, 0xe8)))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                cx.stop_propagation();
                                                                this.entity_menu = Some(
                                                                    crate::app::EntityMenuTarget {
                                                                        title: title_more.clone(),
                                                                        subtitle: subtitle_more
                                                                            .clone(),
                                                                        cover: cover_more.clone(),
                                                                        target: target_more.clone(),
                                                                        round,
                                                                    },
                                                                );
                                                                cx.notify();
                                                            },
                                                        ))
                                                        .child(icon(
                                                            "more_xxs",
                                                            16.0,
                                                            c(theme::TEXT_WHITE),
                                                        )),
                                                )
                                                .child(
                                                    div()
                                                        .id((
                                                            SharedString::from(format!(
                                                                "{id_prefix}-like"
                                                            )),
                                                            index,
                                                        ))
                                                        .size(px(36.0))
                                                        .rounded(px(18.0))
                                                        .bg(ca(0x141414, 0xc4))
                                                        .hover(|s| s.bg(ca(0x282828, 0xe8)))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            move |this, _, _, cx| {
                                                                cx.stop_propagation();
                                                                this.toggle_like_entity(
                                                                    &target_like,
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
                                                            c(theme::TEXT_WHITE),
                                                        )),
                                                ),
                                        )
                                    }),
                            ),
                    )
                }),
        )
        .child(
            div()
                .w_full()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .when(round, |el| el.items_center())
                .child(
                    div()
                        .w_full()
                        .text_size(px(14.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(c(theme::TEXT_PRIMARY))
                        .truncate()
                        .child(title.to_string()),
                )
                .when(!subtitle.is_empty(), |el| {
                    el.child(
                        div()
                            .w_full()
                            .text_size(px(13.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .truncate()
                            .child(subtitle.to_string()),
                    )
                })
                .when_some(likes.filter(|&n| n > 0), |el, n| {
                    el.child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(5.0))
                            .text_size(px(13.0))
                            .text_color(c(theme::TEXT_SECONDARY))
                            .child(icon("like_xxs", 14.0, c(theme::TEXT_SECONDARY)))
                            .child(group_digits(n)),
                    )
                }),
        )
        .into_any_element()
}

static PENDING_DROP_BANNERS: std::sync::OnceLock<
    std::sync::Mutex<Vec<std::sync::Arc<gpui::RenderImage>>>,
> = std::sync::OnceLock::new();

pub fn take_dropped_wave_banners() -> Vec<std::sync::Arc<gpui::RenderImage>> {
    PENDING_DROP_BANNERS
        .get_or_init(|| std::sync::Mutex::new(Vec::new()))
        .lock()
        .map(|mut v| std::mem::take(&mut *v))
        .unwrap_or_default()
}

/// Запечённый 2× HiDPI фон карточки `SETS_BY_WAVES` (`ai_set_card.md`):
/// точная формула W3C `mix-blend-mode: luminosity` (`SetLum(bg, Lum(img))`) + 50% микс с фоном
/// + сглаженная альфа-маска всех 4 скруглённых углов `radius` (гарантирует 0% квадратного вылета!).
pub fn wave_banner_render_image(
    app: &YandexMusicApp,
    url: Option<&str>,
    bg_hex: u32,
    w: u32,
    h: u32,
    radius: f32,
) -> Option<std::sync::Arc<gpui::RenderImage>> {
    use image::{Frame, RgbaImage};
    use smallvec::smallvec;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex, OnceLock};

    type BannerKey = (String, u32, u32, u32);
    static CACHE: OnceLock<Mutex<HashMap<BannerKey, Arc<gpui::RenderImage>>>> = OnceLock::new();

    let u = url.filter(|s| !s.is_empty())?;
    let full = pic_wide(u);
    let key = (full.clone(), bg_hex, w, h);

    if let Some(hit) = CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()
        .and_then(|m| m.get(&key).cloned())
    {
        return Some(hit);
    }

    let src = app.covers.get(&full, 400, Ask::Shown)?;
    let src_size = src.size(0);
    let sw = src_size.width.0.max(1) as usize;
    let sh = src_size.height.0.max(1) as usize;
    let src_bytes = src.as_bytes(0)?;
    if src_bytes.len() < sw * sh * 4 {
        return None;
    }

    // 2× HiDPI для бритвенно-чётких 16px скруглённых углов
    let scale = 2u32;
    let bw = w * scale;
    let bh = h * scale;
    let rad = radius * scale as f32;

    let bg_r = ((bg_hex >> 16) & 0xff) as f32 / 255.0;
    let bg_g = ((bg_hex >> 8) & 0xff) as f32 / 255.0;
    let bg_b = (bg_hex & 0xff) as f32 / 255.0;
    let bg_lum = 0.299 * bg_r + 0.587 * bg_g + 0.114 * bg_b;

    // Aspect-correct center-crop (`ObjectFit::Cover`)
    let dst_aspect = bw as f32 / bh as f32;
    let src_aspect = sw as f32 / sh as f32;
    let (crop_x, crop_y, crop_w, crop_h) = if src_aspect > dst_aspect {
        let cw = sh as f32 * dst_aspect;
        ((sw as f32 - cw) * 0.5, 0.0, cw, sh as f32)
    } else {
        let ch = sw as f32 / dst_aspect;
        (0.0, (sh as f32 - ch) * 0.5, sw as f32, ch)
    };

    let mut out = RgbaImage::new(bw, bh);
    let half_w = bw as f32 * 0.5;
    let half_h = bh as f32 * 0.5;
    let inner_w = half_w - rad;
    let inner_h = half_h - rad;

    for y in 0..bh {
        let py = y as f32 + 0.5;
        let dy = (py - half_h).abs() - inner_h;
        let sy = ((crop_y + (y as f32 / bh as f32) * crop_h) as usize).min(sh - 1);
        for x in 0..bw {
            let px = x as f32 + 0.5;
            let dx = (px - half_w).abs() - inner_w;
            // Signed distance к скруглённому прямоугольнику
            let dist = if dx > 0.0 && dy > 0.0 {
                (dx * dx + dy * dy).sqrt() - rad
            } else {
                dx.max(dy) - rad
            };
            let alpha = (0.5 - dist).clamp(0.0, 1.0);
            if alpha <= 0.001 {
                out.put_pixel(x, y, image::Rgba([0, 0, 0, 0]));
                continue;
            }

            let sx = ((crop_x + (x as f32 / bw as f32) * crop_w) as usize).min(sw - 1);
            let idx = (sy * sw + sx) * 4;
            // GPUI RenderImage хранит BGRA
            let sb = src_bytes[idx] as f32 / 255.0;
            let sg = src_bytes[idx + 1] as f32 / 255.0;
            let sr = src_bytes[idx + 2] as f32 / 255.0;

            // W3C `SetLum(bg, Lum(src))`
            let s_lum = 0.299 * sr + 0.587 * sg + 0.114 * sb;
            let d = s_lum - bg_lum;
            let (mut r, mut g, mut b) = (bg_r + d, bg_g + d, bg_b + d);
            let l = s_lum;
            let n = r.min(g).min(b);
            let x_max = r.max(g).max(b);
            if n < 0.0 {
                let denom = (l - n).max(1e-5);
                r = l + ((r - l) * l) / denom;
                g = l + ((g - l) * l) / denom;
                b = l + ((b - l) * l) / denom;
            }
            if x_max > 1.0 {
                let denom = (x_max - l).max(1e-5);
                r = l + ((r - l) * (1.0 - l)) / denom;
                g = l + ((g - l) * (1.0 - l)) / denom;
                b = l + ((b - l) * (1.0 - l)) / denom;
            }

            // 50% mix (`opacity: 0.5`) + лёгкий scrim 0.92 для контраста текста
            let fr = ((bg_r * 0.5 + r * 0.5) * 0.92).clamp(0.0, 1.0);
            let fg = ((bg_g * 0.5 + g * 0.5) * 0.92).clamp(0.0, 1.0);
            let fb = ((bg_b * 0.5 + b * 0.5) * 0.92).clamp(0.0, 1.0);

            // Запись в формате BGRA для GPUI RenderImage
            out.put_pixel(
                x,
                y,
                image::Rgba([
                    (fb * 255.0 + 0.5) as u8,
                    (fg * 255.0 + 0.5) as u8,
                    (fr * 255.0 + 0.5) as u8,
                    (alpha * 255.0 + 0.5) as u8,
                ]),
            );
        }
    }

    let ri = Arc::new(gpui::RenderImage::new(smallvec![Frame::new(out)]));
    if let Ok(mut guard) = CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        if guard.len() > 48 {
            let drained: Vec<_> = guard.drain().map(|(_, v)| v).collect();
            if let Ok(mut drop_q) = PENDING_DROP_BANNERS
                .get_or_init(|| Mutex::new(Vec::new()))
                .lock()
            {
                drop_q.extend(drained);
            }
        }
        if let Some(prev) = guard.insert(key, ri.clone()) {
            if let Ok(mut drop_q) = PENDING_DROP_BANNERS
                .get_or_init(|| Mutex::new(Vec::new()))
                .lock()
            {
                drop_q.push(prev);
            }
        }
    }
    Some(ri)
}

/// Широкая обложка (промо «Актуальное» и концерты): заполняет прямоугольник без искажений.
pub fn wide_cover_box(
    app: &YandexMusicApp,
    url: Option<&str>,
    w: f32,
    h: f32,
    radius: Pixels,
    ask: Ask,
) -> AnyElement {
    if let Some(u) = url.filter(|s| !s.is_empty()) {
        let full = if u.contains("/get-afishanew/") {
            format!(
                "https://{}",
                u.trim_start_matches("https://")
                    .trim_start_matches("http://")
                    .replace("%%", "400x400")
            )
        } else {
            pic_wide(u)
        };
        if let Some(ri) = app.covers.get(&full, 400, ask) {
            return img(ImageSource::Render(ri))
                .w(px(w))
                .h(px(h))
                .object_fit(ObjectFit::Cover)
                .rounded(radius)
                .flex_none()
                .into_any_element();
        }
    }
    div()
        .w(px(w))
        .h(px(h))
        .rounded(radius)
        .bg(c(theme::BG_ELEVATED))
        .flex_none()
        .into_any_element()
}

pub(crate) fn sample_cover_tint(app: &YandexMusicApp, url: Option<&str>, fetch_px: u32) -> u32 {
    use std::collections::HashMap;
    use std::sync::{Mutex, OnceLock};
    static TINT_CACHE: OnceLock<Mutex<HashMap<String, u32>>> = OnceLock::new();

    let Some(u) = url.filter(|s| !s.is_empty()) else {
        return 0x3a3a3a;
    };
    let full = resolve_cover_url(u, fetch_px);
    if let Some(hit) = TINT_CACHE
        .get_or_init(|| Mutex::new(HashMap::new()))
        .lock()
        .ok()
        .and_then(|m| m.get(&full).copied())
    {
        return hit;
    }
    let Some(img) = app.covers.get(&full, fetch_px, Ask::Shown) else {
        return 0x3a3a3a;
    };
    let sz = img.size(0);
    let w = sz.width.0.max(1) as usize;
    let h = sz.height.0.max(1) as usize;
    let Some(bytes) = img.as_bytes(0) else {
        return 0x3a3a3a;
    };
    if bytes.len() < w * h * 4 {
        return 0x3a3a3a;
    }
    let mut rs = 0u64;
    let mut gs = 0u64;
    let mut bs = 0u64;
    let mut n = 0u64;
    for gy in 0..6usize {
        let y = (gy * h + h / 2) / 6;
        for gx in 0..6usize {
            let x = (gx * w + w / 2) / 6;
            let idx = (y.min(h - 1) * w + x.min(w - 1)) * 4;
            let b = bytes[idx] as u64;
            let g = bytes[idx + 1] as u64;
            let r = bytes[idx + 2] as u64;
            if r + g + b > 36 {
                rs += r;
                gs += g;
                bs += b;
                n += 1;
            }
        }
    }
    if n == 0 {
        return 0x3a3a3a;
    }
    let color = (((rs / n) as u32) << 16) | (((gs / n) as u32) << 8) | ((bs / n) as u32);
    if let Ok(mut m) = TINT_CACHE.get_or_init(|| Mutex::new(HashMap::new())).lock() {
        if m.len() > 128 {
            m.clear();
        }
        m.insert(full, color);
    }
    color
}

/// Карточка «Подборки музыки» 5.84.1 (`MixesGridMixCard_root__HHE7z` + `MixesGridMixCard_plate__ONH3P`):
/// - Ячейка `176px` с воздушными отступами (как в оригинале `width: 60%` для `plate`).
/// - Корешок `subcover` сверху (`height: 8px`, `width: calc(100% - 16px)`, цвет из `card.bg` с 50% opacity).
/// - Плавное 60 FPS увеличение `plate` на `1.05×` при наведении (`transform: scale(1.05)`, `0.3s ease-in-out`).
#[allow(clippy::too_many_arguments)]
pub fn mix_card_tile(
    app: &YandexMusicApp,
    id_prefix: &'static str,
    index: usize,
    title: &str,
    cover: Option<&str>,
    bg: Option<[u8; 3]>,
    target: &str,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let target_owned = target.to_string();
    let mix_key = format!("{id_prefix}-{index}");
    let scale_t = app
        .anim_mix_scales
        .get(&mix_key)
        .copied()
        .unwrap_or(0.0)
        .clamp(0.0, 1.0);
    let mix_key_hover = mix_key.clone();

    let base_sz = 132.0_f32;
    let cover_sz = base_sz * (1.0 + 0.05 * scale_t);
    let sub_h = 8.0 * (1.0 + 0.05 * scale_t);
    let sub_inset = 8.0 * (1.0 + 0.05 * scale_t);
    let tint = bg
        .map(|[r, g, b]| (u32::from(r) << 16) | (u32::from(g) << 8) | u32::from(b))
        .unwrap_or_else(|| sample_cover_tint(app, cover, 400));

    div()
        .id((id_prefix, index))
        .w(px(176.0))
        .flex_none()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.0))
        .cursor_pointer()
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.hovered_mix_card = Some(mix_key_hover.clone());
                this.anim_mix_scales.entry(mix_key_hover.clone()).or_insert(0.0);
            } else if this.hovered_mix_card.as_deref() == Some(mix_key_hover.as_str()) {
                this.hovered_mix_card = None;
            }
            cx.notify();
        }))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_target(&target_owned);
            cx.notify();
        }))
        // Фиксированный слот 152×152, чтобы плавное scale(1.05) происходило от центра без сдвига соседей!
        .child(
            div()
                .size(px(152.0))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    div()
                        .relative()
                        .pt(px(sub_h))
                        .child(
                            div()
                                .absolute()
                                .top_0()
                                .left(px(sub_inset))
                                .right(px(sub_inset))
                                .h(px(sub_h))
                                .rounded_t(theme::radius_s())
                                .border_1()
                                .border_color(ca(0xffffff, 0x14))
                                .bg(ca(tint, 0x80)),
                        )
                        .child(cover_box(app, cover, cover_sz, theme::radius_s(), Ask::Shown)),
                ),
        )
        .child(
            div()
                .w_full()
                .max_w(px(172.0))
                .text_center()
                .font_family(theme::FONT_HEADLINE)
                .text_size(px(17.5))
                .line_height(px(22.0))
                .font_weight(gpui::FontWeight::BOLD)
                .text_color(c(theme::TEXT_PRIMARY))
                .child(title.to_string()),
        )
        .into_any_element()
}

/// Контекстное меню сущности (`...` на карточках и в шапках Альбома / Плейлиста / Артиста — 1-в-1 с 5.84.1).
pub fn render_entity_menu(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let Some(em) = app.entity_menu.clone() else {
        return div().into_any_element();
    };
    let is_liked = app.liked_entities.contains(&em.target);
    let is_pinned = app.is_target_pinned(&em.target);
    let t_play = em.target.clone();
    let title_play = em.title.clone();
    let t_wave = em.target.clone();
    let title_wave = em.title.clone();
    let t_like = em.target.clone();
    let t_pin = em.target.clone();
    let t_open = em.target.clone();
    let t_link = em.target.clone();
    let kind_wave_label = if em.target.starts_with("artist:") {
        "Моя волна по артисту"
    } else if em.target.starts_with("album:") {
        "Моя волна по альбому"
    } else {
        "Моя волна по плейлисту"
    };

    type ClickAction = Box<dyn Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App)>;
    let row = |id: &'static str, ic: &'static str, label: &'static str, on_click: ClickAction| {
        div()
            .id(id)
            .h(px(40.0))
            .px(px(12.0))
            .rounded(px(8.0))
            .hover(|s| s.bg(ca(0xffffff, 0x14)))
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .on_click(move |ev, w, cx| on_click(ev, w, cx))
            .child(icon(ic, 18.0, c(theme::TEXT_PRIMARY)))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(c(theme::TEXT_PRIMARY))
                    .child(label),
            )
    };

    div()
        .id("entity-menu-backdrop")
        .absolute()
        .inset_0()
        .occlude()
        .bg(ca(0x000000, 0x48))
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(|this, _, _, cx| {
                this.entity_menu = None;
                cx.notify();
            }),
        )
        .child(
            div()
                .id("entity-menu-card")
                .w(px(288.0))
                .p(px(8.0))
                .rounded(px(16.0))
                .bg(c(0x1a1a1a))
                .border_1()
                .border_color(ca(0xffffff, 0x14))
                .shadow(vec![gpui::BoxShadow {
                    color: ca(0x000000, 0x80).into(),
                    offset: gpui::point(px(0.0), px(10.0)),
                    blur_radius: px(28.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .flex()
                .flex_col()
                .gap(px(2.0))
                .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                // Мини-шапка сущности
                .child(
                    div()
                        .px(px(10.0))
                        .py(px(8.0))
                        .mb(px(4.0))
                        .border_b_1()
                        .border_color(ca(0xffffff, 0x10))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(cover_box(
                            app,
                            em.cover.as_deref(),
                            40.0,
                            if em.round { px(20.0) } else { px(6.0) },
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
                                        .text_size(px(14.0))
                                        .font_weight(gpui::FontWeight::BOLD)
                                        .text_color(c(theme::TEXT_WHITE))
                                        .truncate()
                                        .child(em.title.clone()),
                                )
                                .when(!em.subtitle.is_empty(), |d| {
                                    d.child(
                                        div()
                                            .text_size(px(12.0))
                                            .text_color(c(theme::TEXT_SECONDARY))
                                            .truncate()
                                            .child(em.subtitle.clone()),
                                    )
                                }),
                        ),
                )
                .child(row(
                    "em-play",
                    "play_xxs",
                    "Слушать",
                    Box::new(cx.listener(move |this, _, _, cx| {
                        this.entity_menu = None;
                        this.play_target(&t_play, &title_play);
                        cx.notify();
                    })),
                ))
                .child(row(
                    "em-wave",
                    "vibe_xxs",
                    kind_wave_label,
                    Box::new(cx.listener(move |this, _, _, cx| {
                        this.entity_menu = None;
                        this.start_wave_for_target(&t_wave, &title_wave);
                        cx.notify();
                    })),
                ))
                .child(row(
                    "em-like",
                    if is_liked { "liked_xxs" } else { "like_xxs" },
                    if is_liked {
                        "Убрать из «Мне нравится»"
                    } else {
                        "Нравится"
                    },
                    Box::new(cx.listener(move |this, _, _, cx| {
                        this.entity_menu = None;
                        this.toggle_like_entity(&t_like);
                        cx.notify();
                    })),
                ))
                .child(row(
                    "em-pin",
                    if is_pinned { "pin_filled_xxs" } else { "pin_xxs" },
                    if is_pinned { "Открепить" } else { "Закрепить" },
                    Box::new(cx.listener(move |this, _, _, cx| {
                        this.entity_menu = None;
                        this.toggle_pin_target(&t_pin);
                        cx.notify();
                    })),
                ))
                .child(row(
                    "em-open",
                    "arrowRight_xxs",
                    "Открыть страницу",
                    Box::new(cx.listener(move |this, _, _, cx| {
                        this.entity_menu = None;
                        this.open_target(&t_open);
                        cx.notify();
                    })),
                ))
                .child(row(
                    "em-link",
                    "link_xxs",
                    "Скопировать ссылку",
                    Box::new(cx.listener(move |this, _, _, cx| {
                        this.entity_menu = None;
                        this.copy_entity_link(&t_link, cx);
                        cx.notify();
                    })),
                )),
        )
        .into_any_element()
}
