pub mod windows_inject;

/// Abstracts OS-level text injection and floating window behavior
/// so the core keyboard logic stays cleanly decoupled from Win32 APIs.
pub trait PlatformBridge {
    /// Permanently applies frameless, always-on-top, no-activate flags on Windows.
    fn configure_floating_window(&self, title: &str);

    /// Starts native OS dragging when the user grabs the headless drag handle.
    fn begin_window_drag(&self);

    /// Updates window opacity (0.45 ..= 1.0).
    fn set_window_opacity(&self, opacity: f32);

    /// Injects a Unicode string (Bangla, English, emoji) into the focused app.
    fn send_text(&self, text: &str);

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
