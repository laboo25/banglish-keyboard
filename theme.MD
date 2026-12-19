# BornoBoard Theme Specification (`theme.MD`)

Version: `0.1.0`

## Design Language
Gboard-inspired tactile floating keyboard paired with a calm Windows 11 desktop workbench.
Strictly cool-neutral surfaces with a restrained high-intent teal-azure accent (60-30-10 distribution).

## Font System
- UI Display & Body: `Plus Jakarta Sans` (free, Google Fonts / SIL OFL)
- Bangla Script: `Hind Siliguri` / `Noto Sans Bengali` (free, SIL OFL — bundled with Windows installer in Beta)
- Code & Metrics: `IBM Plex Mono` with `tabular-nums`

## Global Style & Token Files (Single Source of Truth)
- Centralized Registry: `keyboard/config/themes.json` (edit colors, themes, size tiers, opacity steps, radii, spacing, and font sizes in one place!)
- Main Rust + Slint Sync: `keyboard/src/registry/theme_registry.rs` + `keyboard/src/theme_sync.rs` → `keyboard/ui/styles/theme.slint`
- Web Simulation Preview: `src/simulation/registry/themeRegistry.ts` → `src/styles/theme.css`

## Built-In Keyboard Themes (Registered via `theme_registry`)
1. **Daylight** (`daylight`) — Crisp cool off-white canvas (`#e8edf3`), white elevated keys (`#ffffff`), slate modifier keys (`#d5dde7`), deep slate ink (`#15202b`), teal-azure primary accent (`#0b6e99`).
2. **Midnight** (`midnight`) — Deep graphite canvas (`#141920`), elevated key caps (`#232b35`), modifier keys (`#1b222b`), crisp off-white ink (`#eef2f6`), sky-teal accent (`#38a3c7`).
3. **Soft Slate** (`slate`) — Muted steel-grey canvas (`#dde3ea`), frosted key caps (`#f4f6f9`), calm blue-grey modifiers (`#c8d2de`), ink (`#1c2733`), cobalt accent (`#1d5fa7`).
4. **Forest Mint** (`mint`) — Soft sage-stone canvas (`#e4ece8`), clean key caps (`#f7faf8`), muted moss modifiers (`#cedbd4`), ink (`#172822`), forest-teal accent (`#1f6f58`).

## Touch & Motion Rules
- Minimum key hitbox: `>= 40px` height on compact, `48px` on comfort, `56px` on large.
- Key press feedback settles within `120ms` (`transform: scale`, subtle elevation shift).
- Long-press variant popup renders directly above the pressed key with zero clipping.
- No decorative pulsing dots, no fake telemetry bars, no pill-badge clutter.
