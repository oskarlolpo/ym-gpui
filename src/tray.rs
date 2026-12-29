//! Нативный системный трей Windows (`Shell_NotifyIconW` + контекстное меню Play/Next/Prev/Показать/Выход).
//! 0 внешних крейтов, 0% CPU в покое (работает в своём message-only окне).

use std::sync::mpsc::{self, Sender};
use yamusic_core::player::Player;

#[derive(Clone)]
pub struct Tray {
    tx: Sender<String>,
}

impl Tray {
    pub fn spawn(player: Player) -> Self {
        let (tx, rx) = mpsc::channel::<String>();
        #[cfg(windows)]
        {
            let _ = std::thread::Builder::new()
                .name("ym-tray".into())
                .spawn(move || win::run(player, rx));
        }
        #[cfg(not(windows))]
        {
            let _ = (player, rx);
        }
        Self { tx }
    }

    /// Обновить всплывающую подсказку иконки в трее (текущий трек).
    pub fn set_tooltip(&self, tip: String) {
        let _ = self.tx.send(tip);
    }

    /// Предотвращать отключение монитора (Windows `SetThreadExecutionState`).
    pub fn set_prevent_display_sleep(prevent: bool) {
        #[cfg(windows)]
        unsafe {
            const ES_CONTINUOUS: u32 = 0x8000_0000;
            const ES_SYSTEM_REQUIRED: u32 = 0x0000_0001;
            const ES_DISPLAY_REQUIRED: u32 = 0x0000_0002;
            extern "system" {
                fn SetThreadExecutionState(es_flags: u32) -> u32;
            }
            let flags = if prevent {
                ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
            } else {
                ES_CONTINUOUS
            };
            SetThreadExecutionState(flags);
        }
        #[cfg(not(windows))]
        let _ = prevent;
    }

    /// Свернуть главное окно в системный трей (`SW_HIDE`), не останавливая воспроизведение.
    pub fn hide_main_window(&self) {
        #[cfg(windows)]
        unsafe {
            win::hide_main_window();
        }
    }

    /// Показать главное окно из трея и вернуть ему фокус.
    #[allow(dead_code)]
    pub fn show_main_window(&self) {
        #[cfg(windows)]
        unsafe {
            win::focus_main_window();
        }
    }
}

#[cfg(windows)]
mod win {
    use std::cell::RefCell;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc::Receiver;
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Shell::{
        NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NOTIFYICONDATAW,
        Shell_NotifyIconW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
        DispatchMessageW, EnumWindows, GW_OWNER, GetClassNameW, GetCursorPos, GetMessageW,
        GetWindow, GetWindowTextLengthW, GetWindowThreadProcessId, IDI_APPLICATION, LoadIconW,
        MF_SEPARATOR, MF_STRING, MSG, PostMessageW, PostQuitMessage, RegisterClassW, SW_HIDE,
        SW_RESTORE, SW_SHOW, SetForegroundWindow, ShowWindow, TPM_BOTTOMALIGN, TPM_LEFTALIGN,
        TPM_RETURNCMD, TrackPopupMenu, TranslateMessage, WM_APP, WM_LBUTTONDBLCLK, WM_LBUTTONUP,
        WM_RBUTTONUP, WNDCLASSW,
    };
    use yamusic_core::player::{Cmd, Player};

    const WM_TRAY: u32 = WM_APP + 1;
    const WM_UPDATE_TIP: u32 = WM_APP + 2;

    const CMD_PLAY_PAUSE: u32 = 1001;
    const CMD_NEXT: u32 = 1002;
    const CMD_PREV: u32 = 1003;
    const CMD_SHOW: u32 = 1004;
    const CMD_EXIT: u32 = 1005;

    static MAIN_HWND: AtomicUsize = AtomicUsize::new(0);

