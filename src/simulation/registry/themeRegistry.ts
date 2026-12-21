import type { CSSProperties } from "react";
import config from "../../../keyboard/config/themes.json";

export interface KeyboardTheme {
  id: string;
  label: string;
  isDark: boolean;
  surfaceBg: string;
  keyBg: string;
  keyPressedBg: string;
  modifierBg: string;
  accent: string;
  accentInk: string;
  warn: string;
  ink: string;
  mutedInk: string;
  border: string;
  hoverTint: string;
  hoverTintStrong: string;
  keyShadow: string;
  popupShadow: string;
  windowShadow: string;
}

export interface SizeTier {
  id: string;
  label: string;
  width: number;
  keyHeight: number;
}

export interface OpacityStep {
  value: number;
  label: string;
}

export type KeyboardSizeId = string;
export type KeyboardThemeId = string;

// Directly sourced from keyboard/config/themes.json — zero hardcoded duplicates.
export const DESIGN_TOKENS = config.tokens;
export const KEYBOARD_THEMES: readonly KeyboardTheme[] = config.themes;
export const SIZE_TIERS: readonly SizeTier[] = config.sizeTiers;
export const OPACITY_STEPS: readonly OpacityStep[] = config.opacitySteps;
export const DEFAULT_THEME_ID: KeyboardThemeId = config.defaultTheme;
export const DEFAULT_SIZE_ID: KeyboardSizeId = config.defaultSize;
export const DEFAULT_OPACITY: number = config.defaultOpacity;

export function getKeyboardTheme(id: string): KeyboardTheme {
  return KEYBOARD_THEMES.find((t) => t.id === id) ?? KEYBOARD_THEMES[0];
}

export function getSizeTier(id: string): SizeTier {
  return SIZE_TIERS.find((s) => s.id === id) ?? SIZE_TIERS[1] ?? SIZE_TIERS[0];
}

export function themeToCssVars(theme: KeyboardTheme): CSSProperties {
  const t = DESIGN_TOKENS;
  return {
    "--kb-surface": theme.surfaceBg,
    "--kb-key": theme.keyBg,
    "--kb-key-pressed": theme.keyPressedBg,
    "--kb-modifier": theme.modifierBg,
    "--kb-accent": theme.accent,
    "--kb-accent-ink": theme.accentInk,
    "--kb-warn": theme.warn,
    "--kb-ink": theme.ink,
    "--kb-muted": theme.mutedInk,
    "--kb-border": theme.border,
    "--kb-hover": theme.hoverTint,
    "--kb-hover-strong": theme.hoverTintStrong,
    "--kb-key-shadow": theme.keyShadow,
    "--kb-popup-shadow": theme.popupShadow,
    "--kb-shadow": `0 24px 60px ${theme.windowShadow}, 0 4px 16px ${theme.keyShadow}`,
    "--kb-radius-window": `${t.radiusWindow}px`,
    "--kb-radius-key": `${t.radiusKey}px`,
    "--kb-radius-lg": `${t.radiusLg}px`,
    "--kb-radius-md": `${t.radiusMd}px`,
    "--kb-radius-sm": `${t.radiusSm}px`,
    "--kb-gap": `${t.keyGap}px`,
    "--kb-font-ui": `"${t.fontUi}", system-ui, -apple-system, sans-serif`,
    "--kb-font-bn": `"${t.fontBn}", "Noto Sans Bengali", system-ui, sans-serif`,
    "--kb-font-mono": `"${t.fontMono}", ui-monospace, SFMono-Regular, monospace`,
  } as CSSProperties;
}
