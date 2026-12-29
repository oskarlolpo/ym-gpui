//! Поповер аккаунта (Яндекс ID `UserWidget-Dialog`) и нижний баннер оплаты Плюса (`BarBelow`)
//! 1-в-1 с Яндекс Музыкой `5.84.1` (`tools/spec/account_menu.md`).

use crate::app::{BarBelowBanner, Page, SettingsSubpage, YandexMusicApp};
use crate::theme::{self, c, ca};
use crate::ui::{cover_box, icon};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, BoxShadow, Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    PathBuilder, Rgba, StatefulInteractiveElement, Styled, canvas, div, linear_color_stop,
    linear_gradient, point, px,
};
use yamusic_core::data::images::Ask;

/// Поповер аккаунта (Яндекс ID), заякорен снизу слева над аватаром (`left: 20px`, `bottom: 92px`).
pub fn render_account_menu(
    app: &YandexMusicApp,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let login = if app.state.login.is_empty() {
        "Профиль".to_string()
    } else {
        app.state.login.clone()
    };
    let subtitle = match app.account_phone.as_deref() {
        Some(phone) if !phone.is_empty() => format!("{phone} · {login}"),
        _ => login.clone(),
    };
    let initial = login
        .chars()
        .next()
        .map(|ch| ch.to_uppercase().to_string())
        .unwrap_or_else(|| "Я".into());
    let lang_name = match app.config.lang.as_str() {
        "en" => "English",
        "kk" => "Қазақша",
        "uz" => "O‘zbekcha",
        _ => "Русский",
    };

    let plus_pill_bg = linear_gradient(
        90.0,
        linear_color_stop(c(0xff5c4d), 0.0),
        linear_color_stop(c(0x8341ef), 0.72),
    );
    let plus_ring_bg = linear_gradient(
        135.0,
        linear_color_stop(c(0xff5c4d), 0.0),
        linear_color_stop(c(0x3f68f9), 1.0),
    );
    let icon_col = c(0xe6e6e6);

    let pop_t = app.anim_account_pop.clamp(0.0, 1.0);
    let slide_y = (1.0 - pop_t) * 10.0;
    let backdrop_interactive = app.account_menu_open;

    div()
        .id("account-menu-backdrop")
        .absolute()
        .inset_0()
        .when(backdrop_interactive, |el| {
            el.occlude().on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    this.account_menu_open = false;
                    cx.notify();
                }),
            )
        })
        .child(
            div()
                .id("account-menu-card")
                .absolute()
                .bottom(px(92.0 - slide_y))
                .left(px(20.0))
                .w(px(320.0))
                .occlude()
                .opacity(pop_t)
                .rounded(px(20.0))
                .bg(c(0x1b1b1f))
                .border_1()
                .border_color(ca(0xffffff, 0x10))
                .shadow(vec![BoxShadow {
                    color: ca(0x000000, 0x4d).into(),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(12.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .flex()
                .flex_col()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                // Верхняя шапка: `Я ID` (`41×20px`) + `66×66` аватар в кольце Плюса + `×` + логин + подзаголовок
                .child(
                    div()
                        .px(px(20.0))
                        .pt(px(20.0))
                        .pb(px(12.0))
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_start()
                                .justify_between()
                                // Бейдж `Я ID` (`41×20px` — 1-в-1 с media_1798530975003)
                                .child(
                                    div()
                                        .w(px(52.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .size(px(20.0))
                                                .rounded(px(10.0))
                                                .bg(c(0xfc3f1d))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_size(px(11.5))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(c(theme::TEXT_WHITE))
                                                .child("Я"),
                                        )
                                        .child(
                                            div()
                                                .w(px(19.0))
                                                .h(px(20.0))
                                                .rounded(px(6.0))
                                                .bg(c(theme::TEXT_WHITE))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .text_size(px(10.0))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(c(0x000000))
                                                .child("ID"),
                                        ),
                                )
                                // Круглый аватар `56×56px` в `2px` градиентном кольце Плюса с `3px` тёмным зазором (`66×66` внешнее)
                                .child(
                                    div()
                                        .size(px(66.0))
                                        .rounded(px(33.0))
                                        .p(px(2.0))
                                        .when(app.state.has_plus, |el| el.bg(plus_ring_bg))
                                        .when(!app.state.has_plus, |el| el.bg(ca(0xffffff, 0x24)))
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            div()
                                                .size(px(62.0))
                                                .rounded(px(31.0))
                                                .p(px(3.0))
                                                .bg(c(0x1b1b1f))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(if let Some(av) =
                                                    app.user_avatar.as_deref()
                                                {
                                                    cover_box(
                                                        app,
                                                        Some(av),
                                                        56.0,
                                                        px(28.0),
                                                        Ask::Never,
                                                    )
                                                } else {
                                                    div()
                                                        .size(px(56.0))
                                                        .rounded(px(28.0))
                                                        .bg(c(0x2a2a30))
                                                        .flex()
                                                        .items_center()
                                                        .justify_center()
                                                        .text_size(px(20.0))
                                                        .font_weight(gpui::FontWeight::BOLD)
                                                        .text_color(c(theme::TEXT_WHITE))
                                                        .child(initial)
                                                        .into_any_element()
                                                }),
                                        ),
                                )
                                // Кнопка закрыть `×`
                                .child(
                                    div()
                                        .w(px(52.0))
                                        .flex()
                                        .justify_end()
                                        .child(
                                            div()
                                                .id("close-account-menu")
                                                .size(px(28.0))
                                                .rounded(px(14.0))
                                                .hover(|s| s.bg(ca(0xffffff, 0x14)))
                                                .cursor_pointer()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .on_click(cx.listener(|this, _, _, cx| {
                                                    this.account_menu_open = false;
                                                    cx.notify();
                                                }))
                                                .child(icon("close_xs", 16.0, icon_col)),
                                        ),
                                ),
                        )
                        // Логин (`16px` bold `#ffffff`)
                        .child(
                            div()
                                .mt(px(8.0))
                                .text_size(px(16.0))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(c(theme::TEXT_WHITE))
                                .child(login),
                        )
                        // Подзаголовок (`12.5px` `#8a8a93`)
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_size(px(12.5))
                                .text_color(c(0x8a8a93))
                                .child(subtitle),
                        )
                        // Условная пилюля «Подтвердите аккаунт >» (только если сервер сообщил о неподтверждённом аккаунте)
                        .when(app.account_unconfirmed, |el| {
                            el.child(
                                div()
                                    .id("acc-confirm-pill")
                                    .mt(px(10.0))
                                    .h(px(32.0))
                                    .px(px(14.0))
                                    .rounded(px(100.0))
                                    .bg(ca(0xff5c4d, 0x1f))
                                    .hover(|s| s.bg(ca(0xff5c4d, 0x2e)))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.account_menu_open = false;
                                        this.open_external_url("https://id.yandex.ru/security");
                                        cx.notify();
                                    }))
                                    .child(shield_icon(c(0xff6b5b)))
                                    .child(
                                        div()
                                            .text_size(px(13.0))
                                            .font_weight(gpui::FontWeight::MEDIUM)
                                            .text_color(c(0xff6b5b))
                                            .child("Подтвердите аккаунт"),
                                    )
                                    .child(icon("arrowRight_xxxs", 12.0, c(0xff6b5b))),
                            )
                        })
                        // Условная карточка «Не прошла оплата за Плюс» (только при реальном сигнале неоплаты с сервера)
                        .when_some(app.bar_below.as_ref(), |el, banner| {
                            let url = banner.url.clone();
                            el.child(
                                div()
                                    .id("acc-payment-card")
                                    .mt(px(14.0))
                                    .w_full()
                                    .h(px(112.0))
                                    .p(px(16.0))
                                    .rounded(px(16.0))
                                    .bg(c(0x2a252a))
                                    .hover(|s| s.bg(c(0x332d33)))
                                    .overflow_hidden()
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.account_menu_open = false;
                                        this.open_external_url(&url);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .w(px(176.0))
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.0))
                                            .child(
                                                div()
                                                    .text_size(px(15.0))
                                                    .line_height(px(19.0))
                                                    .font_weight(gpui::FontWeight::BOLD)
                                                    .text_color(c(0xff6b5b))
                                                    .child("Не прошла оплата за Плюс"),
                                            )
                                            .child(
                                                div()
                                                    .text_size(px(12.0))
                                                    .line_height(px(16.0))
                                                    .text_color(c(0xd46b63))
                                                    .child("Привяжите карту, чтобы подписка..."),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .w(px(92.0))
                                            .h(px(62.0))
                                            .rounded(px(10.0))
                                            .bg(c(0x3e3b42))
                                            .border_1()
                                            .border_color(ca(0xffffff, 0x18))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .text_size(px(22.0))
                                            .font_weight(gpui::FontWeight::BOLD)
                                            .text_color(c(0xff6b5b))
                                            .child("!"),
                                    ),
                            )
                        }),
                )
                // Список пунктов меню 1-в-1 (`padding: 0 8px 12px 8px`, шаг строк `44px`)
                .child(
                    div()
                        .px(px(8.0))
                        .pb(px(12.0))
                        .flex()
                        .flex_col()
                        // 1. Плюс (`56px`, градиентная пилюля `0 +`)
                        .child(
                            div()
                                .id("acc-plus")
                                .h(px(56.0))
                                .px(px(16.0))
                                .rounded(px(10.0))
                                .hover(|s| s.bg(ca(0xffffff, 0x0f)))
                                .cursor_pointer()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.account_menu_open = false;
                                    this.open_external_url("https://plus.yandex.ru");
                                    cx.notify();
                                }))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(14.0))
                                        .child(
                                            div()
                                                .size(px(20.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child(icon("plusOutlined", 20.0, icon_col)),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_col()
                                                .child(
                                                    div()
                                                        .text_size(px(14.0))
                                                        .text_color(c(theme::TEXT_WHITE))
                                                        .child("Плюс"),
                                                )
                                                .child(
                                                    div()
                                                        .text_size(px(12.0))
                                                        .text_color(ca(0xffffff, 0x80))
                                                        .child(if app.state.has_plus {
                                                            "Подписка активна"
                                                        } else {
                                                            "Яндекс Плюс"
                                                        }),
                                                ),
                                        ),
                                )
                                .child(
                                    div()
                                        .h(px(24.0))
                                        .px(px(9.0))
                                        .rounded(px(100.0))
                                        .bg(plus_pill_bg)
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .text_size(px(12.5))
                                                .font_weight(gpui::FontWeight::BOLD)
                                                .text_color(c(theme::TEXT_WHITE))
                                                .child("0"),
                                        )
                                        .child(icon("plusOutlined", 13.0, c(theme::TEXT_WHITE))),
                                ),
                        )
                        // 2. Управление аккаунтом
                        .child(account_row(
                            "acc-manage",
                            id_badge_icon(icon_col),
                            "Управление аккаунтом",
                            cx.listener(|this, _, _, cx| {
                                this.account_menu_open = false;
                                this.open_external_url("https://id.yandex.ru");
                                cx.notify();
                            }),
                        ))
                        // 3. Настройки (шестерёнка!)
                        .child(account_row(
                            "acc-settings",
                            gear_icon(icon_col),
                            "Настройки",
                            cx.listener(|this, _, _, cx| {
                                this.account_menu_open = false;
                                this.settings_subpage = SettingsSubpage::Root;
                                this.navigate(Page::Settings);
                                cx.notify();
                            }),
                        ))
                        // 4. Чат с поддержкой (контурный самолётик!)
                        .child(account_row(
                            "acc-support",
                            paper_plane_icon(icon_col),
                            "Чат с поддержкой",
                            cx.listener(|this, _, _, cx| {
                                this.account_menu_open = false;
                                this.open_external_url("https://yandex.ru/support/music/");
                                cx.notify();
                            }),
                        ))
                        // 5. Язык интерфейса (глобус!)
                        .child(account_row(
                            "acc-lang",
                            globe_icon(icon_col),
                            lang_name,
                            cx.listener(|this, _, _, cx| {
                                let next = match this.config.lang.as_str() {
                                    "ru" => "en",
                                    "en" => "kk",
                                    "kk" => "uz",
                                    _ => "ru",
                                };
                                this.config.lang = next.to_string();
                                yamusic_core::api::set_lang(next);
                                this.config.save();
                                this.toast(format!("Язык: {next}"));
                                cx.notify();
                            }),
                        ))
                        // Разделитель 1
                        .child(
                            div()
                                .mx(px(16.0))
                                .my(px(9.0))
                                .h(px(1.0))
                                .bg(ca(0xffffff, 0x14)),
                        )
                        // 6. Внешний вид (иконка монитор+телефон!)
                        .child(account_row(
                            "acc-appearance",
                            appearance_icon(icon_col),
                            "Внешний вид",
                            cx.listener(|this, _, _, cx| {
                                this.sidebar_collapsed = !this.sidebar_collapsed;
                                this.config.navbar_collapsed = this.sidebar_collapsed;
                                this.config.save();
                                cx.notify();
                            }),
                        ))
                        // Разделитель 2 (1-в-1 со скрином 4f2a9361.png!)
                        .child(
                            div()
                                .mx(px(16.0))
                                .my(px(7.0))
                                .h(px(1.0))
                                .bg(ca(0xffffff, 0x14)),
                        )
                        // 7. Сменить аккаунт (человек со стрелкой!)
                        .child(account_row(
                            "acc-logout",
                            switch_account_icon(icon_col),
                            "Сменить аккаунт",
                            cx.listener(|this, _, _, cx| {
                                this.account_menu_open = false;
                                this.logout();
                                cx.notify();
                            }),
                        )),
                ),
        )
}

