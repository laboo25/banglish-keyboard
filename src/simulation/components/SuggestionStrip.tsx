import type { LayoutId } from "../registry/layoutRegistry";

interface SuggestionStripProps {
  composingRaw: string;
  composingBangla: string;
  suggestions: string[];
  activeLayout: LayoutId;
  onPickSuggestion: (word: string) => void;
  onSwitchLayout: (next: LayoutId) => void;
}

/** Gboard-style candidate bar with composing preview and one-tap layout cycle. */
export function SuggestionStrip({
  composingRaw,
  composingBangla,
  suggestions,
  activeLayout,
  onPickSuggestion,
  onSwitchLayout,
}: SuggestionStripProps) {
  const modeButtonLabel =
    activeLayout === "bn-phonetic"
      ? "কখ"
      : activeLayout === "bn-fixed"
        ? "EN"
        : "অভ্র";

  const handleCycle = () => {
    if (activeLayout === "bn-phonetic") onSwitchLayout("bn-fixed");
    else if (activeLayout === "bn-fixed") onSwitchLayout("en-qwerty");
    else onSwitchLayout("bn-phonetic");
  };

  return (
    <div className="flex h-10 items-center gap-1.5 px-2.5">
      {composingBangla && (
        <button
          type="button"
          onClick={() => onPickSuggestion(composingBangla)}
          className="flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg px-2.5 font-bn text-[14px] font-semibold whitespace-nowrap"
          style={{
            background: "color-mix(in srgb, var(--kb-accent) 14%, transparent)",
            color: "var(--kb-accent)",
          }}
          title="Commit current word"
        >
          <span>{composingBangla}</span>
          <span className="font-mono-code text-[10px] opacity-70">{composingRaw}</span>
        </button>
      )}

      <div className="flex min-w-0 flex-1 items-center gap-1 overflow-x-auto">
        {suggestions.map((word) => (
          <button
            key={word}
            type="button"
            onClick={() => onPickSuggestion(word)}
            className="kb-hover-item flex h-8 flex-1 cursor-pointer items-center justify-center rounded-lg px-2 font-bn text-[15px] font-medium whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-[var(--kb-accent)]"
            style={{ color: "var(--kb-ink)" }}
          >
            {word}
          </button>
        ))}
      </div>

      <button
        type="button"
        onClick={handleCycle}
        className="kb-key-cap kb-key-modifier flex h-8 shrink-0 cursor-pointer items-center justify-center rounded-lg px-3 font-bn text-[12px] font-semibold whitespace-nowrap"
        title="Switch between Phonetic Bangla, Fixed Bangla, and English"
      >
        {modeButtonLabel}
      </button>
    </div>
  );
}
