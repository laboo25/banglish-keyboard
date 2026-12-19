import {
  Volume2,
  VolumeX,
  Minimize2,
  Palette,
  Anchor,
  Move,
  X,
} from "lucide-react";
import { APP_VERSION } from "../registry/version";

interface KeyboardToolbarProps {
  layoutLabel: string;
  soundOn: boolean;
  docked: boolean;
  showOptions: boolean;
  onDragStart: (e: React.PointerEvent<HTMLDivElement>) => void;
  onToggleSound: () => void;
  onToggleDock: () => void;
  onToggleOptions: () => void;
  onHide: () => void;
}

/** Headless movable drag strip with exact window-centered minimal grab handle. */
export function KeyboardToolbar({
  layoutLabel,
  soundOn,
  docked,
  showOptions,
  onDragStart,
  onToggleSound,
  onToggleDock,
  onToggleOptions,
  onHide,
}: KeyboardToolbarProps) {
  const iconBtn =
    "kb-hover-item flex h-7 w-7 cursor-pointer items-center justify-center rounded-md transition-colors focus-visible:outline-2 focus-visible:outline-[var(--kb-accent)]";

  return (
    <div className="relative flex h-9 items-center justify-between px-2.5 select-none">
      {/* Full-width background drag zone matching Slint DragHandle */}
      <div
        onPointerDown={onDragStart}
        aria-hidden="true"
        className="absolute inset-0 cursor-grab rounded-t-xl active:cursor-grabbing"
      />

      {/* Left: Brand + version + active layout */}
      <div
        onPointerDown={onDragStart}
        className="relative z-10 flex min-w-0 cursor-grab items-center gap-1.5 whitespace-nowrap active:cursor-grabbing"
      >
        <span className="font-bn text-[12px] font-semibold" style={{ color: "var(--kb-ink)" }}>
          {APP_VERSION.banglaName}
        </span>
        <span className="font-mono-code text-[11px]" style={{ color: "var(--kb-muted)" }}>
          v{APP_VERSION.version}
        </span>
        <span className="text-[11px]" aria-hidden="true" style={{ color: "var(--kb-muted)" }}>
          ·
        </span>
        <span className="font-bn truncate text-[11px]" style={{ color: "var(--kb-muted)" }}>
          {layoutLabel}
        </span>
      </div>

      {/* Exact Center: Modern minimal grab handle */}
      <div
        onPointerDown={onDragStart}
        role="button"
        tabIndex={0}
        aria-label="Drag to move floating keyboard"
        title="Drag to move keyboard anywhere"
        className="group absolute left-1/2 top-1/2 z-10 flex h-[22px] w-[68px] -translate-x-1/2 -translate-y-1/2 cursor-grab items-center justify-center bg-transparent active:cursor-grabbing"
      >
        <span className="block h-1 w-[34px] rounded-full bg-[var(--kb-muted)] opacity-55 transition-all duration-150 group-hover:w-10 group-hover:opacity-85 group-active:w-11 group-active:bg-[var(--kb-accent)] group-active:opacity-100" />
      </div>

      {/* Right: Utility buttons */}
      <div className="relative z-10 flex shrink-0 items-center gap-0.5" style={{ color: "var(--kb-ink)" }}>
        <button
          type="button"
          onClick={onToggleDock}
          className={iconBtn}
          title={docked ? "Switch to free-floating mode" : "Snap keyboard to bottom"}
          aria-label={docked ? "Switch to free-floating mode" : "Snap keyboard to bottom"}
        >
          {docked ? <Move className="h-3.5 w-3.5" /> : <Anchor className="h-3.5 w-3.5" />}
        </button>
        <button
          type="button"
          onClick={onToggleSound}
          className={iconBtn}
          title={soundOn ? "Mute key sound" : "Enable key sound"}
          aria-label={soundOn ? "Mute key sound" : "Enable key sound"}
        >
          {soundOn ? <Volume2 className="h-3.5 w-3.5" /> : <VolumeX className="h-3.5 w-3.5 opacity-60" />}
        </button>
        <button
          type="button"
          onClick={onToggleOptions}
          className={iconBtn}
          title="Keyboard theme, size, and opacity"
          aria-label="Keyboard theme, size, and opacity"
          style={showOptions ? { color: "var(--kb-accent)" } : undefined}
        >
          <Palette className="h-3.5 w-3.5" />
        </button>
        <button
          type="button"
          onClick={onHide}
          className={iconBtn}
          title="Minimize keyboard to taskbar"
          aria-label="Minimize keyboard"
        >
          {docked ? <Minimize2 className="h-3.5 w-3.5" /> : <X className="h-3.5 w-3.5" />}
        </button>
      </div>
    </div>
  );
}
