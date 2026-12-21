import { DOCK_PRESETS, type DockZone } from "../registry/dockRegistry";
import {
  KEYBOARD_THEMES,
  OPACITY_STEPS,
  SIZE_TIERS,
  type KeyboardSizeId,
  type KeyboardThemeId,
} from "../registry/themeRegistry";

interface KeyboardOptionsPanelProps {
  themeId: KeyboardThemeId;
  onThemeChange: (id: KeyboardThemeId) => void;
  size: KeyboardSizeId;
  onSizeChange: (size: KeyboardSizeId) => void;
  opacity: number;
  onOpacityChange: (value: number) => void;
  liveTyping: boolean;
  onToggleLiveTyping: () => void;
  dockZone: DockZone;
  onDockZoneChange: (zone: DockZone) => void;
  minHeightPx?: number;
  onClose?: () => void;
}

export function KeyboardOptionsPanel({
  themeId,
  onThemeChange,
  size,
  onSizeChange,
  opacity,
  onOpacityChange,
  liveTyping,
  onToggleLiveTyping,
  dockZone,
  onDockZoneChange,
  minHeightPx,
  onClose,
}: KeyboardOptionsPanelProps) {
  return (
    <div
      className="mx-1 mb-1 flex flex-col justify-between gap-2 border p-2.5 text-xs"
      style={{
        minHeight: minHeightPx ? `${minHeightPx}px` : undefined,
        borderColor: "var(--kb-border)",
        borderRadius: "var(--kb-radius-lg)",
        background: "color-mix(in srgb, var(--kb-key) 78%, transparent)",
        color: "var(--kb-ink)",
      }}
    >
      {/* Tab header */}
      <div className="flex items-center justify-between gap-2">
        <span className="text-[12px] font-semibold">Theme & Settings</span>
        {onClose && (
          <button
            type="button"
            onClick={onClose}
            className="kb-key-cap kb-key-modifier cursor-pointer rounded-md px-2.5 py-1 text-[11px] font-semibold whitespace-nowrap"
          >
            Back to Keys
          </button>
        )}
      </div>

      {/* Theme selector */}
      <div className="flex items-center gap-1.5">
        <span className="w-11 shrink-0 text-[11px] font-medium" style={{ color: "var(--kb-muted)" }}>
          Theme
        </span>
        {KEYBOARD_THEMES.map((t) => (
          <button
            key={t.id}
            type="button"
            onClick={() => onThemeChange(t.id)}
            className={`flex-1 cursor-pointer rounded-md border px-2 py-1 text-[11px] whitespace-nowrap transition-colors ${
              themeId === t.id ? "font-semibold" : "font-medium opacity-80 hover:opacity-100"
            }`}
            style={{
              background: themeId === t.id ? "var(--kb-modifier)" : "transparent",
              borderColor: themeId === t.id ? "var(--kb-accent)" : "color-mix(in srgb, var(--kb-border) 55%, transparent)",
            }}
          >
            {t.label}
          </button>
        ))}
      </div>

      {/* Size tier selector */}
      <div className="flex items-center gap-1.5">
        <span className="w-11 shrink-0 text-[11px] font-medium" style={{ color: "var(--kb-muted)" }}>
          Size
        </span>
        {SIZE_TIERS.map((s) => (
          <button
            key={s.id}
            type="button"
            onClick={() => onSizeChange(s.id)}
            className={`flex-1 cursor-pointer rounded-md border px-2 py-1 text-[11px] whitespace-nowrap transition-colors ${
              size === s.id ? "font-semibold" : "font-medium opacity-80 hover:opacity-100"
            }`}
            style={{
              background: size === s.id ? "var(--kb-modifier)" : "transparent",
              borderColor: size === s.id ? "var(--kb-accent)" : "color-mix(in srgb, var(--kb-border) 55%, transparent)",
            }}
          >
            {s.label}
          </button>
        ))}
      </div>

      {/* Opacity + Live/Safe mode */}
      <div className="flex items-center gap-1.5">
        <span className="w-11 shrink-0 text-[11px] font-medium" style={{ color: "var(--kb-muted)" }}>
          Glass
        </span>
        {OPACITY_STEPS.map((step) => {
          const active = Math.abs(opacity - step.value) < 0.03;
          return (
            <button
              key={step.label}
              type="button"
              onClick={() => onOpacityChange(step.value)}
              className={`flex-1 cursor-pointer rounded-md border px-1.5 py-1 font-mono-code text-[10px] whitespace-nowrap transition-colors ${
                active ? "font-semibold" : "opacity-80 hover:opacity-100"
              }`}
              style={{
                background: active ? "var(--kb-modifier)" : "transparent",
                borderColor: active ? "var(--kb-accent)" : "color-mix(in srgb, var(--kb-border) 55%, transparent)",
              }}
            >
              {step.label}
            </button>
          );
        })}
        <button
          type="button"
          onClick={onToggleLiveTyping}
          className="min-w-[56px] cursor-pointer rounded-md border px-2 py-1 text-[11px] font-semibold whitespace-nowrap transition-colors"
          style={{
            borderColor: liveTyping ? "var(--kb-accent)" : "var(--kb-border)",
            color: liveTyping ? "var(--kb-accent)" : "var(--kb-muted)",
            background: liveTyping ? "color-mix(in srgb, var(--kb-accent) 16%, transparent)" : "transparent",
          }}
          title="Switch between Live on-the-fly typing and Safe buffer mode"
        >
          {liveTyping ? "Live" : "Safe"}
        </button>
      </div>

      {/* Multi-monitor magnetic dock presets */}
      <div className="flex items-center gap-1.5">
        <span className="w-11 shrink-0 text-[11px] font-medium" style={{ color: "var(--kb-muted)" }}>
          Dock
        </span>
        {DOCK_PRESETS.map((preset) => {
          const active = dockZone === preset.id;
          return (
            <button
              key={preset.id}
              type="button"
              onClick={() => onDockZoneChange(preset.id)}
              className={`flex-1 cursor-pointer rounded-md border px-1.5 py-1 text-[10px] whitespace-nowrap transition-colors ${
                active ? "font-semibold" : "font-medium opacity-80 hover:opacity-100"
              }`}
              style={{
                background: active ? "var(--kb-modifier)" : "transparent",
                borderColor: active ? "var(--kb-accent)" : "color-mix(in srgb, var(--kb-border) 55%, transparent)",
                color: active ? "var(--kb-ink)" : "var(--kb-muted)",
              }}
              title={`Snap keyboard to ${preset.label}`}
            >
              {preset.label}
            </button>
          );
        })}
      </div>
    </div>
  );
}
