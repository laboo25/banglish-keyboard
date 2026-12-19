# Project Instructions (`project instruction.MD`)

Version: `0.1.0`

## Core Rules
1. **Main Application Language**: Rust + Slint inside `keyboard/`. React/Vite exists strictly for browser simulation and inspecting the architecture — never imported into or required by the main Rust desktop app.
2. **Zero Paid Dependencies**: Use only free, open-source tools and crates (MIT / Apache-2.0 / SIL OFL): Rust, Slint, `windows-sys`, `serde`, GitHub Actions, `Hind Siliguri` / `Noto Sans Bengali`.
3. **Version Sync Rule**: Always keep `major.new_feature.bug_fix` synchronized across:
   - `version.json`
   - `keyboard/Cargo.toml`
   - `keyboard/ui/styles/theme.slint`
   - `package.json`
   - App UI header & drag handle
   - GitHub Actions release artifact filename (`BornoBoard-v0.1.0-windows-x64.exe` / `.zip`)
4. **Registry & Module Based Architecture**:
   - Every keyboard layout, theme, command action, and documentation entry registers through a central registry module instead of hardcoding duplicate views.
   - Components must be reusable (`key_button.slint`, `drag_handle.slint`, `suggestion_bar.slint` and mirrored reusable components in the simulator).
5. **Line Limit Rule**: Keep every source file at or below **550 lines**. Split cleanly into cohesive modules whenever a file approaches the limit.
6. **Global Styling File**: Centralize styling tokens in `keyboard/ui/styles/theme.slint` (main app) and `src/styles/theme.css` (simulation).
7. **Automated Release**: GitHub Actions (`.github/workflows/cargo.yml`) builds `keyboard/Cargo.toml` for Windows x64 on push/tag and automatically publishes a GitHub Release when the build succeeds.
8. **Alpha → Beta Gate**: Track phases in `alpha version.MD`. When all Alpha phases are complete, notify the user to proceed to `beta version.md`.
