# BornoBoard Roadmap (`roadmap.MD`)

Version structure: `major.new_feature.bug_fix`

## Alpha (`0.1.0` — Current)
- [x] Project foundation: `theme.MD`, `project instruction.MD`, `architecture.MD`, `roadmap.MD`, `version.json`
- [x] Modular, registry-based Rust + Slint project inside `keyboard/`
- [x] Headless frameless movable floating window design with Win32 `WS_EX_NOACTIVATE` + `SendInput` Unicode engine
- [x] Bangla Phonetic (Avro-style), Fixed Bangla (Probhat-style), English, Symbols/Digits (`?১২৩`), and Emoji registries
- [x] Gboard-style reusable key button with press preview popup and long-press alternate characters
- [x] 4 free open-source color themes (Daylight, Midnight, Soft Slate, Forest Mint)
- [x] Browser simulation workbench (`src/`) for testing touch & mouse input and inspecting `keyboard/` source
- [x] Automated GitHub Actions Windows x64 build & release workflow

## Beta (`0.2.0` — Next Milestone)
See `beta version.md` for full task breakdown:
- Bundle `Noto Sans Bengali` / `Hind Siliguri` directly into Windows binary assets
- Persistent user preferences (position, opacity, size, theme, recent emojis)
- Personal Bangla dictionary & adaptive word frequency ranking
- Multi-monitor DPI scaling & snap-to-edge magnetic docking
- System tray icon + Windows startup toggle

## Stable (`1.0.0`)
- Signed open-source community Windows installer (NSIS / WiX — free tools)
- Hardware-verified Windows 10/11 touch monitor & tablet pen testing
- Custom user layout importer (JSON registry packs)
- Clipboard history tray & quick phrase snippets
