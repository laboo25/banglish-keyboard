use super::{ControlKey, PlatformBridge};

/// Win32 implementation using WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW
/// and SendInput(KEYEVENTF_UNICODE) for lossless Bangla UTF-16 delivery.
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
    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VK_BACK, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GetWindowLongPtrW, ReleaseCapture, SendMessageW, SetLayeredWindowAttributes,
        SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, HTCAPTION, HWND_TOPMOST, LWA_ALPHA,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WM_NCLBUTTONDOWN, WS_EX_LAYERED,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
    };

    fn wide(value: &str) -> Vec<u16> {
        value.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn find_self_hwnd(title: &str) -> HWND {
        let wide_title = wide(title);
        unsafe { FindWindowW(std::ptr::null(), wide_title.as_ptr()) }
    }

    pub fn apply_floating_style(title: &str) {
        let hwnd = find_self_hwnd(title);
        if hwnd.is_null() {
            return;
        }
        unsafe {
            let current = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let next = current
                | (WS_EX_NOACTIVATE as isize)
                | (WS_EX_TOOLWINDOW as isize)
                | (WS_EX_LAYERED as isize)
                | (WS_EX_TOPMOST as isize);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, next);
            SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
        }
    }

    pub fn drag_window(title: &str) {
        let hwnd = find_self_hwnd(title);
        if hwnd.is_null() {
            return;
        }
        unsafe {
            ReleaseCapture();
            SendMessageW(hwnd, WM_NCLBUTTONDOWN, HTCAPTION as usize, 0);
        }
    }

    pub fn apply_opacity(title: &str, opacity: f32) {
        let hwnd = find_self_hwnd(title);
        if hwnd.is_null() {
            return;
        }
        let alpha = (opacity.clamp(0.45, 1.0) * 255.0).round() as u8;
        unsafe {
            SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA);
        }
    }

    pub fn inject_unicode(text: &str) {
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
}

impl PlatformBridge for WindowsBridge {
    fn configure_floating_window(&self, title: &str) {
        #[cfg(windows)]
        win32::apply_floating_style(title);
        #[cfg(not(windows))]
        let _ = title;
    }

    fn begin_window_drag(&self) {
        #[cfg(windows)]
        win32::drag_window("BornoBoard");
    }

    fn set_window_opacity(&self, opacity: f32) {
        #[cfg(windows)]
        win32::apply_opacity("BornoBoard", opacity);
        #[cfg(not(windows))]
        let _ = opacity;
    }

    fn send_text(&self, text: &str) {
        #[cfg(windows)]
        win32::inject_unicode(text);
        #[cfg(not(windows))]
        println!("[preview-inject] {text}");
    }

    fn send_control_key(&self, key: ControlKey) {
        #[cfg(windows)]
        win32::inject_vk(key);
        #[cfg(not(windows))]
        println!("[preview-key] {key:?}");
    }
}
