use super::{ControlKey, DockZone, PlatformBridge, TrayAction};

/// Win32 implementation guaranteeing:
/// 1. Reliable main-window discovery (`EnumWindows` filtering out tiny/owned helper HWNDs).
/// 2. Permanent `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_LAYERED`
///    + `GWLP_WNDPROC` returning `MA_NOACTIVATE` (mouse) and `PA_NOACTIVATE` (touch/pen).
/// 3. Capture-safe window dragging via `GetCursorPos` + `SetWindowPos` with magnetic edge snap.
/// 4. Multi-monitor DPI-aware corner/edge docking via `MonitorFromWindow`/`MonitorFromPoint`.
/// 5. Foreground target restoration before `SendInput(KEYEVENTF_UNICODE)`.
pub struct WindowsBridge;

impl WindowsBridge {
    pub fn new() -> Self {
        Self
    }
}

#[cfg(windows)]
mod win32 {
    use crate::platform::windows_dock::{
        clamp_to_rect, dock_position, snap_drag_position, win32 as dock_win32, DockZone,
    };
    use std::sync::atomic::{AtomicBool, AtomicI32, AtomicIsize, AtomicU32, AtomicUsize, Ordering};
    use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
    use windows_sys::Win32::System::Threading::GetCurrentProcessId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, EnumWindows, GetCursorPos, GetForegroundWindow, GetWindow,
        GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
        SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW, SetWindowPos,
        GWL_EXSTYLE, GWLP_WNDPROC, GW_OWNER, HWND_TOPMOST, LWA_ALPHA, MA_NOACTIVATE,
        SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WM_MOUSEACTIVATE,
        WNDPROC, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    const WM_POINTERACTIVATE: u32 = 0x024B;
    const PA_NOACTIVATE: LRESULT = 3;

    static SELF_HWND: AtomicIsize = AtomicIsize::new(0);
    static LAST_TARGET_HWND: AtomicIsize = AtomicIsize::new(0);
    static ORIG_WNDPROC: AtomicUsize = AtomicUsize::new(0);
    static LAST_OPACITY: AtomicUsize = AtomicUsize::new(245); // ~0.96
    static DISPLAY_SCALE_PCT: AtomicU32 = AtomicU32::new(100);

    // Cursor-tracked drag state (avoids modal WM_NCLBUTTONDOWN capture conflicts).
    static DRAGGING: AtomicBool = AtomicBool::new(false);
    static DRAG_START_CUR_X: AtomicI32 = AtomicI32::new(0);
    static DRAG_START_CUR_Y: AtomicI32 = AtomicI32::new(0);
    static DRAG_START_WIN_X: AtomicI32 = AtomicI32::new(0);
    static DRAG_START_WIN_Y: AtomicI32 = AtomicI32::new(0);
    static DRAG_WIN_W: AtomicI32 = AtomicI32::new(680);
    static DRAG_WIN_H: AtomicI32 = AtomicI32::new(296);

    pub fn set_scale(scale: f32) {
        let pct = (scale.max(1.0) * 100.0).round() as u32;
        DISPLAY_SCALE_PCT.store(pct, Ordering::Release);
    }

