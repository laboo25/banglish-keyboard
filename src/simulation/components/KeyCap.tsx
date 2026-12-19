import { useRef, useState } from "react";
import type { KeySpec } from "../registry/layoutRegistry";

interface KeyCapProps {
  spec: KeySpec;
  shifted: boolean;
  heightPx: number;
  onTrigger: (spec: KeySpec, value: string) => void;
}

/** Reusable Gboard-style key cap with press bubble preview and long-press alternates. */
export function KeyCap({ spec, shifted, heightPx, onTrigger }: KeyCapProps) {
  const [pressed, setPressed] = useState(false);
  const [showPopup, setShowPopup] = useState(false);
  const [showAlts, setShowAlts] = useState(false);
  const holdTimerRef = useRef<number | null>(null);
  const repeatTimerRef = useRef<number | null>(null);
  const longPressedRef = useRef(false);

  const isChar = spec.kind === "char";
  const isAccent = spec.kind === "enter";
  const isModifier = !isChar && !isAccent && spec.kind !== "space";
  const displayLabel = isChar && shifted && spec.shiftLabel ? spec.shiftLabel : spec.label;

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

  const handlePointerDown = (e: React.PointerEvent<HTMLButtonElement>) => {
    e.preventDefault();
    setPressed(true);
    longPressedRef.current = false;

    if (isChar) {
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
      holdTimerRef.current = window.setTimeout(() => {
        repeatTimerRef.current = window.setInterval(() => onTrigger(spec, ""), 70);
      }, 360);
    }
  };

  const handlePointerUp = () => {
    clearTimers();
    setPressed(false);
    setShowPopup(false);

    if (showAlts || longPressedRef.current) return;
    if (spec.kind !== "backspace") {
      onTrigger(spec, displayLabel);
    }
  };

  const handlePointerLeave = () => {
    clearTimers();
    setPressed(false);
    setShowPopup(false);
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
        onPointerUp={handlePointerUp}
        onPointerCancel={handlePointerLeave}
        onPointerLeave={handlePointerLeave}
        style={{ height: `${heightPx}px` }}
        className={`${baseClass} relative flex w-full cursor-pointer items-center justify-center px-1 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-[var(--kb-accent)] ${
          spec.kind === "shift" && shifted ? "ring-2 ring-[var(--kb-accent)]" : ""
        }`}
        aria-label={spec.kind === "space" ? "Space bar" : spec.kind === "backspace" ? "Backspace" : displayLabel}
      >
        {spec.hint && (
          <span
            className="pointer-events-none absolute top-0.5 right-1.5 font-bn text-[10px] leading-none"
            style={{ color: isAccent ? "rgba(255,255,255,0.8)" : "var(--kb-muted)" }}
          >
            {spec.hint}
          </span>
        )}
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
          style={spec.kind === "space" ? { color: "var(--kb-muted)" } : undefined}
        >
          {displayLabel}
        </span>
      </button>
    </div>
  );
}