/// Нижний красный баннер (`BarBelow_root__KFexT`): отображается под плеер-баром
/// ТОЛЬКО когда сервер вернул реальный сигнал о проблеме оплаты Плюса.
pub fn render_bar_below(
    banner: &BarBelowBanner,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let url = banner.url.clone();
    div()
        .id("bar-below-banner")
        .h(px(80.0))
        .w_full()
        .flex_none()
        .px(px(16.0))
        .rounded(px(12.0))
        .bg(c(banner.bg_color))
        .border_1()
        .border_color(ca(0xffffff, 0x0a))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(16.0))
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(c(0xe6e6e6))
                .child(banner.text.clone()),
        )
        .child(
            div()
                .id("bar-below-btn")
                .h(px(40.0))
                .px(px(20.0))
                .rounded(px(100.0))
                .bg(c(theme::TEXT_WHITE))
                .hover(|s| s.bg(c(0xe6e6e6)))
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(c(0x000000))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_external_url(&url);
                    cx.notify();
                }))
                .child(banner.button_label.clone()),
        )
}

fn account_row(
    id: &'static str,
    left_icon: AnyElement,
    label: &'static str,
    on_click: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .h(px(44.0))
        .px(px(16.0))
        .rounded(px(10.0))
        .hover(|s| s.bg(ca(0xffffff, 0x0f)))
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(14.0))
        .on_click(on_click)
        .child(
            div()
                .size(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .flex_none()
                .child(left_icon),
        )
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(c(0xf0f0f0))
                .child(label),
        )
}

