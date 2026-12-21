import { isValidDockZone, type DockZone } from "./dockRegistry";
import type { LayoutId } from "./layoutRegistry";
import {
  DEFAULT_OPACITY,
  DEFAULT_SIZE_ID,
  DEFAULT_THEME_ID,
  KEYBOARD_THEMES,
  SIZE_TIERS,
  type KeyboardSizeId,
  type KeyboardThemeId,
} from "./themeRegistry";

export interface SimulatorState {
  themeId: KeyboardThemeId;
  size: KeyboardSizeId;
  opacity: number;
  soundOn: boolean;
  liveTyping: boolean;
  layout: Exclude<LayoutId, "bn-symbols" | "emoji">;
  docked: boolean;
  dockZone: DockZone;
  pos: { x: number; y: number };
  darkDesktop: boolean;
}

const STORAGE_KEY = "bornoboard_settings_v1";

const DEFAULT_STATE: SimulatorState = {
  themeId: DEFAULT_THEME_ID,
  size: DEFAULT_SIZE_ID,
  opacity: DEFAULT_OPACITY,
  soundOn: true,
  liveTyping: true,
  layout: "bn-phonetic",
  docked: true,
  dockZone: "bottom",
  pos: { x: 180, y: 260 },
  darkDesktop: false,
};

export function loadSimulatorState(): SimulatorState {
  try {
    const raw = window.localStorage.getItem(STORAGE_KEY);
    if (!raw) return DEFAULT_STATE;
    const parsed = JSON.parse(raw) as Partial<SimulatorState>;

    const themeValid = KEYBOARD_THEMES.some((t) => t.id === parsed.themeId);
    const sizeValid = SIZE_TIERS.some((s) => s.id === parsed.size);
    const layoutValid =
      parsed.layout === "bn-phonetic" ||
      parsed.layout === "bn-fixed" ||
      parsed.layout === "en-qwerty";
    const docked = typeof parsed.docked === "boolean" ? parsed.docked : DEFAULT_STATE.docked;
    const dockZone: DockZone = !docked
      ? "free"
      : isValidDockZone(parsed.dockZone)
        ? parsed.dockZone
        : DEFAULT_STATE.dockZone;

    return {
      themeId: themeValid && parsed.themeId ? parsed.themeId : DEFAULT_STATE.themeId,
      size: sizeValid && parsed.size ? parsed.size : DEFAULT_STATE.size,
      opacity:
        typeof parsed.opacity === "number"
          ? Math.min(1, Math.max(0.45, parsed.opacity))
          : DEFAULT_STATE.opacity,
      soundOn: typeof parsed.soundOn === "boolean" ? parsed.soundOn : DEFAULT_STATE.soundOn,
      liveTyping:
        typeof parsed.liveTyping === "boolean" ? parsed.liveTyping : DEFAULT_STATE.liveTyping,
      layout: layoutValid && parsed.layout ? parsed.layout : DEFAULT_STATE.layout,
      docked,
      dockZone,
      pos:
        parsed.pos &&
        typeof parsed.pos.x === "number" &&
        typeof parsed.pos.y === "number"
          ? { x: Math.round(parsed.pos.x), y: Math.round(parsed.pos.y) }
          : DEFAULT_STATE.pos,
      darkDesktop:
        typeof parsed.darkDesktop === "boolean"
          ? parsed.darkDesktop
          : DEFAULT_STATE.darkDesktop,
    };
  } catch {
    return DEFAULT_STATE;
  }
}

export function saveSimulatorState(state: SimulatorState): void {
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Ignore storage quota or sandbox restrictions
  }
}
