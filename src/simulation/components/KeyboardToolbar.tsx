import {
  GripHorizontal,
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

/** Headless movable drag strip mirroring keyboard/ui/components/drag_handle.slint. */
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
    <div className="flex h-9 items-center justify-between gap-2 px-2.5 select-none">
      {/* Left + Center combined drag zone matching Slint DragHandle */}
      <div
        onPointerDown={onDragStart}
        role="button"
        tabIndex={0}
        aria-label="Drag to move floating keyboard"
        title="Drag to move keyboard anywhere"
        className="kb-drag-hover flex h-7 min-w-0 flex-1 cursor-grab items-center justify-between gap-2 rounded-md px-1 active:cursor-grabbing"
      >
        <div className="flex min-w-0 items-center gap-1.5 whitespace-nowrap">
          <span className="font-bn text-[12px] font-semibold" style={{ color: "var(--kb-ink)" }}>
            {APP_VERSION.banglaName}
          </span>
          <span className="text-[11px] font-mono-code" style={{ color: "var(--kb-muted)" }}>
            v{APP_VERSION.version}
          </span>
          <span className="text-[11px]" aria-hidden="true" style={{ color: "var(--kb-muted)" }}>
            ·
          </span>
          <span className="font-bn text-[11px] truncate" style={{ color: "var(--kb-muted)" }}>
            {layoutLabel}
          </span>
        </div>

        <GripHorizontal className="h-4 w-4 shrink-0 opacity-60" style={{ color: "var(--kb-muted)" }} />
        <span className="hidden w-12 sm:block" aria-hidden="true" />
      </div>

      <div className="flex shrink-0 items-center gap-0.5" style={{ color: "var(--kb-ink)" }}>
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