fn id_badge_icon(col: Rgba) -> AnyElement {
    div()
        .size(px(19.0))
        .rounded(px(6.0))
        .border(px(1.5))
        .border_color(col)
        .flex()
        .items_center()
        .justify_center()
        .text_size(px(9.0))
        .font_weight(gpui::FontWeight::BOLD)
        .text_color(col)
        .child("ID")
        .into_any_element()
}

fn shield_icon(col: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let mut pb = PathBuilder::stroke(px(1.4));
            pb.move_to(point(px(cx), px(cy - 6.0)));
            pb.line_to(point(px(cx + 5.0), px(cy - 3.8)));
            pb.line_to(point(px(cx + 4.5), px(cy + 1.5)));
            pb.line_to(point(px(cx), px(cy + 6.0)));
            pb.line_to(point(px(cx - 4.5), px(cy + 1.5)));
            pb.line_to(point(px(cx - 5.0), px(cy - 3.8)));
            pb.close();
            if let Ok(p) = pb.build() {
                window.paint_path(p, col);
            }
        },
    )
    .size(px(14.0))
    .into_any_element()
}

fn gear_icon(col: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;

            // Внутренний круг шестерёнки
            let mut inner = PathBuilder::stroke(px(1.4));
            for step in 0..=16 {
                let a = (step as f32 / 16.0) * std::f32::consts::TAU;
                let pt = point(px(cx + a.cos() * 2.8), px(cy + a.sin() * 2.8));
                if step == 0 {
                    inner.move_to(pt);
                } else {
                    inner.line_to(pt);
                }
            }
            if let Ok(p) = inner.build() {
                window.paint_path(p, col);
            }

            // Внешний контур с 8 зубцами
            let mut outer = PathBuilder::stroke(px(1.4));
            let teeth = 8usize;
            for i in 0..teeth {
                let base = (i as f32 / teeth as f32) * std::f32::consts::TAU;
                let step = std::f32::consts::TAU / (teeth as f32 * 4.0);
                let pts = [
                    (base, 6.2),
                    (base + step * 0.6, 8.2),
                    (base + step * 1.6, 8.2),
                    (base + step * 2.2, 6.2),
                ];
                for (j, &(ang, r)) in pts.iter().enumerate() {
                    let pt = point(px(cx + ang.cos() * r), px(cy + ang.sin() * r));
                    if i == 0 && j == 0 {
                        outer.move_to(pt);
                    } else {
                        outer.line_to(pt);
                    }
                }
            }
            outer.close();
            if let Ok(p) = outer.build() {
                window.paint_path(p, col);
            }
        },
    )
    .size(px(20.0))
    .into_any_element()
}

