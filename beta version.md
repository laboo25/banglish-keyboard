# Beta Version Plan (`beta version.md`) — v0.2.0

Target version: `0.2.0` (bump in `version.json`, `keyboard/Cargo.toml`, `keyboard/ui/styles/theme.slint`, `package.json`, and GitHub Release filename).

## Planned Beta Features
1. **Embedded Bangla Font Asset**: Bundle SIL OFL `Hind Siliguri` or `Noto Sans Bengali` TTF directly inside `keyboard/ui/fonts/` so Bangla renders identically even on minimal Windows installs.
2. **Real-Time Phonetic Dictionary Expansion**: Load a compact open-source JSON frequency dictionary (15,000+ common Bangla words) into `bangla_engine.rs` with adaptive user-frequency learning.
3. **System Tray & Global Hotkey**: Free `tray-icon` crate with Show/Hide toggle (`Win+Shift+B`), opacity slider, and Launch on Windows Startup option.
4. **Settings Persistence**: Save floating `(x, y)` coordinates, monitor anchor, size tier, opacity, and theme to `%APPDATA%/BornoBoard/config.json`.
5. **Magnetic Edge Docking & Multi-Monitor DPI**: Snap cleanly to bottom-center, left/right thumb split, or top corners across mixed-DPI Windows displays.
6. **Hardware Touch & Pen Testing**: Validate Windows WM_POINTER / touch hold repeat, swipe-to-delete on backspace, and cursor scrubbing on the spacebar.
7. **Automated Portable ZIP + SHA256 Checksum**: Extend `.github/workflows/cargo.yml` with changelog notes and optional installer packaging in every GitHub Release.
