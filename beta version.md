# Beta Version Plan (`beta version.md`) — v0.2.0

Target version: `0.2.0` (bump in `version.json`, `keyboard/Cargo.toml`, `keyboard/ui/styles/theme.slint`, `package.json`, and GitHub Release filename).

## Planned Beta Features
1. **[DONE — v0.2.0] Embedded Bangla Font Asset & Window Icon**: Bundled SIL OFL `Noto Sans Bengali` (Regular & Bold TTF) inside `keyboard/ui/fonts/` and linked `keyboard/assets/bornoboard.png` as Slint `MainWindow.icon` so Bangla renders identically on minimal Windows installs.
2. **[DONE — v0.4.0] Real-Time Phonetic Dictionary Expansion**: Embedded single-source JSON frequency dictionary (`keyboard/config/bangla_dict.json`, 686 everyday Bangla words, expandable to 15k+ without code changes) with adaptive recent-word + exact/prefix ranking in both Rust and simulator.
3. **[DONE — v0.3.0] System Tray & Global Hotkey**: Native zero-extra-dependency Win32 System Tray icon (`Shell_NotifyIconW`) with left-click/context-menu Show/Hide toggle (`Win+Shift+B` via `RegisterHotKey`) and per-user Launch on Windows Startup registry toggle.
4. **[DONE — v0.5.0] Settings Persistence & Live/Safe Mode Toggle**: Persist `(x, y)`, size, opacity, theme, layout, sound, recent words, and `liveTyping` toggle (`Live` atomic typing vs `Safe` buffer mode for games/passwords) with automatic finalize on target Windows app switch.
5. **[DONE — v0.6.0] Magnetic Edge Docking & Multi-Monitor DPI**: Snap cleanly to bottom-center, bottom-left, bottom-right, top-left, or top-right across mixed-DPI Windows displays using `MonitorFromWindow`/`MonitorFromPoint` + magnetic drag threshold (`windows_dock.rs`).
6. **[DONE — v0.7.0] Touch Pro Typing & Smart Avro Phonetic Engine**: Added Backspace hold-to-repeat (`360ms`/`70ms`), Spacebar horizontal cursor scrubbing (`VK_LEFT`/`VK_RIGHT`), long-press alternate character popovers in Slint + simulator, plus upgraded Avro rules (`aa`/`Aa`/`ee`/`oo`/`aZ`/`oZ`), phonetic-skeleton fuzzy ranking (`aap`/`Aap`/`app` → `অ্যাপ`), and ~100 new everyday tech/chat dictionary entries.
7. **Automated Portable ZIP + SHA256 Checksum**: Extend `.github/workflows/cargo.yml` with changelog notes and optional installer packaging in every GitHub Release.
