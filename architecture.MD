# BornoBoard Architecture (`architecture.MD`)

Version: `0.1.0`

## High-Level Separation
- `keyboard/` — **Main Windows Desktop Application** (Rust + Slint, native binary, zero webview, zero Electron, zero React).
- `src/` — **Browser Simulation Workbench** (React + TypeScript + Tailwind CSS, used exclusively to simulate and inspect the floating Windows touch/mouse keyboard directly in a browser).
- `.github/workflows/cargo.yml` — Automated Windows x64 Cargo build & GitHub Release pipeline targeting `keyboard/Cargo.toml`.

## Main App (`keyboard/`) Module & Registry Layout
```
keyboard/
├── Cargo.toml                         # Crate manifest (version 0.1.0, MIT/Apache-2.0)
├── build.rs                           # Compiles Slint UI at build time
├── src/
│   ├── main.rs                        # Bootstraps registries, Slint window, callbacks
│   ├── platform/
│   │   ├── mod.rs                     # Platform trait & factory
│   │   └── windows_inject.rs          # Win32 headless topmost NOACTIVATE + SendInput Unicode
│   └── registry/
│       ├── mod.rs                     # AppRegistry unifying layouts, themes, engine
│       ├── layout_registry.rs         # Bangla Phonetic, Fixed Bangla, EN, Symbols, Emoji
│       ├── theme_registry.rs          # Daylight, Midnight, Soft Slate, Forest Mint
│       └── bangla_engine.rs           # Phonetic transliterator, conjuncts, suggestions
└── ui/
    ├── styles/
    │   └── theme.slint                # Global styling tokens, typography, version constant
    ├── components/
    │   ├── drag_handle.slint          # Headless drag strip, opacity/size/pin/close
    │   ├── suggestion_bar.slint       # Gboard-style candidate bar & mode switch
    │   └── key_button.slint           # Reusable key cap with press bubble & long-press
    └── main.slint                     # Floating keyboard window assembly
```

## Windows Headless Floating Mechanics
1. **Frameless (`no-frame: true`)**: No OS title bar or window chrome.
2. **Always-on-top (`always-on-top: true` / `WS_EX_TOPMOST`)**: Floats over Notepad, Chrome, Word, Explorer, and fullscreen borderless apps.
3. **Focus Preservation (`WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`)**: Touching or clicking keys never steals keyboard focus from the target Windows app and hides the keyboard from Alt+Tab.
4. **Movable Anywhere**: Dragging the top `drag_handle.slint` bar invokes native `ReleaseCapture` + `SendMessageW(WM_NCLBUTTONDOWN, HTCAPTION)` on Windows for zero-jitter hardware-accelerated dragging.
5. **Direct Unicode Injection**: `SendInput` with `KEYEVENTF_UNICODE` sends exact UTF-16 Bangla code points (including `্` hasanta, vowel kars, and conjunct sequences) without requiring OS-level IME switching.
