/// Low-level Win32 `SendInput` helpers for zero-flicker Unicode, atomic live replacement,
/// and virtual control key injection.
#[cfg(windows)]
mod win32 {
    use crate::platform::ControlKey;
    use std::mem::size_of;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VK_BACK, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB,
    };

    fn push_unicode_inputs(inputs: &mut Vec<INPUT>, text: &str) {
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
    }

    fn push_vk_inputs(inputs: &mut Vec<INPUT>, vk: u16) {
        inputs.push(INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: 0, time: 0, dwExtraInfo: 0 },
            },
        });
        inputs.push(INPUT {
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
        });
    }

    pub fn inject_unicode(text: &str) {
        if text.is_empty() {
            return;
        }
        let mut inputs = Vec::with_capacity(text.encode_utf16().count() * 2);
        push_unicode_inputs(&mut inputs, text);
        unsafe {
            SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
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

    pub fn inject_replace(backspaces: usize, text: &str) {
        if backspaces == 0 && text.is_empty() {
            return;
        }
        let utf16_len = text.encode_utf16().count();
        let mut inputs = Vec::with_capacity((backspaces + utf16_len) * 2);
        for _ in 0..backspaces {
            push_vk_inputs(&mut inputs, VK_BACK);
        }
        push_unicode_inputs(&mut inputs, text);
        unsafe {
            SendInput(inputs.len() as u32, inputs.as_ptr(), size_of::<INPUT>() as i32);
        }
    }
}

#[cfg(windows)]
pub use win32::{inject_replace, inject_unicode, inject_vk};