fn paper_plane_icon(col: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let mut pb = PathBuilder::stroke(px(1.4));
            pb.move_to(point(px(cx - 7.5), px(cy - 6.0)));
            pb.line_to(point(px(cx + 8.0), px(cy)));
            pb.line_to(point(px(cx - 7.5), px(cy + 6.0)));
            pb.line_to(point(px(cx - 4.8), px(cy)));
            pb.close();
            pb.move_to(point(px(cx - 4.8), px(cy)));
            pb.line_to(point(px(cx + 3.0), px(cy)));
            if let Ok(p) = pb.build() {
                window.paint_path(p, col);
            }
        },
    )
    .size(px(20.0))
    .into_any_element()
}

fn globe_icon(col: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let r = 7.8;

            // Внешняя окружность
            let mut circle = PathBuilder::stroke(px(1.4));
            for step in 0..=24 {
                let a = (step as f32 / 24.0) * std::f32::consts::TAU;
                let pt = point(px(cx + a.cos() * r), px(cy + a.sin() * r));
                if step == 0 {
                    circle.move_to(pt);
                } else {
                    circle.line_to(pt);
                }
            }
            if let Ok(p) = circle.build() {
                window.paint_path(p, col);
            }

            // Экватор и меридиан
            let mut lines = PathBuilder::stroke(px(1.3));
            lines.move_to(point(px(cx - r), px(cy)));
            lines.line_to(point(px(cx + r), px(cy)));
            for step in 0..=16 {
                let a = (step as f32 / 16.0) * std::f32::consts::TAU;
                let pt = point(px(cx + a.cos() * 3.6), px(cy + a.sin() * r));
                if step == 0 {
                    lines.move_to(pt);
                } else {
                    lines.line_to(pt);
                }
            }
            if let Ok(p) = lines.build() {
                window.paint_path(p, col);
            }
        },
    )
    .size(px(20.0))
    .into_any_element()
}

