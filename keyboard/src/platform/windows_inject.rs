use super::{ControlKey, PlatformBridge};

/// Win32 implementation guaranteeing:
/// 1. Reliable main-window discovery (`EnumWindows` filtering out tiny/owned helper HWNDs).
/// 2. Permanent `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED`
///    + `GWLP_WNDPROC` returning `MA_NOACTIVATE` (mouse) and `PA_NOACTIVATE` (touch/pen).
/// 3. Capture-safe window dragging via `GetCursorPos` + `SetWindowPos` (never calls
///    `ReleaseCapture` or `WM_NCLBUTTONDOWN`, so Slint buttons NEVER freeze or lose clicks).
/// 4. Work-area aware `dock_to_bottom` placing the keyboard cleanly above the taskbar.
/// 5. Foreground target restoration before `SendInput(KEYEVENTF_UNICODE)`.
pub struct WindowsBridge;

impl WindowsBridge {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(windows)]
mod win32 {
    use super::ControlKey;
    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicUsize, Ordering};
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VK_BACK, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, EnumWindows, GetCursorPos, GetForegroundWindow, GetWindow,
        GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
        SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos,
        SystemParametersInfoW, GWL_EXSTYLE, GWLP_WNDPROC, GW_OWNER, HWND_TOPMOST, LWA_ALPHA,
        MA_NOACTIVATE, SPI_GETWORKAREA, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
        SWP_NOZORDER, WM_MOUSEACTIVATE, WNDPROC, WS_EX_LAYERED, WS_EX_NOACTIVATE,
        WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    const WM_POINTERACTIVATE: u32 = 0x024B;
    const PA_NOACTIVATE: LRESULT = 3;

    static SELF_HWND: AtomicIsize = AtomicIsize::new(0);
    static LAST_TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
    static ORIG_WNDPROC: AtomicUsize = AtomicUsize::new(0);
    static LAST_OPACITY: AtomicUsize = AtomicUsize::new(245); // ~0.96

    // Cursor-tracked drag state (avoids modal WM_NCLBUTTONDOWN capture conflicts).
    static DRAGGING: AtomicBool = AtomicBool::new(false);
    static DRAG_START_CUR_X: AtomicI32 = AtomicI32::new(0);
    static DRAG_START_CUR_Y: AtomicI32 = AtomicI32::new(0);
    static DRAG_START_WIN_X: AtomicI32 = AtomicI32::new(0);
    static DRAG_START_WIN_Y: AtomicI32 = AtomicI32::new(0);

    unsafe extern "system" fn no_activate_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_MOUSEACTIVATE {
            return MA_NOACTIVATE as LRESULT;
        }
        if msg == WM_POINTERACTIVATE {
            return PA_NOACTIVATE;
        }
        let orig_raw = ORIG_WNDPROC.load(Ordering::Acquire);
        if orig_raw != 0 {
            let orig: WNDPROC = std::mem::transmute(orig_raw);
            return CallWindowProcW(orig, hwnd, msg, wparam, lparam);
        }
        0
    }

    unsafe extern "system" fn enum_find_self(hwnd: HWND, lparam: LPARAM) -> BOOL {
        if IsWindowVisible(hwnd) == 0 {
            return 1;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid != lparam as u32 {
            return 1;
        }
        // Skip owned helper windows (tooltips, IME helpers, drop-shadow hosts).
        if !GetWindow(hwnd, GW_OWNER).is_null() {
            return 1;
        }
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if GetWindowRect(hwnd, &mut rect) == 0 {
            return 1;
        }
        let w = rect.right - rect.left;
        let h = rect.bottom - rect.top;
        if w < 200 || h < 120 {
            return 1;
        }
        SELF_HWND.store(hwnd as isize, Ordering::Release);
        0
    }

    fn find_self_hwnd() -> HWND {
        let cached = SELF_HWND.load(Ordering::Acquire) as HWND;
        if !cached.is_null() && unsafe { IsWindow(cached) != 0 && IsWindowVisible(cached) != 0 } {
            return cached;
        }
        unsafe {
            let pid = GetCurrentProcessId();
            EnumWindows(Some(enum_find_self), pid as LPARAM);
        }
        SELF_HWND.load(Ordering::Acquire) as HWND
    }

    pub fn apply_floating_style() {
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return;
        }
        unsafe {
            let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let required = (WS_EX_NOACTIVATE as isize)
                | (WS_EX_TOOLWINDOW as isize)
                | (WS_EX_LAYERED as isize)
                | (WS_EX_TOPMOST as isize);

            if (current & required) != required {
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, current | required);
                let alpha = LAST_OPACITY.load(Ordering::Acquire) as u8;
                SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
                );
            }

            if ORIG_WNDPROC.load(Ordering::Acquire) == 0 {
                let prev = SetWindowLongPtrW(
                    hwnd,
                    GWLP_WNDPROC,
                    no_activate_wndproc as *const () as isize,
                );
                if prev != 0 {
                    ORIG_WNDPROC.store(prev as usize, Ordering::Release);
                }
            }
        }
    }

    pub fn remember_foreground_target() {
        let fg = unsafe { GetForegroundWindow() };
        if fg.is_null() {
            return;
        }
        let mut fg_pid: u32 = 0;
        unsafe { GetWindowThreadProcessId(fg, &mut fg_pid) };
        let self_pid = unsafe { GetCurrentProcessId() };
        if fg_pid != 0 && fg_pid != self_pid {
            LAST_TARGET_HWND.store(fg as isize, Ordering::Release);
        }
    }

    fn ensure_target_focused() {
        let fg = unsafe { GetForegroundWindow() };
        let mut fg_pid: u32 = 0;
        if !fg.is_null() {
            unsafe { GetWindowThreadProcessId(fg, &mut fg_pid) };
        }
        let self_pid = unsafe { GetCurrentProcessId() };
        if fg_pid == self_pid || fg.is_null() {
            let target = LAST_TARGET_HWND.load(Ordering::Acquire) as HWND;
            if !target.is_null() && unsafe { IsWindow(target) != 0 } {
                unsafe { SetForegroundWindow(target) };
            }
        }
    }

    pub fn begin_drag() {
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return;
        }
        let mut cur = POINT { x: 0, y: 0 };
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            if GetCursorPos(&mut cur) != 0 && GetWindowRect(hwnd, &mut rect) != 0 {
                DRAG_START_CUR_X.store(cur.x, Ordering::Release);
                DRAG_START_CUR_Y.store(cur.y, Ordering::Release);
                DRAG_START_WIN_X.store(rect.left, Ordering::Release);
                DRAG_START_WIN_Y.store(rect.top, Ordering::Release);
                DRAGGING.store(true, Ordering::Release);
            }
        }
    }

    pub fn update_drag() {
        if !DRAGGING.load(Ordering::Acquire) {
            return;
        }
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            DRAGGING.store(false, Ordering::Release);
            return;
        }
        let mut cur = POINT { x: 0, y: 0 };
        unsafe {
            if GetCursorPos(&mut cur) != 0 {
                let dx = cur.x - DRAG_START_CUR_X.load(Ordering::Acquire);
                let dy = cur.y - DRAG_START_CUR_Y.load(Ordering::Acquire);
                let x = DRAG_START_WIN_X.load(Ordering::Acquire) + dx;
                let y = DRAG_START_WIN_Y.load(Ordering::Acquire) + dy;
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOZORDER,
                );
            }
        }
    }

    pub fn end_drag() {
        DRAGGING.store(false, Ordering::Release);
    }

    pub fn dock_to_bottom() {
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return;
        }
        let mut work = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut win = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            if SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                &mut work as *mut RECT as *mut core::ffi::c_void,
                0,
            ) != 0
                && GetWindowRect(hwnd, &mut win) != 0
            {
                let w = win.right - win.left;
                let h = win.bottom - win.top;
                let x = work.left + ((work.right - work.left) - w) / 2;
                let y = work.bottom - h - 12;
                SetWindowPos(
                    hwnd,
                    HWND_TOPMOST,
                    x,
                    y,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
        }
    }

    pub fn get_position() -> Option<(i32, i32)> {
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return None;
        }
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            if GetWindowRect(hwnd, &mut rect) != 0 {
                Some((rect.left, rect.top))
            } else {
                None
            }
        }
    }

    pub fn set_position(x: i32, y: i32) {
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return;
        }
        let mut work = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let mut win = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        unsafe {
            let (mut target_x, mut target_y) = (x, y);
            if SystemParametersInfoW(
                SPI_GETWORKAREA,
                0,
                &mut work as *mut RECT as *mut core::ffi::c_void,
                0,
            ) != 0
                && GetWindowRect(hwnd, &mut win) != 0
            {
                let w = win.right - win.left;
                let h = win.bottom - win.top;
                let max_x = (work.right - w).max(work.left);
                let max_y = (work.bottom - h).max(work.top);
                target_x = x.clamp(work.left, max_x);
                target_y = y.clamp(work.top, max_y);
            }
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                target_x,
                target_y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    pub fn apply_opacity(opacity: f32) {
        let alpha = (opacity.clamp(0.45, 1.0) * 255.0).round() as u8;
        LAST_OPACITY.store(alpha as usize, Ordering::Release);
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return;
        }
        unsafe {
            SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        }
    }

    pub fn inject_unicode(text: &str) {
        ensure_target_focused();
        let mut inputs: Vec<INPUT> = Vec::with_capacity(text.len() * 2);
        for unit in text.encode_utf16() {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
        if !inputs.is_empty() {
            unsafe {
                SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
            }
        }
    }

    pub fn inject_vk(key: ControlKey) {
        ensure_target_focused();
        let vk = match key {
            ControlKey::Backspace => VK_BACK,
            ControlKey::Enter => VK_RETURN,
            ControlKey::Space => VK_SPACE,
            ControlKey::Left => VK_LEFT,
            ControlKey::Right => VK_RIGHT,
            ControlKey::Tab => VK_TAB,
        };
        let inputs = [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: 0, time: 0, dwExtraInfo: 0 },
                },
            },
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: vk,
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            },
        ];
        unsafe {
            SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
        }
    }

    pub fn inject_replace(backspaces: usize, text: &str) {
        if backspaces == 0 && text.is_empty() {
            return;
        }
        ensure_target_focused();
        let utf16_len = text.encode_utf16().count();
        let mut inputs: Vec<INPUT> = Vec::with_capacity((backspaces + utf16_len) * 2);
        for _ in 0..backspaces {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: VK_BACK, wScan: 0, dwFlags: 0, time: 0, dwExtraInfo: 0 },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: VK_BACK,
                        wScan: 0,
                        dwFlags: KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
        for unit in text.encode_utf16() {
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
            inputs.push(INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT {
                        wVk: 0,
                        wScan: unit,
                        dwFlags: KEYEVENTF_UNICODE | KEYEVENTF_KEYUP,
                        time: 0,
                        dwExtraInfo: 0,
                    },
                },
            });
        }
        if !inputs.is_empty() {
            unsafe {
                SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
            }
        }
    }
}

