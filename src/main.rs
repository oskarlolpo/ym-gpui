//! Яндекс Музыка 5.84.1 Classic Edition на Rust + GPUI + yamusic-core.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod covers;
mod discord_rpc;
mod media_keys;
mod metrics;
mod mod_settings;
mod secret;
mod theme;
mod tray;
mod ui;
mod vibe;

use app::YandexMusicApp;
use assets::{YmAssets, load_yandex_fonts};
use gpui::{
    App, AppContext, Bounds, QuitMode, TaskExt, TitlebarOptions, WindowBounds, WindowOptions, px,
    size,
};
use gpui_platform::application;

fn main() {
    #[cfg(windows)]
    unsafe {
        // Защищаем аудиопоток cpal от прерываний при высокой нагрузке на ПК
        // (безопасный уровень ABOVE_NORMAL, как у AIMP / foobar2000).
        const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;
        extern "system" {
            fn GetCurrentProcess() -> isize;
            fn SetPriorityClass(h_process: isize, dw_priority_class: u32) -> i32;
        }
        let _ = SetPriorityClass(GetCurrentProcess(), ABOVE_NORMAL_PRIORITY_CLASS);
    }

    secret::init_core_config();
    let assets = YmAssets::load();
    let fonts = load_yandex_fonts();

    application()
        .with_assets(assets)
        .with_quit_mode(QuitMode::Explicit)
        .run(move |cx: &mut App| {
            if !fonts.is_empty() {
                let _ = cx.text_system().add_fonts(fonts);
            }

            let bounds = Bounds::centered(None, size(px(1280.0), px(820.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Яндекс Музыка".into()),
                        appears_transparent: true,
                        traffic_light_position: None,
                    }),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(YandexMusicApp::new);
                    let handle = view.read(cx).focus_handle.clone();
                    window.focus(&handle, cx);
                    view
                },
            )
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
