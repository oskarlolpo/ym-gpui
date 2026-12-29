//! Верхняя полоса окна (TitleBar) 1-в-1 с Яндекс Музыкой `5.84.1`:
//! - Высота `32px`, пустая левая область перетаскивания (БЕЗ кнопки `<`!).
//! - 4 кнопки управления окном справа (`46×32px` каждая, `radius: 0`, hover `rgba(255,255,255,0.12)`,
//!   hover закрытия `#f23f42`): MiniPlayer/Pop-out, Свернуть, Развернуть/Восстановить, Закрыть.

use crate::app::YandexMusicApp;
use crate::theme::{self, c, ca};
use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, PathBuilder,
    StatefulInteractiveElement, Styled, Window, WindowControlArea, canvas, div, point, px,
};

pub fn render_titlebar(
    _app: &YandexMusicApp,
    window: &mut Window,
    cx: &mut Context<YandexMusicApp>,
) -> impl IntoElement {
    let is_max = window.is_maximized();
    let icon_col = c(0xe6e6e6);

    div()
        .h(px(32.0))
        .w_full()
        .flex_none()
        .flex()
        .flex_row()
        .items_center()
        .justify_end()
        .bg(c(theme::BG_BASIC))
        // Вся левая область — чистый drag-region без `<`
        .child(
            div()
                .flex_1()
                .h_full()
                .window_control_area(WindowControlArea::Drag),
        )
        // 4 нативных кнопки окна 5.84.1 (`46×32px` каждая)
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .h_full()
                // 1. MiniPlayer / Pop-out (квадрат со стрелкой в правом верхнем углу)
                .child(
                    div()
                        .id("win-fs")
                        .w(px(46.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(ca(0xffffff, 0x1f)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.fullscreen_vibe = !this.fullscreen_vibe;
                            if this.fullscreen_vibe {
                                this.load_current_lyrics();
                            }
                            cx.notify();
                        }))
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    let cx = f32::from(bounds.origin.x)
                                        + f32::from(bounds.size.width) * 0.5;
                                    let cy = f32::from(bounds.origin.y)
                                        + f32::from(bounds.size.height) * 0.5;
                                    let l = cx - 5.5;
                                    let r = cx + 5.5;
                                    let t = cy - 5.0;
                                    let b = cy + 5.0;

                                    // Открытый квадрат (с разрывом в правом верхнем углу)
                                    let mut box_pb = PathBuilder::stroke(px(1.2));
                                    box_pb.move_to(point(px(cx + 0.5), px(t)));
                                    box_pb.line_to(point(px(l), px(t)));
                                    box_pb.line_to(point(px(l), px(b)));
                                    box_pb.line_to(point(px(r), px(b)));
                                    box_pb.line_to(point(px(r), px(cy - 0.5)));
                                    if let Ok(path) = box_pb.build() {
                                        window.paint_path(path, icon_col);
                                    }

                                    // Стрелка в правый верхний угол
                                    let mut arr_pb = PathBuilder::stroke(px(1.2));
                                    arr_pb.move_to(point(px(cx - 0.5), px(cy + 0.5)));
                                    arr_pb.line_to(point(px(r), px(t)));
                                    arr_pb.move_to(point(px(cx + 2.0), px(t)));
                                    arr_pb.line_to(point(px(r), px(t)));
                                    arr_pb.line_to(point(px(r), px(t + 3.5)));
                                    if let Ok(path) = arr_pb.build() {
                                        window.paint_path(path, icon_col);
                                    }
                                },
                            )
                            .size(px(16.0)),
                        ),
                )
                // 2. Свернуть (`10×1px` горизонтальная линия)
                .child(
                    div()
                        .id("win-min")
                        .w(px(46.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(ca(0xffffff, 0x1f)))
                        .cursor_pointer()
                        .on_click(|_, window, _| window.minimize_window())
                        .child(div().w(px(10.0)).h(px(1.0)).bg(icon_col)),
                )
                // 3. Развернуть / Восстановить (`10×10px` чёткий контур 1px)
                .child(
                    div()
                        .id("win-max")
                        .w(px(46.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(ca(0xffffff, 0x1f)))
                        .cursor_pointer()
                        .on_click(|_, window, _| window.zoom_window())
                        .child(if is_max {
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    let cx = f32::from(bounds.origin.x)
                                        + f32::from(bounds.size.width) * 0.5;
                                    let cy = f32::from(bounds.origin.y)
                                        + f32::from(bounds.size.height) * 0.5;
                                    // Передний квадрат 8×8
                                    let mut front = PathBuilder::stroke(px(1.1));
                                    front.move_to(point(px(cx - 5.0), px(cy - 3.0)));
                                    front.line_to(point(px(cx + 3.0), px(cy - 3.0)));
                                    front.line_to(point(px(cx + 3.0), px(cy + 5.0)));
                                    front.line_to(point(px(cx - 5.0), px(cy + 5.0)));
                                    front.close();
                                    if let Ok(p) = front.build() {
                                        window.paint_path(p, icon_col);
                                    }
                                    // Задний смещённый угол
                                    let mut back = PathBuilder::stroke(px(1.1));
                                    back.move_to(point(px(cx - 3.0), px(cy - 3.0)));
                                    back.line_to(point(px(cx - 3.0), px(cy - 5.0)));
                                    back.line_to(point(px(cx + 5.0), px(cy - 5.0)));
                                    back.line_to(point(px(cx + 5.0), px(cy + 3.0)));
                                    back.line_to(point(px(cx + 3.0), px(cy + 3.0)));
                                    if let Ok(p) = back.build() {
                                        window.paint_path(p, icon_col);
                                    }
                                },
                            )
                            .size(px(14.0))
                            .into_any_element()
                        } else {
                            div()
                                .size(px(10.0))
                                .rounded(px(1.5))
                                .border_1()
                                .border_color(icon_col)
                                .into_any_element()
                        }),
                )
                // 4. Закрыть (`10×10px` чёткий 1px крестик, hover `#f23f42`)
                .child(
                    div()
                        .id("win-close")
                        .w(px(46.0))
                        .h(px(32.0))
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(c(0xf23f42)))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.config.save();
                            if this.mod_settings.minimize_to_tray_on_close {
                                // Сворачиваем в системный трей, не прерывая музыку и глуша рендер волны
                                this.vibe.send(crate::vibe::Msg::Focus(false));
                                this.tray.hide_main_window();
                            } else {
                                this.player.leave();
                                window.remove_window();
                                cx.quit();
                            }
                        }))
                        .child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    let cx = f32::from(bounds.origin.x)
                                        + f32::from(bounds.size.width) * 0.5;
                                    let cy = f32::from(bounds.origin.y)
                                        + f32::from(bounds.size.height) * 0.5;
                                    let mut pb = PathBuilder::stroke(px(1.15));
                                    pb.move_to(point(px(cx - 4.5), px(cy - 4.5)));
                                    pb.line_to(point(px(cx + 4.5), px(cy + 4.5)));
                                    pb.move_to(point(px(cx + 4.5), px(cy - 4.5)));
                                    pb.line_to(point(px(cx - 4.5), px(cy + 4.5)));
                                    if let Ok(p) = pb.build() {
                                        window.paint_path(p, icon_col);
                                    }
                                },
                            )
                            .size(px(14.0)),
                        ),
                ),
        )
}