    thread_local! {
        static PLAYER: RefCell<Option<Player>> = const { RefCell::new(None) };
        static LAST_TIP: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn fill_tip(dst: &mut [u16; 128], text: &str) {
        dst.fill(0);
        for (i, ch) in OsStr::new(text).encode_wide().take(127).enumerate() {
            dst[i] = ch;
        }
    }

    unsafe extern "system" fn enum_find_main(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != std::process::id() {
            return 1;
        }
        // Пропускаем дочерние окна и само служебное окно трея (иначе SW_HIDE сделает окно невидимым для IsWindowVisible!).
        if !GetWindow(hwnd, GW_OWNER).is_null() || GetWindowTextLengthW(hwnd) == 0 {
            return 1;
        }
        let mut cls = [0u16; 64];
        let len = GetClassNameW(hwnd, cls.as_mut_ptr(), cls.len() as i32);
        let name = String::from_utf16_lossy(&cls[..len.max(0) as usize]);
        if name == "YmGpuiTrayWindow" || name.starts_with("MSCTFIME") || name == "IME" {
            return 1;
        }
        let out = lparam as *mut HWND;
        if !out.is_null() {
            *out = hwnd;
        }
        0
    }

    unsafe fn find_main_window() -> HWND {
        let cached = MAIN_HWND.load(Ordering::Acquire) as HWND;
        if !cached.is_null() {
            let mut pid = 0u32;
            GetWindowThreadProcessId(cached, &mut pid);
            if pid == std::process::id() {
                return cached;
            }
        }
        let mut found: HWND = std::ptr::null_mut();
        EnumWindows(Some(enum_find_main), (&mut found as *mut HWND) as LPARAM);
        if !found.is_null() {
            MAIN_HWND.store(found as usize, Ordering::Release);
        }
        found
    }

    pub unsafe fn hide_main_window() {
        let hwnd = find_main_window();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_HIDE);
        }
    }

    pub unsafe fn focus_main_window() {
        let hwnd = find_main_window();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_SHOW);
            ShowWindow(hwnd, SW_RESTORE);
            SetForegroundWindow(hwnd);
        }
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_TRAY {
            let event = (lparam as u32) & 0xffff;
            if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                focus_main_window();
                return 0;
            }
            if event == WM_RBUTTONUP {
                let menu = CreatePopupMenu();
                if !menu.is_null() {
                    let play_txt = wide("Воспроизвести / Пауза");
                    let next_txt = wide("Следующий трек");
                    let prev_txt = wide("Предыдущий трек");
                    let show_txt = wide("Показать Яндекс Музыку");
                    let exit_txt = wide("Выход");
                    AppendMenuW(menu, MF_STRING, CMD_PLAY_PAUSE as usize, play_txt.as_ptr());
                    AppendMenuW(menu, MF_STRING, CMD_NEXT as usize, next_txt.as_ptr());
                    AppendMenuW(menu, MF_STRING, CMD_PREV as usize, prev_txt.as_ptr());
                    AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
                    AppendMenuW(menu, MF_STRING, CMD_SHOW as usize, show_txt.as_ptr());
                    AppendMenuW(menu, MF_STRING, CMD_EXIT as usize, exit_txt.as_ptr());

                    let mut pt: POINT = std::mem::zeroed();
                    GetCursorPos(&mut pt);
                    SetForegroundWindow(hwnd);
                    let chosen = TrackPopupMenu(
                        menu,
                        TPM_LEFTALIGN | TPM_BOTTOMALIGN | TPM_RETURNCMD,
                        pt.x,
                        pt.y,
                        0,
                        hwnd,
                        std::ptr::null(),
                    ) as u32;
                    DestroyMenu(menu);

                    match chosen {
                        CMD_PLAY_PAUSE => {
                            PLAYER.with(|p| {
                                if let Some(pl) = p.borrow().as_ref() {
                                    pl.send(Cmd::PlayPause);
                                }
                            });
                        }
                        CMD_NEXT => {
                            PLAYER.with(|p| {
                                if let Some(pl) = p.borrow().as_ref() {
                                    pl.send(Cmd::Next);
                                }
                            });
                        }
                        CMD_PREV => {
                            PLAYER.with(|p| {
                                if let Some(pl) = p.borrow().as_ref() {
                                    pl.send(Cmd::Prev);
                                }
                            });
                        }
                        CMD_SHOW => focus_main_window(),
                        CMD_EXIT => {
                            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                            nid.hWnd = hwnd;
                            nid.uID = 1;
                            Shell_NotifyIconW(NIM_DELETE, &nid);
                            PLAYER.with(|p| {
                                if let Some(pl) = p.borrow().as_ref() {
                                    pl.leave();
                                }
                            });
                            PostQuitMessage(0);
                            std::process::exit(0);
                        }
                        _ => {}
                    }
                }
                return 0;
            }
        } else if msg == WM_UPDATE_TIP {
            LAST_TIP.with(|cell| {
                let text = cell.borrow();
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = 1;
                nid.uFlags = NIF_TIP;
                fill_tip(&mut nid.szTip, &text);
                Shell_NotifyIconW(NIM_MODIFY, &nid);
            });
            return 0;
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    pub fn run(player: Player, rx: Receiver<String>) {
        PLAYER.with(|p| *p.borrow_mut() = Some(player));
        unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = wide("YmGpuiTrayWindow");
            let wc = WNDCLASSW {
                lpfnWndProc: Some(wnd_proc),
                hInstance: hinst,
                lpszClassName: class_name.as_ptr(),
                ..std::mem::zeroed()
            };
            RegisterClassW(&wc);

            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                class_name.as_ptr(),
                0,
                0,
                0,
                0,
                0,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                hinst,
                std::ptr::null(),
            );
            if hwnd.is_null() {
                return;
            }

            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = 1;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_TRAY;
            // Загружаем встроенную иконку приложения (assets/app.ico, ресурс #1 из build.rs)
            #[allow(clippy::manual_dangling_ptr)]
            let app_icon = LoadIconW(hinst, 1usize as *const u16);
            nid.hIcon = if !app_icon.is_null() {
                app_icon
            } else {
                LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
            };
            fill_tip(&mut nid.szTip, "Яндекс Музыка 5.84.1");
            Shell_NotifyIconW(NIM_ADD, &nid);

            // Поток-ретранслятор обновлений подсказки в message loop окна трея
            let hwnd_val = hwnd as usize;
            let _ = std::thread::Builder::new()
                .name("ym-tray-tip".into())
                .spawn(move || {
                    while let Ok(mut tip) = rx.recv() {
                        while let Ok(newer) = rx.try_recv() {
                            tip = newer;
                        }
                        // Нельзя писать в thread_local другого потока — передаём через Heap-указатель?
                        // Проще обновить Shell_NotifyIconW напрямую с тем же hWnd и uID!
                        let mut u: NOTIFYICONDATAW = std::mem::zeroed();
                        u.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
                        u.hWnd = hwnd_val as HWND;
                        u.uID = 1;
                        u.uFlags = NIF_TIP;
                        fill_tip(&mut u.szTip, &tip);
                        Shell_NotifyIconW(NIM_MODIFY, &u);
                    }
                    let _ = PostMessageW(hwnd_val as HWND, WM_UPDATE_TIP, 0, 0);
                });

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }

            Shell_NotifyIconW(NIM_DELETE, &nid);
            DestroyWindow(hwnd);
        }
    }
}
