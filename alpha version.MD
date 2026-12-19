# Alpha Release Checklist (`alpha version.MD`) — v0.1.0

Status: **All Alpha phases completed in code.** Ready to review and move to `beta version.md`.

## Phase 1 — Foundation & Registry Architecture
- [x] Created `theme.MD`, `project instruction.MD`, `architecture.MD`, `roadmap.MD`, `version.json`
- [x] Enforced strict `< 550` lines per file across Rust, Slint, and simulation files
- [x] Kept React strictly inside simulation (`src/`) and main app in `keyboard/`

## Phase 2 — Rust + Slint Core (`keyboard/`)
- [x] `keyboard/Cargo.toml` configured with free open-source crates (`slint`, `windows-sys`, `serde`, `serde_json`)
- [x] Central `registry/` modules: `layout_registry.rs`, `theme_registry.rs`, `bangla_engine.rs`
- [x] Platform layer: `windows_inject.rs` with `WS_EX_NOACTIVATE | WS_EX_TOPMOST | WS_EX_TOOLWINDOW` and UTF-16 `SendInput`
- [x] Global Slint styling file: `keyboard/ui/styles/theme.slint`
- [x] Reusable Slint UI components: `drag_handle.slint`, `suggestion_bar.slint`, `key_button.slint`, `main.slint`

## Phase 3 — Interactive Browser Simulation (`src/`)
- [x] Simulated Windows 11 desktop with live target editor window
- [x] Headless movable floating keyboard with drag strip, snap/float toggle, pin, opacity, size, and theme switch
- [x] Working Bangla Phonetic engine, Fixed Bangla layout, English, Bangla Digits/Symbols, and Emoji picker
- [x] Gboard-style key popups, long-press alternates, and optional Web Audio tap feedback
- [x] Built-in source explorer displaying real `keyboard/` Rust + Slint files and line counts

## Phase 4 — Automated Release Pipeline
- [x] `.github/workflows/cargo.yml` builds `keyboard/Cargo.toml` for Windows x64 on push/tag
- [x] Automatically names artifacts `BornoBoard-v0.1.0-windows-x64.exe`, `.zip`, and `SHA256SUMS.txt`
- [x] Automatically publishes to GitHub Releases on build success

## Next Step Notice
All Alpha (`0.1.0`) phases are complete. Open `beta version.md` and confirm when you are ready to start Beta (`0.2.0`).
