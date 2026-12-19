import { useMemo, useRef, useState } from "react";
import {
  KEYBOARD_LAYOUTS,
  type KeySpec,
  type LayoutId,
} from "../registry/layoutRegistry";
import {
  KEYBOARD_THEMES,
  OPACITY_STEPS,
  SIZE_TIERS,
  getKeyboardTheme,
  getSizeTier,
  themeToCssVars,
  type KeyboardSizeId,
  type KeyboardThemeId,
} from "../registry/themeRegistry";
import { getBanglaSuggestions, transliterateBangla } from "../registry/banglaEngine";
import { playKeyTap } from "../registry/soundFeedback";
import { KeyCap } from "./KeyCap";
import { KeyboardToolbar } from "./KeyboardToolbar";
import { SuggestionStrip } from "./SuggestionStrip";
import { EmojiPanel } from "./EmojiPanel";

export type KeyboardSize = KeyboardSizeId;

interface FloatingKeyboardProps {
  visible: boolean;
  layout: LayoutId;
  onLayoutChange: (layout: LayoutId) => void;
  themeId: KeyboardThemeId;
  onThemeChange: (id: KeyboardThemeId) => void;
  size: KeyboardSize;
  onSizeChange: (size: KeyboardSize) => void;
  opacity: number;
  onOpacityChange: (value: number) => void;
  soundOn: boolean;
  onSoundChange: (value: boolean) => void;
  docked: boolean;
  onDockedChange: (value: boolean) => void;
  pos: { x: number; y: number };
  onPosChange: (pos: { x: number; y: number }) => void;
  containerRef: React.RefObject<HTMLDivElement | null>;
  onInsertText: (text: string) => void;
  onBackspace: () => void;
  onHide: () => void;
  onLastEvent: (label: string) => void;
}

