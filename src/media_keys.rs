//! Глобальные медиа-клавиши Windows (`Play/Pause`, `Next`, `Prev`, `Stop`) через Win32 `RegisterHotKey`.
//! Работает в фоновом потоке с блокирующим `GetMessageW` (0% CPU в покое) из любых игр и приложений.

use std::sync::atomic::{AtomicBool, Ordering};
use yamusic_core::player::{Cmd, Player};

static ENABLED: AtomicBool = AtomicBool::new(true);

pub fn set_enabled(on: bool) {
    ENABLED.store(on, Ordering::Relaxed);
}

#[cfg(windows)]
pub fn spawn(player: Player) {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, VK_MEDIA_NEXT_TRACK, VK_MEDIA_PLAY_PAUSE,
        VK_MEDIA_PREV_TRACK, VK_MEDIA_STOP,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

    const ID_PLAY_PAUSE: i32 = 1;
    const ID_NEXT: i32 = 2;
    const ID_PREV: i32 = 3;
    const ID_STOP: i32 = 4;

    let _ = std::thread::Builder::new()
        .name("ym-media-keys".into())
        .spawn(move || unsafe {
            let r1 = RegisterHotKey(std::ptr::null_mut(), ID_PLAY_PAUSE, 0, u32::from(VK_MEDIA_PLAY_PAUSE));
            let r2 = RegisterHotKey(std::ptr::null_mut(), ID_NEXT, 0, u32::from(VK_MEDIA_NEXT_TRACK));
            let r3 = RegisterHotKey(std::ptr::null_mut(), ID_PREV, 0, u32::from(VK_MEDIA_PREV_TRACK));
            let r4 = RegisterHotKey(std::ptr::null_mut(), ID_STOP, 0, u32::from(VK_MEDIA_STOP));

            if r1 == 0 && r2 == 0 && r3 == 0 && r4 == 0 {
                return;
            }

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                if msg.message == WM_HOTKEY && ENABLED.load(Ordering::Relaxed) {
                    match msg.wParam as i32 {
                        ID_PLAY_PAUSE => player.send(Cmd::PlayPause),
                        ID_NEXT => player.send(Cmd::Next),
                        ID_PREV => player.send(Cmd::Prev),
                        ID_STOP => player.send(Cmd::Pause),
                        _ => {}
                    }
                }
            }

            if r1 != 0 {
                UnregisterHotKey(std::ptr::null_mut(), ID_PLAY_PAUSE);
            }
            if r2 != 0 {
                UnregisterHotKey(std::ptr::null_mut(), ID_NEXT);
            }
            if r3 != 0 {
                UnregisterHotKey(std::ptr::null_mut(), ID_PREV);
            }
            if r4 != 0 {
                UnregisterHotKey(std::ptr::null_mut(), ID_STOP);
            }
        });
}

#[cfg(not(windows))]
pub fn spawn(_player: Player) {}