fn appearance_icon(col: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            let mut pb = PathBuilder::stroke(px(1.4));
            // Монитор слева
            pb.move_to(point(px(cx + 1.0), px(cy + 3.5)));
            pb.line_to(point(px(cx - 7.5), px(cy + 3.5)));
            pb.line_to(point(px(cx - 7.5), px(cy - 6.0)));
            pb.line_to(point(px(cx + 5.5), px(cy - 6.0)));
            pb.line_to(point(px(cx + 5.5), px(cy - 2.5)));
            // Подставка монитора
            pb.move_to(point(px(cx - 4.0), px(cy + 6.5)));
            pb.line_to(point(px(cx + 0.5), px(cy + 6.5)));
            // Смартфон справа снизу
            pb.move_to(point(px(cx + 2.5), px(cy - 1.5)));
            pb.line_to(point(px(cx + 7.5), px(cy - 1.5)));
            pb.line_to(point(px(cx + 7.5), px(cy + 6.5)));
            pb.line_to(point(px(cx + 2.5), px(cy + 6.5)));
            pb.close();
            if let Ok(p) = pb.build() {
                window.paint_path(p, col);
            }
        },
    )
    .size(px(20.0))
    .into_any_element()
}

fn switch_account_icon(col: Rgba) -> AnyElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let cx = f32::from(bounds.origin.x) + f32::from(bounds.size.width) * 0.5;
            let cy = f32::from(bounds.origin.y) + f32::from(bounds.size.height) * 0.5;
            // Голова
            let mut head = PathBuilder::stroke(px(1.4));
            for step in 0..=16 {
                let a = (step as f32 / 16.0) * std::f32::consts::TAU;
                let pt = point(px(cx - 2.5 + a.cos() * 3.0), px(cy - 4.0 + a.sin() * 3.0));
                if step == 0 {
                    head.move_to(pt);
                } else {
                    head.line_to(pt);
                }
            }
            if let Ok(p) = head.build() {
                window.paint_path(p, col);
            }
            // Плечи + стрелка вправо
            let mut body = PathBuilder::stroke(px(1.4));
            body.move_to(point(px(cx - 7.5), px(cy + 6.0)));
            body.line_to(point(px(cx - 6.5), px(cy + 2.0)));
            body.line_to(point(px(cx - 2.5), px(cy + 1.0)));
            body.line_to(point(px(cx + 1.0), px(cy + 2.0)));
            // Стрелка вправо справа снизу
            body.move_to(point(px(cx + 1.5), px(cy + 5.0)));
            body.line_to(point(px(cx + 7.5), px(cy + 5.0)));
            body.move_to(point(px(cx + 5.0), px(cy + 2.5)));
            body.line_to(point(px(cx + 7.5), px(cy + 5.0)));
            body.line_to(point(px(cx + 5.0), px(cy + 7.5)));
            if let Ok(p) = body.build() {
                window.paint_path(p, col);
            }
        },
    )
    .size(px(20.0))
    .into_any_element()
}
