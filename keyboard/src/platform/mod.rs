pub mod windows_dock;
pub mod windows_inject;
pub mod windows_input;
pub mod windows_sound;
pub mod windows_tray;

pub use windows_dock::DockZone;
pub use windows_tray::TrayAction;

/// Abstracts OS-level text injection and floating window behavior
/// so the core keyboard logic stays cleanly decoupled from Win32 APIs.
pub trait PlatformBridge {
    /// Permanently applies frameless, always-on-top, no-activate flags on Windows.
    fn configure_floating_window(&self, title: &str);

    /// Tracks the last focused non-keyboard window; returns true when target window changed.
    fn remember_foreground_target(&self) -> bool;

    /// Stores the active display's DPI scale factor for crisp multi-monitor docking & snapping.
    fn set_display_scale(&self, scale: f32);

    /// Starts cursor-tracked drag (avoids WM_NCLBUTTONDOWN capture bugs with NOACTIVATE).
    fn begin_window_drag(&self);

    /// Moves the floating window to follow the cursor/touch point with magnetic edge snapping.
    fn update_window_drag(&self);

    /// Ends cursor-tracked drag and returns the snapped position plus matched dock zone if any.
    fn end_window_drag(&self) -> Option<(i32, i32, Option<DockZone>)>;

    /// Docks the floating keyboard to any corner or bottom-center on the active monitor.
    fn dock_to_zone(&self, zone: DockZone);

    /// Reads current top-left screen position of the floating window.
    fn get_window_position(&self) -> Option<(i32, i32)>;

    /// Restores top-left screen position, clamped to the nearest visible monitor work area.
    fn set_window_position(&self, x: i32, y: i32);

    /// Updates window opacity (0.45 ..= 1.0).
    fn set_window_opacity(&self, opacity: f32);

    /// Registers System Tray icon and global `Win+Shift+B` show/hide hotkey.
    fn init_tray_and_hotkey(&self);

    /// Removes System Tray icon and unregisters global hotkey on exit.
    fn cleanup_tray_and_hotkey(&self);

    /// Polls queued tray/hotkey action safely on the Slint UI thread.
    fn poll_tray_action(&self) -> TrayAction;

    /// Toggles keyboard visibility using `SW_SHOWNOACTIVATE` / `SW_HIDE`.
    fn toggle_keyboard_visibility(&self) -> bool;

    /// Injects a Unicode string (Bangla, English, emoji) into the focused app.
    fn send_text(&self, text: &str);

    /// Atomically deletes `backspaces` characters and injects `text` in a single OS event batch
    /// so live phonetic Bangla typing transforms characters with zero flicker.
    fn replace_text(&self, backspaces: usize, text: &str);

    /// Sends a virtual control key (Backspace, Enter, Left, Right, Tab).
    fn send_control_key(&self, key: ControlKey);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKey {
    Backspace,
    Enter,
    Space,
    Left,
    Right,
    Tab,
}

pub fn create_platform_bridge() -> Box<dyn PlatformBridge> {
    Box::new(windows_inject::WindowsBridge::new())
}
