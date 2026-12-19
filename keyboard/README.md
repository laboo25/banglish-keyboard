# BornoBoard (বর্ণবোর্ড) — v0.1.0

Headless, movable, always-on-top Bangla touch & mouse keyboard for Windows, built with **Rust** and **Slint** (100% free and open-source).

## Requirements (Free & Open Source)
- Rust stable toolchain (`rustup`)
- Target: `x86_64-pc-windows-msvc` (for Windows binaries)
- On Linux/macOS, `cargo run` launches the floating Slint keyboard in preview mode (key events print to stdout instead of Win32 `SendInput`).

## Build & Run
```bash
cd keyboard
cargo run --release
```

## Windows Native Capabilities
- **Frameless Floating Window**: `no-frame: true` with custom drag strip (`ui/components/drag_handle.slint`).
- **Never Steals Focus**: Applies `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW` so clicking or tapping keys types straight into Notepad, Chrome, Word, or any active Windows app.
- **Native Hardware Dragging**: Uses `ReleaseCapture` + `SendMessageW(WM_NCLBUTTONDOWN, HTCAPTION)` for smooth touch and mouse movement across monitors.
- **Direct Unicode Bangla Injection**: Uses Win32 `SendInput` with `KEYEVENTF_UNICODE` to emit exact UTF-16 Bangla code points, vowel kars, hasanta (`্`), and conjuncts.

## Automated GitHub Releases
Pushing to `main` or tagging `v0.1.0` runs `.github/workflows/cargo.yml`, builds `keyboard/Cargo.toml` into `BornoBoard-v0.1.0-windows-x64.exe`, `.zip`, and `SHA256SUMS.txt`, and automatically publishes them to GitHub Releases.
