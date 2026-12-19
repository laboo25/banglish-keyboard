pub mod windows_inject;

/// Abstracts OS-level text injection and floating window behavior
/// so the core keyboard logic stays cleanly decoupled from Win32 APIs.
pub trait PlatformBridge {
    /// Permanently applies frameless, always-on-top, no-activate flags on Windows.
    fn configure_floating_window(&self, title: &str);

    /// Tracks the last focused non-keyboard window so typing always lands there.
    fn remember_foreground_target(&self);

    /// Starts cursor-tracked drag (avoids WM_NCLBUTTONDOWN capture bugs with NOACTIVATE).
    fn begin_window_drag(&self);

    /// Moves the floating window to follow the cursor/touch point while dragging.
    fn update_window_drag(&self);

    /// Ends cursor-tracked drag.
    fn end_window_drag(&self);

    /// Docks the floating keyboard centered just above the Windows taskbar.
    fn dock_to_bottom(&self);

    /// Reads current top-left screen position of the floating window.
    fn get_window_position(&self) -> Option<(i32, i32)>;

    /// Restores top-left screen position, clamped to visible work area.
    fn set_window_position(&self, x: i32, y: i32);

    /// Updates window opacity (0.45 ..= 1.0).
    fn set_window_opacity(&self, opacity: f32);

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