impl PlatformBridge for WindowsBridge {
    fn configure_floating_window(&self, _title: &str) {
        #[cfg(windows)]
        win32::apply_floating_style();
    }

    fn remember_foreground_target(&self) {
        #[cfg(windows)]
        win32::remember_foreground_target();
    }

    fn begin_window_drag(&self) {
        #[cfg(windows)]
        win32::begin_drag();
    }

    fn update_window_drag(&self) {
        #[cfg(windows)]
        win32::update_drag();
    }

    fn end_window_drag(&self) {
        #[cfg(windows)]
        win32::end_drag();
    }

    fn dock_to_bottom(&self) {
        #[cfg(windows)]
        win32::dock_to_bottom();
    }

    fn get_window_position(&self) -> Option<(i32, i32)> {
        #[cfg(windows)]
        {
            win32::get_position()
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn set_window_position(&self, x: i32, y: i32) {
        #[cfg(windows)]
        win32::set_position(x, y);
        #[cfg(not(windows))]
        let _ = (x, y);
    }

    fn set_window_opacity(&self, opacity: f32) {
        #[cfg(windows)]
        win32::apply_opacity(opacity);
        #[cfg(not(windows))]
        let _ = opacity;
    }

    fn send_text(&self, text: &str) {
        #[cfg(windows)]
        win32::inject_unicode(text);
        #[cfg(not(windows))]
        println!("[preview-inject] {text}");
    }

    fn replace_text(&self, backspaces: usize, text: &str) {
        #[cfg(windows)]
        win32::inject_replace(backspaces, text);
        #[cfg(not(windows))]
        println!("[preview-replace] -{backspaces} +{text}");
    }

    fn send_control_key(&self, key: ControlKey) {
        #[cfg(windows)]
        win32::inject_vk(key);
        #[cfg(not(windows))]
        println!("[preview-key] {key:?}");
    }
}
