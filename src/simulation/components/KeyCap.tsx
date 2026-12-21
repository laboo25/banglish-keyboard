import { useEffect, useRef, useState } from "react";
import type { KeySpec, LayoutId } from "../registry/layoutRegistry";

export type ShiftMode = "off" | "once" | "lock";

interface KeyCapProps {
  spec: KeySpec;
  shiftMode: ShiftMode;
  layoutId?: LayoutId;
  heightPx: number;
  onTrigger: (spec: KeySpec, value: string) => void;
  onCursorMove?: (direction: "left" | "right") => void;
}

/** Reusable Gboard-style key cap with press bubble preview, layout-aware shift/caps lock, Backspace hold-repeat, Spacebar scrubbing, and long-press alternates. */
export function KeyCap({ spec, shiftMode, layoutId, heightPx, onTrigger, onCursorMove }: KeyCapProps) {
  const [pressed, setPressed] = useState(false);
  const [showPopup, setShowPopup] = useState(false);
  const [showAlts, setShowAlts] = useState(false);
  const [scrubbing, setScrubbing] = useState(false);
  const holdTimerRef = useRef<number | null>(null);
  const repeatTimerRef = useRef<number | null>(null);
  const longPressedRef = useRef(false);
  const scrubAnchorXRef = useRef<number | null>(null);
  const scrubbedRef = useRef(false);

  const isChar = spec.kind === "char";
  const isShift = spec.kind === "shift";
  const isShiftOnce = isShift && shiftMode === "once";
  const isCapsLock = isShift && shiftMode === "lock";
  const isShifted = shiftMode !== "off";
  const isAccent = spec.kind === "enter" || isCapsLock;
  const isModifier = !isChar && !isAccent && spec.kind !== "space";
  const displayLabel = isChar && isShifted
    ? (spec.shiftLabel ?? (/^[a-z]$/.test(spec.label) ? spec.label.toUpperCase() : spec.label))
    : spec.label;

  const clearTimers = () => {
    if (holdTimerRef.current !== null) {
      window.clearTimeout(holdTimerRef.current);
      holdTimerRef.current = null;
    }
    if (repeatTimerRef.current !== null) {
      window.clearInterval(repeatTimerRef.current);
      repeatTimerRef.current = null;
    }
  };

  useEffect(() => () => clearTimers(), []);

  const handlePointerDown = (e: React.PointerEvent<HTMLButtonElement>) => {
    e.preventDefault();
    setPressed(true);
    longPressedRef.current = false;
    scrubbedRef.current = false;

    if (spec.kind === "space") {
      scrubAnchorXRef.current = e.clientX;
      e.currentTarget.setPointerCapture?.(e.pointerId);
    } else if (isChar) {
      setShowPopup(true);
      if (spec.alts && spec.alts.length > 0) {
        holdTimerRef.current = window.setTimeout(() => {
          longPressedRef.current = true;
          setShowPopup(false);
          setShowAlts(true);
        }, 380);
      }
    } else if (spec.kind === "backspace") {
      onTrigger(spec, "");
      e.currentTarget.setPointerCapture?.(e.pointerId);
      holdTimerRef.current = window.setTimeout(() => {
        repeatTimerRef.current = window.setInterval(() => onTrigger(spec, ""), 70);
      }, 360);
    }
  };

  const handlePointerMove = (e: React.PointerEvent<HTMLButtonElement>) => {
    if (spec.kind !== "space" || !pressed || scrubAnchorXRef.current === null || !onCursorMove) {
      return;
    }
    const delta = e.clientX - scrubAnchorXRef.current;
    if (Math.abs(delta) >= 16) {
      const steps = Math.trunc(delta / 16);
      scrubAnchorXRef.current += steps * 16;
      scrubbedRef.current = true;
      setScrubbing(true);
      const dir = steps > 0 ? "right" : "left";
      for (let i = 0; i < Math.abs(steps); i++) {
        onCursorMove(dir);
      }
    }
  };

  const handlePointerUp = () => {
    clearTimers();
    setPressed(false);
    setShowPopup(false);
    setScrubbing(false);
    scrubAnchorXRef.current = null;

    if (showAlts || longPressedRef.current || scrubbedRef.current) {
      scrubbedRef.current = false;
      return;
    }
    if (spec.kind !== "backspace") {
      onTrigger(spec, displayLabel);
    }
  };

  const handlePointerLeave = () => {
    clearTimers();
    setPressed(false);
    setShowPopup(false);
    setScrubbing(false);
    scrubAnchorXRef.current = null;
  };

  const handleAltPick = (alt: string) => {
    setShowAlts(false);
    onTrigger(spec, alt);
  };

  const baseClass = isAccent
    ? "kb-key-cap kb-key-accent"
    : isModifier
      ? "kb-key-cap kb-key-modifier"
      : "kb-key-cap";

  return (
    <div
      className="relative flex min-w-0"
      style={{ flexGrow: spec.weight ?? 1, flexBasis: 0 }}
    >
      {/* Gboard-style elevated key preview bubble */}
      {showPopup && !showAlts && (
        <div
          className="kb-key-popup pointer-events-none absolute bottom-full left-1/2 z-40 mb-1.5 flex h-12 min-w-[44px] -translate-x-1/2 items-center justify-center rounded-xl px-2 font-bn text-2xl font-semibold"
          aria-hidden="true"
        >
          {displayLabel}
        </div>
      )}

      {/* Long-press alternate character popover */}
      {showAlts && spec.alts && (
        <div
          className="kb-key-popup absolute bottom-full left-1/2 z-50 mb-1.5 flex -translate-x-1/2 items-center gap-0.5 rounded-xl p-1"
          role="menu"
          aria-label={`Alternate characters for ${displayLabel}`}
        >
          {spec.alts.map((alt) => (
            <button
              key={alt}
              type="button"
              onClick={() => handleAltPick(alt)}
              className="kb-hover-item flex h-10 min-w-[36px] items-center justify-center rounded-lg px-2 font-bn text-lg font-medium focus-visible:outline-2 focus-visible:outline-[var(--kb-accent)]"
            >
              {alt}
            </button>
          ))}
          <button
            type="button"
            onClick={() => setShowAlts(false)}
            className="kb-hover-item ml-0.5 flex h-8 w-7 items-center justify-center rounded-md text-xs opacity-60"
            aria-label="Close alternates"
          >
            ×
          </button>
        </div>
      )}

      <button
        type="button"
        data-pressed={pressed}
        onPointerDown={handlePointerDown}
        onPointerMove={handlePointerMove}
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerLeave}
        onLostPointerCapture={handlePointerLeave}
        onBlur={handlePointerLeave}
        onPointerLeave={spec.kind === "space" || spec.kind === "backspace" ? undefined : handlePointerLeave}
        style={{
          height: `${heightPx}px`,
          ...(isShiftOnce
            ? {
                background: "color-mix(in srgb, var(--kb-accent) 16%, transparent)",
                borderColor: "var(--kb-accent)",
                borderWidth: "1.5px",
                color: "var(--kb-accent)",
              }
            : undefined),
        }}
        className={`${baseClass} relative flex w-full items-center justify-center px-1 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-[var(--kb-accent)] ${
          spec.kind === "space" ? "cursor-ew-resize touch-none" : "cursor-pointer touch-none"
        }`}
        aria-label={
          spec.kind === "space"
            ? "Space bar"
            : spec.kind === "backspace"
              ? "Backspace"
              : isShift
                ? layoutId === "bn-fixed"
                  ? isShifted ? "Shift active (shifted Bangla layer)" : "Shift (normal Bangla layer)"
                  : layoutId === "bn-phonetic"
                    ? isShifted ? "Shift active (next Avro letter)" : "Shift (Avro lowercase)"
                    : shiftMode === "off"
                      ? "Shift (lowercase)"
                      : shiftMode === "once"
                        ? "Shift active (capitalize next letter)"
                        : "Caps Lock active (uppercase lock)"
                : displayLabel
        }
        aria-pressed={isShift ? isShifted : undefined}
        title={
          isShift
            ? layoutId === "bn-fixed"
              ? isShifted
                ? "শিফটেড বাংলা লেয়ার চালু — মূল বর্ণে ফিরতে চাপুন"
                : "মূল বর্ণ — খ, ঘ, ছ, আ… দেখাতে চাপুন"
              : layoutId === "bn-phonetic"
                ? isShifted
                  ? "পরের একটি অক্ষর শিফটেড হবে — বাতিল করতে আবার চাপুন"
                  : "অভ্র শিফট — পরের একটি অক্ষরের জন্য চাপুন (T/D/N/S/Z)"
                : shiftMode === "off"
                  ? "Lowercase — tap for Capitalize, tap twice for Caps Lock"
                  : shiftMode === "once"
                    ? "Capitalize next letter — tap again for Caps Lock"
                    : "Caps Lock ON — tap to return to lowercase"
            : undefined
        }
      >
        {spec.hint && (
          <span
            className="pointer-events-none absolute top-0.5 right-1.5 font-bn text-[10px] leading-none"
            style={{ color: isAccent ? "rgba(255,255,255,0.8)" : "var(--kb-muted)" }}
          >
            {spec.hint}
          </span>
        )}
        {isShift ? (
          <svg
            viewBox="0 0 24 24"
            className="h-[18px] w-[18px]"
            aria-hidden="true"
          >
            {isCapsLock && layoutId !== "bn-fixed" ? (
              <path
                fill="currentColor"
                d="M12 2.5L4.5 10H9v5.5h6V10h4.5zM6.5 18.5h11v2.5h-11z"
              />
            ) : isShiftOnce || (isCapsLock && layoutId === "bn-fixed") ? (
              <path
                fill="currentColor"
                d="M12 3.5L4.5 11H9v7.5h6V11h4.5z"
              />
            ) : (
              <path
                fill="none"
                stroke="currentColor"
                strokeWidth="1.8"
                strokeLinecap="round"
                strokeLinejoin="round"
                d="M12 4l-7 7h4v8h6v-8h4z"
              />
            )}
          </svg>
        ) : (
          <span
            className={`whitespace-nowrap leading-none ${
              spec.kind === "space"
                ? "font-bn text-[13px] font-medium"
                : isModifier
                  ? "text-[13px] font-semibold"
                  : isChar
                    ? "font-bn text-[19px] font-medium"
                    : "text-[17px] font-semibold"
            }`}
            style={
              spec.kind === "space"
                ? { color: scrubbing ? "var(--kb-accent)" : "var(--kb-muted)" }
                : undefined
            }
          >
            {spec.kind === "space" && scrubbing ? "◄  ►" : displayLabel}
          </span>
        )}
      </button>
    </div>
  );
}
