//! Вертикальный оверлейный скроллбар 1-в-1 с Яндекс Музыкой `5.84.1` (`0793a93c4e0b1284.css`):
//! - Появляется справа, когда контент выше видимой области (`max_offset.y > 1px`).
//! - Толщина `6px` в покое (`#333333` / `rgba(255,255,255,0.22)`), расширяется до `8px` при наведении/перетаскивании.
//! - Минимальная высота ползунка `50px` (`3.125rem`), радиус `4px`.
//! - Поддерживает клик по треку и плавное 60/120 FPS перетаскивание мышью.

use crate::app::YandexMusicApp;
use crate::theme::ca;
use gpui::{
    AnyElement, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent,
    ParentElement, ScrollHandle, SharedString, StatefulInteractiveElement, Styled, div, point, px,
};

#[derive(Clone)]
pub struct ScrollbarDrag {
    pub id: &'static str,
    pub handle: ScrollHandle,
    pub grab_offset: f32,
    pub track_top: f32,
    pub track_h: f32,
    pub thumb_h: f32,
}

impl ScrollbarDrag {
    pub fn apply_y(&self, mouse_y: f32) {
        let max_y = f32::from(self.handle.max_offset().y).max(0.0);
        if max_y <= 0.5 {
            return;
        }
        let travel = (self.track_h - self.thumb_h).max(1.0);
        let thumb_top = (mouse_y - self.track_top - self.grab_offset).clamp(0.0, travel);
        let frac = (thumb_top / travel).clamp(0.0, 1.0);
        let cur_x = self.handle.offset().x;
        self.handle.set_offset(point(cur_x, px(-frac * max_y)));
    }
}

pub fn render_vertical_scrollbar(
    app: &YandexMusicApp,
    id: &'static str,
    handle: &ScrollHandle,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    render_vertical_scrollbar_opts(app, id, handle, false, cx)
}

pub fn render_vertical_scrollbar_opts(
    app: &YandexMusicApp,
    id: &'static str,
    handle: &ScrollHandle,
    always_visible: bool,
    cx: &mut Context<YandexMusicApp>,
) -> AnyElement {
    let max_y = f32::from(handle.max_offset().y);
    let bounds = handle.bounds();
    let vp_h = f32::from(bounds.size.height);
    if max_y <= 1.0 || vp_h <= 24.0 {
        return div().into_any_element();
    }

    let pad_y = 6.0_f32;
    let track_h = (vp_h - pad_y * 2.0).max(1.0);
    let track_top = f32::from(bounds.origin.y) + pad_y;
    let total_h = vp_h + max_y;
    let thumb_h = ((vp_h / total_h) * track_h).clamp(50.0, track_h);
    let scroll_y = (-f32::from(handle.offset().y)).clamp(0.0, max_y);
    let frac = (scroll_y / max_y).clamp(0.0, 1.0);
    let travel = (track_h - thumb_h).max(0.0);
    let thumb_y = frac * travel;

    let is_dragging = app
        .scrollbar_drag
        .as_ref()
        .is_some_and(|d| d.id == id);
    let is_hovered = is_dragging || app.hovered_scrollbar == Some(id);
    let alpha = if always_visible || is_hovered {
        1.0
    } else {
        app.anim_scrollbar_alpha.clamp(0.0, 1.0)
    };

    let thumb_w = if is_hovered { 8.0 } else { 6.0 };
    let thumb_color = if is_dragging {
        ca(0xffffff, 0x5c)
    } else if is_hovered {
        ca(0xffffff, 0x42)
    } else {
        ca(0xffffff, 0x24)
    };

    let handle_click = handle.clone();

    div()
        .id(SharedString::from(format!("vscroll-{id}")))
        .absolute()
        .top(px(pad_y))
        .bottom(px(pad_y))
        .right(px(2.0))
        .w(px(16.0))
        .cursor_pointer()
        .on_hover(cx.listener(move |this, hovered, _, cx| {
            if *hovered {
                this.hovered_scrollbar = Some(id);
            } else if this.hovered_scrollbar == Some(id) {
                this.hovered_scrollbar = None;
            }
            cx.notify();
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                cx.stop_propagation();
                let mouse_y = f32::from(ev.position.y);
                let local_y = mouse_y - track_top;
                let on_thumb = local_y >= thumb_y && local_y <= thumb_y + thumb_h;
                let grab_offset = if on_thumb {
                    local_y - thumb_y
                } else {
                    thumb_h * 0.5
                };
                let drag = ScrollbarDrag {
                    id,
                    handle: handle_click.clone(),
                    grab_offset,
                    track_top,
                    track_h,
                    thumb_h,
                };
                if !on_thumb {
                    drag.apply_y(mouse_y);
                }
                this.scrollbar_drag = Some(drag);
                this.notify_scroll_activity();
                cx.notify();
            }),
        )
        .child(
            div()
                .absolute()
                .top(px(thumb_y))
                .right(px(4.0))
                .w(px(thumb_w))
                .h(px(thumb_h))
                .rounded(px(thumb_w * 0.5))
                .opacity(alpha)
                .bg(thumb_color),
        )
        .into_any_element()
}
