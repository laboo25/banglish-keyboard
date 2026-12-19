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
import {
  computeLiveDiff,
  getBanglaSuggestions,
  loadRecentWords,
  recordRecentWord,
  saveRecentWords,
  transliterateBangla,
  type RecentWordEntry,
} from "../registry/banglaEngine";
import { playKeyTap } from "../registry/soundFeedback";
import { KeyCap, type ShiftMode } from "./KeyCap";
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
  onReplaceText: (backspaces: number, insert: string) => void;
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
  onReplaceText,
  onBackspace,
  onHide,
  onLastEvent,
}: FloatingKeyboardProps) {
  const [shiftMode, setShiftMode] = useState<ShiftMode>("off");
  const [previousLayout, setPreviousLayout] = useState<LayoutId>("bn-phonetic");
  const [composingRaw, setComposingRaw] = useState("");
  const emittedRef = useRef("");
  const [plainWord, setPlainWord] = useState("");
  const [recentWords, setRecentWords] = useState<RecentWordEntry[]>(() => loadRecentWords());
  const [showOptions, setShowOptions] = useState(false);
  const dragRef = useRef<{ startX: number; startY: number; origX: number; origY: number } | null>(
    null
  );
  const shellRef = useRef<HTMLDivElement | null>(null);

  const theme = getKeyboardTheme(themeId);
  const sizeSpec = getSizeTier(size);
  const composingBangla = useMemo(() => transliterateBangla(composingRaw), [composingRaw]);
  const suggestions = useMemo(
    () => getBanglaSuggestions(composingRaw, recentWords),
    [composingRaw, recentWords]
  );

  if (!visible) return null;

  const rememberWord = (word: string) => {
    setRecentWords((prev) => {
      const next = recordRecentWord(prev, word);
      if (next !== prev) saveRecentWords(next);
      return next;
    });
  };

  const finalizeLive = (): string => {
    const word = emittedRef.current || (composingRaw ? transliterateBangla(composingRaw) : "");
    emittedRef.current = "";
    setComposingRaw("");
    if (word) rememberWord(word);
    return word;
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
        setShiftMode((prev) => {
          const next: ShiftMode = prev === "off" ? "once" : prev === "once" ? "lock" : "off";
          onLastEvent(
            next === "off"
              ? "Lowercase"
              : next === "once"
                ? "Capitalize (1 key)"
                : "Caps Lock ON"
          );
          return next;
        });
        return;
      case "symbols":
        if (layout === "bn-symbols") {
          onLayoutChange(previousLayout);
        } else {
          finalizeLive();
          if (layout !== "emoji") {
            setPreviousLayout(layout);
          }
          onLayoutChange("bn-symbols");
        }
        setShiftMode("off");
        return;
      case "emoji": {
        finalizeLive();
        if (layout === "emoji") {
          onLayoutChange(previousLayout);
        } else {
          if (layout !== "bn-symbols") {
            setPreviousLayout(layout);
          }
          onLayoutChange("emoji");
        }
        setShiftMode("off");
        return;
      }
      case "lang": {
        finalizeLive();
        const nextLayout: LayoutId =
          layout === "bn-phonetic"
            ? "bn-fixed"
            : layout === "bn-fixed"
              ? "en-qwerty"
              : "bn-phonetic";
        setPreviousLayout(nextLayout);
        onLayoutChange(nextLayout);
        setShiftMode("off");
        return;
      }
      case "backspace":
        if (composingRaw.length > 0) {
          const nextRaw = composingRaw.slice(0, -1);
          const nextBn = transliterateBangla(nextRaw);
          const { backspaces, insert } = computeLiveDiff(emittedRef.current, nextBn);
          emittedRef.current = nextBn;
          setComposingRaw(nextRaw);
          onReplaceText(backspaces, insert);
          onLastEvent(backspaces > 0 || insert ? `Live -${backspaces} "${insert}"` : "Buffer pop");
        } else {
          setPlainWord((prev) => prev.slice(0, -1));
          onBackspace();
          onLastEvent("VK_BACK");
        }
        return;
      case "space": {
        const finalized = finalizeLive();
        if (!finalized && plainWord) {
          rememberWord(plainWord);
          setPlainWord("");
        }
        onInsertText(" ");
        onLastEvent(finalized ? `Finalized "${finalized}"` : "VK_SPACE");
        return;
      }
      case "enter": {
        const finalized = finalizeLive();
        if (!finalized && plainWord) {
          rememberWord(plainWord);
          setPlainWord("");
        }
        onInsertText("\n");
        onLastEvent("VK_RETURN");
        return;
      }
      case "char": {
        const isAsciiAlpha = /^[a-zA-Z]$/.test(value);
        if (layout === "bn-phonetic" && isAsciiAlpha) {
          if (plainWord) setPlainWord("");
          const nextRaw = composingRaw + value;
          const nextBn = transliterateBangla(nextRaw);
          const { backspaces, insert } = computeLiveDiff(emittedRef.current, nextBn);
          emittedRef.current = nextBn;
          setComposingRaw(nextRaw);
          onReplaceText(backspaces, insert);
          onLastEvent(`Live "${nextBn}"`);
        } else {
          finalizeLive();
          if (/^[\p{L}\p{N}\u0980-\u09FF]+$/u.test(value)) {
            setPlainWord((prev) => prev + value);
          } else if (plainWord) {
            rememberWord(plainWord);
            setPlainWord("");
          }
          onInsertText(value);
          onLastEvent(`Unicode "${value}"`);
        }
        if (shiftMode === "once") setShiftMode("off");
        return;
      }
    }
  };

  const handleSuggestionPick = (word: string) => {
    playKeyTap(soundOn, false);
    const { backspaces, insert } = computeLiveDiff(emittedRef.current, `${word} `);
    emittedRef.current = "";
    setComposingRaw("");
    setPlainWord("");
    rememberWord(word);
    onReplaceText(backspaces, insert);
    onLastEvent(`Pick "${word}"`);
  };

  const currentLayoutSpec =
    layout === "emoji" ? KEYBOARD_LAYOUTS["bn-phonetic"] : KEYBOARD_LAYOUTS[layout];

  const resolvedRows = useMemo(() => {
    if (layout !== "bn-symbols") return currentLayoutSpec.rows;
    const isEn = previousLayout === "en-qwerty";
    const returnLabel =
      previousLayout === "bn-phonetic"
        ? "অভ্র"
        : previousLayout === "bn-fixed"
          ? "কখ"
          : "ABC";
    const enDigits = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];
    const bnDigits = ["১", "২", "৩", "৪", "৫", "৬", "৭", "৮", "৯", "০"];
    return currentLayoutSpec.rows.map((row, rowIndex) => {
      if (rowIndex === 0 && isEn) {
        return enDigits.map((d, idx) => ({
          id: `sym-en-${d}`,
          label: d,
          hint: bnDigits[idx],
          alts: [d, bnDigits[idx]],
          kind: "char" as const,
          weight: 1,
        }));
      }
      if (rowIndex === 3) {
        return row.map((spec) => {
          if (spec.kind === "symbols") return { ...spec, label: returnLabel };
          if (spec.label === "।" && isEn) {
            return { ...spec, id: "sym-en-dot", label: ".", hint: ",", alts: [",", "…", "—"] };
          }
          return spec;
        });
      }
      return row;
    });
  }, [currentLayoutSpec.rows, layout, previousLayout]);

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
          className="mx-1.5 mb-1.5 flex flex-col gap-1.5 border p-1.5 text-xs"
          style={{
            borderColor: "var(--kb-border)",
            borderRadius: "var(--kb-radius-lg)",
            background: "color-mix(in srgb, var(--kb-key) 76%, transparent)",
            color: "var(--kb-ink)",
          }}
        >
          <div className="flex items-center gap-1">
            {KEYBOARD_THEMES.map((t) => (
              <button
                key={t.id}
                type="button"
                onClick={() => onThemeChange(t.id)}
                className={`flex-1 cursor-pointer rounded-md px-2 py-1 text-[11px] font-medium whitespace-nowrap transition-colors ${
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

          <div className="flex flex-wrap items-center justify-between gap-2">
            <div className="flex items-center gap-1">
              {SIZE_TIERS.map((s) => (
                <button
                  key={s.id}
                  type="button"
                  onClick={() => onSizeChange(s.id)}
                  className={`cursor-pointer rounded-md px-2 py-0.5 text-[11px] font-medium whitespace-nowrap ${
                    size === s.id ? "ring-1 ring-[var(--kb-accent)]" : "opacity-75 hover:opacity-100"
                  }`}
                  style={{
                    background: size === s.id ? "var(--kb-modifier)" : "transparent",
                  }}
                >
                  {s.label}
                </button>
              ))}
            </div>

            <div className="flex items-center gap-0.5 whitespace-nowrap">
              {OPACITY_STEPS.map((step) => (
                <button
                  key={step.label}
                  type="button"
                  onClick={() => onOpacityChange(step.value)}
                  className={`cursor-pointer rounded px-1.5 py-0.5 font-mono-code text-[10px] ${
                    Math.abs(opacity - step.value) < 0.03
                      ? "ring-1 ring-[var(--kb-accent)]"
                      : "opacity-75 hover:opacity-100"
                  }`}
                  style={{
                    background:
                      Math.abs(opacity - step.value) < 0.03 ? "var(--kb-modifier)" : "transparent",
                  }}
                >
                  {step.label}
                </button>
              ))}
            </div>
          </div>
        </div>
      )}

      {layout !== "emoji" && (
        <SuggestionStrip
          composingRaw={composingRaw}
          composingBangla={composingBangla}
          suggestions={suggestions}
          onPickSuggestion={handleSuggestionPick}
        />
      )}

      {layout === "emoji" ? (
        <EmojiPanel
          onPick={(val) => {
            playKeyTap(soundOn, false);
            onInsertText(val);
            onLastEvent(`Emoji "${val}"`);
          }}
          onBack={() => onLayoutChange(previousLayout)}
        />
      ) : (
        <div className="mt-1 flex flex-col gap-1.5 px-1 pb-1">
          {resolvedRows.map((row, rowIndex) => (
            <div
              key={`${layout}-${rowIndex}`}
              className={`flex items-center gap-1.5 ${rowIndex === 1 ? "px-3.5" : ""}`}
            >
              {row.map((spec) => (
                <KeyCap
                  key={`${layout}-${spec.id}`}
                  spec={spec}
                  shiftMode={shiftMode}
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