    fn current_scale() -> f32 {
        (DISPLAY_SCALE_PCT.load(Ordering::Acquire) as f32 / 100.0).max(1.0)
    }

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
        if let Some(res) = crate::platform::windows_tray::handle_message(hwnd, msg, wparam, lparam) {
            return res;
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

    pub fn find_self_hwnd() -> HWND {
        let cached = SELF_HWND.load(Ordering::Acquire) as HWND;
        if !cached.is_null() && unsafe { IsWindow(cached) != 0 } {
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

    pub fn remember_foreground_target() -> bool {
        let fg = unsafe { GetForegroundWindow() };
        if fg.is_null() {
            return false;
        }
        let mut fg_pid: u32 = 0;
        unsafe { GetWindowThreadProcessId(fg, &mut fg_pid) };
        let self_pid = unsafe { GetCurrentProcessId() };
        if fg_pid != 0 && fg_pid != self_pid {
            let prev = LAST_TARGET_HWND.swap(fg as isize, Ordering::AcqRel);
            return prev != 0 && prev != fg as isize;
        }
        false
    }

    pub fn ensure_target_focused() {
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
                std::thread::sleep(std::time::Duration::from_millis(12));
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
                DRAG_WIN_W.store((rect.right - rect.left).max(200), Ordering::Release);
                DRAG_WIN_H.store((rect.bottom - rect.top).max(120), Ordering::Release);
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
                let raw_x = DRAG_START_WIN_X.load(Ordering::Acquire) + dx;
                let raw_y = DRAG_START_WIN_Y.load(Ordering::Acquire) + dy;
                let w = DRAG_WIN_W.load(Ordering::Acquire);
                let h = DRAG_WIN_H.load(Ordering::Acquire);
                let work = dock_win32::work_area_for_point(cur.x, cur.y);
                let scale = current_scale();
                let margin = dock_win32::scaled_px(12, scale);
                let threshold = dock_win32::scaled_px(20, scale);
                let (x, y, _) = snap_drag_position(work, raw_x, raw_y, w, h, margin, threshold);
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

    pub fn end_drag() -> Option<(i32, i32, Option<DockZone>)> {
        DRAGGING.store(false, Ordering::Release);
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return None;
        }
        let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if unsafe { GetWindowRect(hwnd, &mut rect) } == 0 {
            return None;
        }
        let w = rect.right - rect.left;
        let h = rect.bottom - rect.top;
        let work = dock_win32::work_area_for_window(hwnd);
        let scale = current_scale();
        let margin = dock_win32::scaled_px(12, scale);
        let threshold = dock_win32::scaled_px(24, scale);
        let (x, y, matched) =
            snap_drag_position(work, rect.left, rect.top, w, h, margin, threshold);
        if matched.is_some() {
            unsafe {
                SetWindowPos(hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
            }
        }
        Some((x, y, matched))
    }

    pub fn dock_to_zone(zone: DockZone) {
        let hwnd = find_self_hwnd();
        if hwnd.is_null() {
            return;
        }
        let mut win = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        if unsafe { GetWindowRect(hwnd, &mut win) } == 0 {
            return;
        }
        let w = win.right - win.left;
        let h = win.bottom - win.top;
        let work = dock_win32::work_area_for_window(hwnd);
        let margin = dock_win32::scaled_px(12, current_scale());
        let (x, y) = dock_position(work, w, h, zone, margin);
        unsafe {
            SetWindowPos(hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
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
        let mut win = RECT { left: 0, top: 0, right: 0, bottom: 0 };
        let (target_x, target_y) = if unsafe { GetWindowRect(hwnd, &mut win) } != 0 {
            let w = win.right - win.left;
            let h = win.bottom - win.top;
            // Clamp against whichever monitor is nearest `(x, y)` (recovers cleanly if a display unplugged).
            let work = dock_win32::work_area_for_point(x + w / 2, y + h / 2);
            clamp_to_rect(work, x, y, w, h)
        } else {
            (x, y)
        };
        unsafe {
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
}

impl PlatformBridge for WindowsBridge {
    fn configure_floating_window(&self, _title: &str) {
        #[cfg(windows)]
        win32::apply_floating_style();
    }

    fn remember_foreground_target(&self) -> bool {
        #[cfg(windows)]
        {
            win32::remember_foreground_target()
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    fn set_display_scale(&self, scale: f32) {
        #[cfg(windows)]
        win32::set_scale(scale);
        #[cfg(not(windows))]
        let _ = scale;
    }

    fn begin_window_drag(&self) {
        #[cfg(windows)]
        win32::begin_drag();
    }

    fn update_window_drag(&self) {
        #[cfg(windows)]
        win32::update_drag();
    }

    fn end_window_drag(&self) -> Option<(i32, i32, Option<DockZone>)> {
        #[cfg(windows)]
        {
            win32::end_drag()
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn dock_to_zone(&self, zone: DockZone) {
        #[cfg(windows)]
        win32::dock_to_zone(zone);
        #[cfg(not(windows))]
        let _ = zone;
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

    fn init_tray_and_hotkey(&self) {
        #[cfg(windows)]
        crate::platform::windows_tray::init(win32::find_self_hwnd());
    }

    fn cleanup_tray_and_hotkey(&self) {
        crate::platform::windows_tray::cleanup();
    }

    fn poll_tray_action(&self) -> TrayAction {
        crate::platform::windows_tray::poll_action()
    }

    fn toggle_keyboard_visibility(&self) -> bool {
        #[cfg(windows)]
        {
            crate::platform::windows_tray::toggle_visibility(win32::find_self_hwnd())
        }
        #[cfg(not(windows))]
        {
            true
        }
    }

    fn send_text(&self, text: &str) {
        #[cfg(windows)]
        {
            win32::ensure_target_focused();
            crate::platform::windows_input::inject_unicode(text);
        }
        #[cfg(not(windows))]
        println!("[preview-inject] {text}");
    }

    fn replace_text(&self, backspaces: usize, text: &str) {
        #[cfg(windows)]
        {
            win32::ensure_target_focused();
            crate::platform::windows_input::inject_replace(backspaces, text);
        }
        #[cfg(not(windows))]
        println!("[preview-replace] -{backspaces} +{text}");
    }

    fn send_control_key(&self, key: ControlKey) {
        #[cfg(windows)]
        {
            win32::ensure_target_focused();
            crate::platform::windows_input::inject_vk(key);
        }
        #[cfg(not(windows))]
        println!("[preview-key] {key:?}");
    }
}
