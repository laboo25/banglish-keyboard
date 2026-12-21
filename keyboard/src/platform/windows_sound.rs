use std::sync::OnceLock;

const SAMPLE_RATE: u32 = 22_050;

/// Plays a subtle, non-blocking in-memory key-tap click on Windows via `winmm.dll`.
/// Uses synthesized PCM WAV bytes stored in a 2-byte aligned `Vec<u16>` so zero external
/// audio crates or bundled `.wav` assets are needed.
pub fn play_key_click(is_modifier: bool) {
    #[cfg(windows)]
    {
        let wav = if is_modifier {
            modifier_click_wav()
        } else {
            key_click_wav()
        };
        // SAFETY: `wav` lives for the entire process (`OnceLock`), is 2-byte aligned (`Vec<u16>`),
        // and contains a complete valid PCM WAV buffer. `SND_MEMORY | SND_ASYNC | SND_NODEFAULT`
        // returns immediately without blocking the Slint UI thread.
        unsafe {
            win32::PlaySoundW(
                wav.as_ptr(),
                std::ptr::null_mut(),
                win32::SND_MEMORY | win32::SND_ASYNC | win32::SND_NODEFAULT,
            );
        }
    }
    #[cfg(not(windows))]
    {
        let _ = is_modifier;
    }
}

#[cfg(windows)]
mod win32 {
    use core::ffi::c_void;

    pub const SND_ASYNC: u32 = 0x0001;
    pub const SND_NODEFAULT: u32 = 0x0002;
    pub const SND_MEMORY: u32 = 0x0004;

    #[link(name = "winmm")]
    extern "system" {
        pub fn PlaySoundW(psz_sound: *const u16, hmod: *mut c_void, fdw_sound: u32) -> i32;
    }
}

#[cfg(any(windows, test))]
fn key_click_wav() -> &'static [u16] {
    static WAV: OnceLock<Vec<u16>> = OnceLock::new();
    WAV.get_or_init(|| synthesize_click_wav(1180.0, 22, 0.22))
}

#[cfg(any(windows, test))]
fn modifier_click_wav() -> &'static [u16] {
    static WAV: OnceLock<Vec<u16>> = OnceLock::new();
    WAV.get_or_init(|| synthesize_click_wav(720.0, 28, 0.20))
}

#[cfg(any(windows, test))]
fn synthesize_click_wav(freq_hz: f32, duration_ms: u32, peak_gain: f32) -> Vec<u16> {
    let sample_count = ((SAMPLE_RATE * duration_ms) / 1000) as usize;
    let data_bytes = (sample_count * 2) as u32;
    let mut bytes = Vec::with_capacity(44 + data_bytes as usize);

    // RIFF/WAVE PCM header (mono, 16-bit LE, 22050 Hz)
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // Mono
    bytes.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes()); // Byte rate
    bytes.extend_from_slice(&2u16.to_le_bytes()); // Block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // Bits per sample
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_bytes.to_le_bytes());

    let tau = core::f32::consts::TAU;
    for i in 0..sample_count {
        let t = i as f32 / SAMPLE_RATE as f32;
        let progress = i as f32 / sample_count.max(1) as f32;
        // Fast attack + crisp exponential decay (soft touch-keyboard tick, no harsh pop)
        let attack = (progress * 18.0).min(1.0);
        let decay = (-progress * 9.0).exp();
        let glide = freq_hz * (1.0 - 0.35 * progress);
        let sample = (tau * glide * t).sin() * attack * decay * peak_gain;
        let pcm = (sample.clamp(-1.0, 1.0) * i16::MAX as f32) as i16;
        bytes.extend_from_slice(&pcm.to_le_bytes());
    }

    // Pack into Vec<u16> to satisfy `PlaySoundW` pointer alignment strictly.
    bytes
        .chunks_exact(2)
        .map(|chunk| u16::from_ne_bytes([chunk[0], chunk[1]]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn synthesized_click_wav_has_valid_header_and_alignment() {
        for wav in [key_click_wav(), modifier_click_wav()] {
            let bytes: Vec<u8> = wav.iter().flat_map(|w| w.to_ne_bytes()).collect();
            assert_eq!(&bytes[0..4], b"RIFF");
            assert_eq!(&bytes[8..12], b"WAVE");
            assert_eq!(&bytes[12..16], b"fmt ");
            assert_eq!(&bytes[36..40], b"data");
            let data_size = u32::from_le_bytes(bytes[40..44].try_into().unwrap()) as usize;
            assert_eq!(bytes.len(), 44 + data_size);
            assert!(data_size > 200);
            assert!(bytes[44..].iter().any(|&b| b != 0));
        }
    }
}
