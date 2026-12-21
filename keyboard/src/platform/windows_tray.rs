/// Native Win32 System Tray icon, global `Win+Shift+B` hotkey, and per-user
/// "Launch on Windows Startup" registry toggle using zero extra dependencies (`windows-sys`).
/// On non-Windows hosts this module compiles cleanly as safe no-op stubs.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayAction {
    None,
    ToggleVisibility,
    Quit,
}

#[cfg(windows)]
mod win32 {
    use super::TrayAction;
    use std::ffi::OsStr;
    use std::mem::size_of;
    use std::os::windows::ffi::OsStrExt;
    use std::ptr;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use windows_sys::Win32::Foundation::{ERROR_SUCCESS, HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Registry::{
        RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
        HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_SZ,
    };
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
    };
    use windows_sys::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreatePopupMenu, DestroyMenu, GetCursorPos, IsWindow, IsWindowVisible,
        LoadIconW, PostMessageW, SetForegroundWindow, ShowWindow, TrackPopupMenu, IDI_APPLICATION,
        MF_CHECKED, MF_SEPARATOR, MF_STRING, MF_UNCHECKED, SW_HIDE, SW_SHOWNOACTIVATE,
        TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, WM_APP, WM_HOTKEY,
        WM_LBUTTONUP, WM_NULL, WM_RBUTTONUP,
    };

    const HOTKEY_ID: i32 = 1;
    const VK_B: u32 = 0x42;
    const WM_TRAYICON: u32 = WM_APP + 101;
    const TRAY_ICON_UID: u32 = 1;

    const MENU_TOGGLE: usize = 1001;
    const MENU_STARTUP: usize = 1002;
    const MENU_QUIT: usize = 1003;

    const RUN_SUBKEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
    const RUN_VALUE_NAME: &str = "BornoBoard";

    static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
    static TRAY_ADDED: AtomicBool = AtomicBool::new(false);
    static HOTKEY_REGISTERED: AtomicBool = AtomicBool::new(false);
    static PENDING_TOGGLE: AtomicBool = AtomicBool::new(false);
    static PENDING_QUIT: AtomicBool = AtomicBool::new(false);

    fn to_wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    pub fn init(hwnd: HWND) {
        if hwnd.is_null() {
            return;
        }
        let prev = TRAY_HWND.swap(hwnd as isize, Ordering::AcqRel);
        if prev != hwnd as isize {
            TRAY_ADDED.store(false, Ordering::Release);
            HOTKEY_REGISTERED.store(false, Ordering::Release);
        }

        unsafe {
            if !HOTKEY_REGISTERED.load(Ordering::Acquire) {
                let mods = MOD_WIN | MOD_SHIFT | MOD_NOREPEAT;
                if RegisterHotKey(hwnd, HOTKEY_ID, mods, VK_B) != 0 {
                    HOTKEY_REGISTERED.store(true, Ordering::Release);
                }
            }

            if !TRAY_ADDED.load(Ordering::Acquire) {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = TRAY_ICON_UID;
                nid.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
                nid.uCallbackMessage = WM_TRAYICON;

                let hmod = GetModuleHandleW(ptr::null());
                let embedded = LoadIconW(hmod, 1usize as *const u16);
                nid.hIcon = if !embedded.is_null() {
                    embedded
                } else {
                    LoadIconW(ptr::null_mut(), IDI_APPLICATION)
                };

                let tip = to_wide("BornoBoard (Win+Shift+B)");
                let max_len = nid.szTip.len() - 1;
                let copy_len = tip.len().min(max_len);
                nid.szTip[..copy_len].copy_from_slice(&tip[..copy_len]);

                if Shell_NotifyIconW(NIM_ADD, &nid) != 0 {
                    TRAY_ADDED.store(true, Ordering::Release);
                }
            }
        }
    }

    pub fn cleanup() {
        let hwnd = TRAY_HWND.swap(0, Ordering::AcqRel) as HWND;
        if hwnd.is_null() {
            return;
        }
        unsafe {
            if HOTKEY_REGISTERED.swap(false, Ordering::AcqRel) {
                UnregisterHotKey(hwnd, HOTKEY_ID);
            }
            if TRAY_ADDED.swap(false, Ordering::AcqRel) {
                let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
                nid.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
                nid.hWnd = hwnd;
                nid.uID = TRAY_ICON_UID;
                Shell_NotifyIconW(NIM_DELETE, &nid);
            }
        }
    }

    pub fn handle_message(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
        if msg == WM_HOTKEY && wparam as i32 == HOTKEY_ID {
            PENDING_TOGGLE.store(true, Ordering::Release);
            return Some(0);
        }
        if msg == WM_TRAYICON {
            let ev = (lparam as usize & 0xFFFF) as u32;
            if ev == WM_LBUTTONUP {
                PENDING_TOGGLE.store(true, Ordering::Release);
                return Some(0);
            }
            if ev == WM_RBUTTONUP {
                show_context_menu(hwnd);
                return Some(0);
            }
        }
        None
    }

    fn show_context_menu(hwnd: HWND) {
        unsafe {
            let menu = CreatePopupMenu();
            if menu.is_null() {
                return;
            }
            let visible = IsWindowVisible(hwnd) != 0;
            let toggle_label = if visible {
                "Hide BornoBoard (Win+Shift+B)"
            } else {
                "Show BornoBoard (Win+Shift+B)"
            };
            let startup_flags = MF_STRING | if is_startup_enabled() { MF_CHECKED } else { MF_UNCHECKED };

            let lbl_toggle = to_wide(toggle_label);
            let lbl_startup = to_wide("Launch on Windows Startup");
            let lbl_quit = to_wide("Quit BornoBoard");

            AppendMenuW(menu, MF_STRING, MENU_TOGGLE, lbl_toggle.as_ptr());
            AppendMenuW(menu, startup_flags, MENU_STARTUP, lbl_startup.as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, ptr::null());
            AppendMenuW(menu, MF_STRING, MENU_QUIT, lbl_quit.as_ptr());

            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            SetForegroundWindow(hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_NONOTIFY | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                ptr::null(),
            ) as usize;
            PostMessageW(hwnd, WM_NULL, 0, 0);
            DestroyMenu(menu);

            match cmd {
                MENU_TOGGLE => PENDING_TOGGLE.store(true, Ordering::Release),
                MENU_STARTUP => {
                    let _ = set_startup_enabled(!is_startup_enabled());
                }
                MENU_QUIT => PENDING_QUIT.store(true, Ordering::Release),
                _ => {}
            }
        }
    }

    pub fn poll_action() -> TrayAction {
        if PENDING_QUIT.swap(false, Ordering::AcqRel) {
            return TrayAction::Quit;
        }
        if PENDING_TOGGLE.swap(false, Ordering::AcqRel) {
            return TrayAction::ToggleVisibility;
        }
        TrayAction::None
    }

    pub fn toggle_visibility(fallback_hwnd: HWND) -> bool {
        let cached = TRAY_HWND.load(Ordering::Acquire) as HWND;
        let hwnd = if !cached.is_null() { cached } else { fallback_hwnd };
        if hwnd.is_null() || unsafe { IsWindow(hwnd) == 0 } {
            return true;
        }
        unsafe {
            if IsWindowVisible(hwnd) != 0 {
                ShowWindow(hwnd, SW_HIDE);
                false
            } else {
                ShowWindow(hwnd, SW_SHOWNOACTIVATE);
                true
            }
        }
    }

    pub fn is_startup_enabled() -> bool {
        let subkey = to_wide(RUN_SUBKEY);
        let value = to_wide(RUN_VALUE_NAME);
        let mut hkey: HKEY = ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey)
                != ERROR_SUCCESS
            {
                return false;
            }
            let status = RegQueryValueExW(
                hkey,
                value.as_ptr(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
                ptr::null_mut(),
            );
            RegCloseKey(hkey);
            status == ERROR_SUCCESS
        }
    }

    pub fn set_startup_enabled(enabled: bool) -> bool {
        let subkey = to_wide(RUN_SUBKEY);
        let value = to_wide(RUN_VALUE_NAME);
        let mut hkey: HKEY = ptr::null_mut();
        unsafe {
            if RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_WRITE, &mut hkey)
                != ERROR_SUCCESS
            {
                return false;
            }
            let ok = if enabled {
                let exe = match std::env::current_exe() {
                    Ok(p) => format!("\"{}\"", p.display()),
                    Err(_) => {
                        RegCloseKey(hkey);
                        return false;
                    }
                };
                let wide = to_wide(&exe);
                let byte_len = (wide.len() * size_of::<u16>()) as u32;
                RegSetValueExW(
                    hkey,
                    value.as_ptr(),
                    0,
                    REG_SZ,
                    wide.as_ptr() as *const u8,
                    byte_len,
                ) == ERROR_SUCCESS
            } else {
                let status = RegDeleteValueW(hkey, value.as_ptr());
                status == ERROR_SUCCESS || status == 2 // ERROR_FILE_NOT_FOUND
            };
            RegCloseKey(hkey);
            ok
        }
    }
}

#[cfg(windows)]
pub use win32::{
    cleanup, handle_message, init, is_startup_enabled, poll_action, set_startup_enabled,
    toggle_visibility,
};

#[cfg(not(windows))]
pub fn cleanup() {}

#[cfg(not(windows))]
pub fn poll_action() -> TrayAction {
    TrayAction::None
}

#[cfg(not(windows))]
pub fn is_startup_enabled() -> bool {
    false
}

#[cfg(not(windows))]
pub fn set_startup_enabled(_enabled: bool) -> bool {
    false
}
