/// Low-level Win32 `SendInput` helpers for Gboard-grade Unicode typing and atomic word replacement.
///
/// Key reliability guarantees on Windows (Notepad, Win11 Notepad, Chrome/Edge, Electron, Word):
/// 1. NEVER mix `VK_BACK` and `KEYEVENTF_UNICODE` inside the same `SendInput` array.
/// 2. Wait briefly after deleting (`VK_BACK`) before injecting replacement text so async editors settle.
/// 3. Chunk `KEYEVENTF_UNICODE` by complete Unicode scalar values (keeping UTF-16 surrogate pairs together).
/// 4. Send a trailing space as real `VK_SPACE` so editors commit word boundaries cleanly.

/// Splits a single trailing ASCII space so it can be emitted as a genuine `VK_SPACE` event.
fn split_trailing_space(text: &str) -> (&str, bool) {
    match text.strip_suffix(' ') {
        Some(body) => (body, true),
        None => (text, false),
    }
}

/// Groups a string into slices of at most `max_chars` complete Unicode scalar values
/// (never splitting a UTF-16 surrogate pair across `SendInput` calls).
fn chunk_by_chars(text: &str, max_chars: usize) -> Vec<&str> {
    if text.is_empty() || max_chars == 0 {
        return Vec::new();
    }
    let mut chunks = Vec::new();
    let mut start = 0;
    let mut count = 0;
    for (idx, _) in text.char_indices() {
        if count == max_chars {
            chunks.push(&text[start..idx]);
            start = idx;
            count = 0;
        }
        count += 1;
    }
    chunks.push(&text[start..]);
    chunks
}

#[cfg(windows)]
mod win32 {
    use super::{chunk_by_chars, split_trailing_space};
    use crate::platform::ControlKey;
    use std::mem::size_of;
    use std::thread::sleep;
    use std::time::Duration;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
        VK_BACK, VK_LEFT, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB,
    };

    const MAX_UNICODE_CHARS_PER_BATCH: usize = 4;
    const MAX_BACKSPACES_PER_BATCH: usize = 8;

    fn send_inputs(inputs: &[INPUT]) {
        if inputs.is_empty() {
            return;
        }
        let mut offset = 0;
        while offset < inputs.len() {
            let remaining = &inputs[offset..];
            let sent = unsafe {
                SendInput(remaining.len() as u32, remaining.as_ptr(), size_of::<INPUT>() as i32)
            } as usize;
            if sent == 0 {
                break;
            }
            offset += sent;
        }
    }

    fn make_unicode_pair(unit: u16) -> [INPUT; 2] {
        [
            INPUT {
                r#type: INPUT_KEYBOARD,
                Anonymous: INPUT_0 {
                    ki: KEYBDINPUT { wVk: 0, wScan: unit, dwFlags: KEYEVENTF_UNICODE, time: 0, dwExtraInfo: 0 },
                },
            },
            INPUT {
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
            },
        ]
    }

    fn make_vk_pair(vk: u16) -> [INPUT; 2] {
        [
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
        ]
    }

    fn send_backspaces(count: usize) {
        let mut left = count;
        while left > 0 {
            let batch = left.min(MAX_BACKSPACES_PER_BATCH);
            let mut inputs = Vec::with_capacity(batch * 2);
            for _ in 0..batch {
                inputs.extend_from_slice(&make_vk_pair(VK_BACK));
            }
            send_inputs(&inputs);
            left -= batch;
            if left > 0 {
                sleep(Duration::from_millis(4));
            }
        }
    }

    fn send_unicode_chunked(body: &str) {
        if body.is_empty() {
            return;
        }
        let chunks = chunk_by_chars(body, MAX_UNICODE_CHARS_PER_BATCH);
        let total = chunks.len();
        for (idx, chunk) in chunks.into_iter().enumerate() {
            let mut inputs = Vec::with_capacity(chunk.encode_utf16().count() * 2);
            for unit in chunk.encode_utf16() {
                inputs.extend_from_slice(&make_unicode_pair(unit));
            }
            send_inputs(&inputs);
            if idx + 1 < total {
                sleep(Duration::from_millis(2));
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
        let inputs = make_vk_pair(vk);
        send_inputs(&inputs);
    }

    pub fn inject_unicode(text: &str) {
        if text.is_empty() {
            return;
        }
        let (body, trailing_space) = split_trailing_space(text);
        if !body.is_empty() {
            send_unicode_chunked(body);
        }
        if trailing_space {
            if !body.is_empty() {
                sleep(Duration::from_millis(2));
            }
            inject_vk(ControlKey::Space);
        }
    }

    pub fn inject_replace(backspaces: usize, text: &str) {
        if backspaces == 0 && text.is_empty() {
            return;
        }
        if backspaces > 0 {
            send_backspaces(backspaces);
            if !text.is_empty() {
                // Let Chromium/Electron/Word/Win11 Notepad finish deleting before new text arrives.
                sleep(Duration::from_millis(12));
            }
        }
        if !text.is_empty() {
            inject_unicode(text);
        }
    }
}

#[cfg(windows)]
pub use win32::{inject_replace, inject_unicode, inject_vk};

#[cfg(test)]
mod tests {
    use super::{chunk_by_chars, split_trailing_space};

    #[test]
    fn splits_single_trailing_space() {
        assert_eq!(split_trailing_space("বাংলাদেশ "), ("বাংলাদেশ", true));
        assert_eq!(split_trailing_space("বাংলাদেশ"), ("বাংলাদেশ", false));
        assert_eq!(split_trailing_space(" "), ("", true));
        assert_eq!(split_trailing_space(""), ("", false));
    }

    #[test]
    fn chunks_unicode_without_splitting_scalars_or_surrogates() {
        assert_eq!(chunk_by_chars("বাংলাদেশ", 4), vec!["বাংল", "াদেশ"]);
        assert_eq!(chunk_by_chars("a😊b❤️c", 2), vec!["a😊", "b❤", "️c"]);
        assert_eq!(chunk_by_chars("ক", 4), vec!["ক"]);
        assert!(chunk_by_chars("", 4).is_empty());
    }
}