export function FloatingKeyboard({
  visible,
  layout,
  onLayoutChange,
  themeId,
  onThemeChange,
  size,
  onSizeChange,
  opacity,
  onOpacityChange,
  soundOn,
  onSoundChange,
  docked,
  onDockedChange,
  pos,
  onPosChange,
  containerRef,
  onInsertText,
  onBackspace,
  onHide,
  onLastEvent,
}: FloatingKeyboardProps) {
  const [shifted, setShifted] = useState(false);
  const [composingRaw, setComposingRaw] = useState("");
  const [showOptions, setShowOptions] = useState(false);
  const dragRef = useRef<{ startX: number; startY: number; origX: number; origY: number } | null>(
    null
  );
  const shellRef = useRef<HTMLDivElement | null>(null);

  const theme = getKeyboardTheme(themeId);
  const sizeSpec = getSizeTier(size);
  const composingBangla = useMemo(() => transliterateBangla(composingRaw), [composingRaw]);
  const suggestions = useMemo(() => getBanglaSuggestions(composingRaw), [composingRaw]);

  if (!visible) return null;

  const commitPending = (): string => {
    if (!composingRaw) return "";
    const text = transliterateBangla(composingRaw);
    setComposingRaw("");
    return text;
  };

  const handleDragStart = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    const container = containerRef.current;
    const shell = shellRef.current;
    if (!container || !shell) return;

    const cRect = container.getBoundingClientRect();
    const sRect = shell.getBoundingClientRect();
    const currentX = docked ? Math.round((cRect.width - sRect.width) / 2) : pos.x;
    const currentY = docked ? Math.max(12, Math.round(cRect.height - sRect.height - 62)) : pos.y;

    if (docked) {
      onDockedChange(false);
      onPosChange({ x: currentX, y: currentY });
    }

    dragRef.current = { startX: e.clientX, startY: e.clientY, origX: currentX, origY: currentY };
    const handleMove = (ev: PointerEvent) => {
      if (!dragRef.current || !containerRef.current || !shellRef.current) return;
      const bounds = containerRef.current.getBoundingClientRect();
      const kbBounds = shellRef.current.getBoundingClientRect();
      const nextX = dragRef.current.origX + (ev.clientX - dragRef.current.startX);
      const nextY = dragRef.current.origY + (ev.clientY - dragRef.current.startY);
      const clampedX = Math.max(8, Math.min(bounds.width - kbBounds.width - 8, nextX));
      const clampedY = Math.max(8, Math.min(bounds.height - kbBounds.height - 54, nextY));
      onPosChange({ x: Math.round(clampedX), y: Math.round(clampedY) });
    };
    const handleUp = () => {
      dragRef.current = null;
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("pointerup", handleUp);
    };
    window.addEventListener("pointermove", handleMove);
    window.addEventListener("pointerup", handleUp);
  };

  const handleKeyTrigger = (spec: KeySpec, value: string) => {
    const isMod = spec.kind !== "char";
    playKeyTap(soundOn, isMod);

    switch (spec.kind) {
      case "shift":
        setShifted((prev) => !prev);
        return;
      case "symbols":
        if (layout === "bn-symbols") {
          onLayoutChange("bn-phonetic");
        } else {
          const pending = commitPending();
          if (pending) onInsertText(pending);
          onLayoutChange("bn-symbols");
        }
        return;
      case "emoji": {
        const pending = commitPending();
        if (pending) onInsertText(pending);
        onLayoutChange(layout === "emoji" ? "bn-phonetic" : "emoji");
        return;
      }
      case "lang": {
        const pending = commitPending();
        if (pending) onInsertText(pending);
        if (layout === "bn-phonetic") onLayoutChange("bn-fixed");
        else if (layout === "bn-fixed") onLayoutChange("en-qwerty");
        else onLayoutChange("bn-phonetic");
        setShifted(false);
        return;
      }
      case "backspace":
        if (composingRaw.length > 0) {
          setComposingRaw((prev) => prev.slice(0, -1));
          onLastEvent("Buffer pop");
        } else {
          onBackspace();
          onLastEvent("VK_BACK");
        }
        return;
      case "space": {
        const pending = commitPending();
        onInsertText(pending ? `${pending} ` : " ");
        onLastEvent(pending ? `Commit "${pending}"` : "VK_SPACE");
        return;
      }
      case "enter": {
        const pending = commitPending();
        onInsertText(pending ? `${pending}\n` : "\n");
        onLastEvent("VK_RETURN");
        return;
      }
      case "char": {
        const isAsciiAlpha = /^[a-zA-Z]$/.test(value);
        if (layout === "bn-phonetic" && isAsciiAlpha) {
          setComposingRaw((prev) => prev + value);
          onLastEvent(`Phonetic "${value}"`);
        } else {
          const pending = commitPending();
          const out = pending + value;
          onInsertText(out);
          onLastEvent(`Unicode "${out}"`);
        }
        if (shifted) setShifted(false);
        return;
      }
    }
  };

  const handleSuggestionPick = (word: string) => {
    playKeyTap(soundOn, false);
    setComposingRaw("");
    onInsertText(`${word} `);
    onLastEvent(`Pick "${word}"`);
  };

  const currentLayoutSpec =
    layout === "emoji" ? KEYBOARD_LAYOUTS["bn-phonetic"] : KEYBOARD_LAYOUTS[layout];

  const shellStyle: React.CSSProperties = {
    ...themeToCssVars(theme),
    width: `min(calc(100% - 16px), ${sizeSpec.width}px)`,
    opacity,
    ...(docked
      ? { left: "50%", bottom: "56px", transform: "translateX(-50%)" }
      : { left: `${pos.x}px`, top: `${pos.y}px` }),
  };

  return (
    <div
      ref={shellRef}
      style={shellStyle}
      onMouseDown={(e) => {
        if ((e.target as HTMLElement).tagName !== "INPUT") {
          e.preventDefault();
        }
      }}
      className="kb-surface-shell absolute z-30 p-2 transition-shadow"
      role="region"
      aria-label="Floating Bangla touch keyboard"
    >
      <KeyboardToolbar
        layoutLabel={layout === "emoji" ? "ইমোজি" : currentLayoutSpec.shortLabel}
        soundOn={soundOn}
        docked={docked}
        showOptions={showOptions}
        onDragStart={handleDragStart}
        onToggleSound={() => onSoundChange(!soundOn)}
        onToggleDock={() => onDockedChange(!docked)}
        onToggleOptions={() => setShowOptions((prev) => !prev)}
        onHide={onHide}
      />

      {showOptions && (
        <div
          className="mx-2 mb-2 flex flex-wrap items-center justify-between gap-3 border p-2.5 text-xs"
          style={{
            borderColor: "var(--kb-border)",
            borderRadius: "var(--kb-radius-lg)",
            background: "color-mix(in srgb, var(--kb-key) 70%, transparent)",
            color: "var(--kb-ink)",
          }}
        >
          <div className="flex items-center gap-1">
            {KEYBOARD_THEMES.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => onThemeChange(t.id)}
                className={`cursor-pointer rounded-md px-2.5 py-1 font-medium whitespace-nowrap transition-colors ${
                  themeId === t.id ? "ring-1 ring-[var(--kb-accent)]" : "opacity-75 hover:opacity-100"
                }`}
                style={{
                  background: themeId === t.id ? "var(--kb-modifier)" : "transparent",
                }}
              >
                {t.label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-1">
            {SIZE_TIERS.map((s) => (
              <button
                key={s.id}
                type="button"
                onClick={() => onSizeChange(s.id)}
                className={`cursor-pointer rounded-md px-2 py-1 font-medium whitespace-nowrap ${
                  size === s.id ? "ring-1 ring-[var(--kb-accent)]" : "opacity-75 hover:opacity-100"
                }`}
              >
                {s.label}
              </button>
            ))}
          </div>

          <div className="flex items-center gap-1.5 whitespace-nowrap">
            <span style={{ color: "var(--kb-muted)" }}>Opacity</span>
            {OPACITY_STEPS.map((step) => (
              <button
                key={step.label}
                type="button"
                onClick={() => onOpacityChange(step.value)}
                className={`cursor-pointer rounded px-1.5 py-0.5 font-mono-code text-[11px] ${
                  Math.abs(opacity - step.value) < 0.03
                    ? "ring-1 ring-[var(--kb-accent)]"
                    : "opacity-75 hover:opacity-100"
                }`}
              >
                {step.label}
              </button>
            ))}
          </div>
        </div>
      )}

      {layout !== "emoji" && (
        <SuggestionStrip
          composingRaw={composingRaw}
          composingBangla={composingBangla}
          suggestions={suggestions}
          activeLayout={layout}
          onPickSuggestion={handleSuggestionPick}
          onSwitchLayout={(next) => {
            const pending = commitPending();
            if (pending) onInsertText(pending);
            onLayoutChange(next);
          }}
        />
      )}

      {layout === "emoji" ? (
        <EmojiPanel
          onPick={(val) => {
            playKeyTap(soundOn, false);
            onInsertText(val);
            onLastEvent(`Emoji "${val}"`);
          }}
          onBack={() => onLayoutChange("bn-phonetic")}
        />
      ) : (
        <div className="mt-1 flex flex-col gap-1.5 px-1 pb-1">
          {currentLayoutSpec.rows.map((row, rowIndex) => (
            <div
              key={`${layout}-${rowIndex}`}
              className={`flex items-center gap-1.5 ${rowIndex === 1 ? "px-3.5" : ""}`}
            >
              {row.map((spec) => (
                <KeyCap
                  key={`${layout}-${spec.id}`}
                  spec={spec}
                  shifted={shifted}
                  heightPx={sizeSpec.keyHeight}
                  onTrigger={handleKeyTrigger}
                />
              ))}
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
