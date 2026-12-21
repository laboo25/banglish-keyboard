import { useEffect, useRef } from "react";
import { Plus } from "lucide-react";

export interface SuggestionItem {
  word: string;
  inDict: boolean;
}

interface SuggestionsDrawerProps {
  suggestions: SuggestionItem[];
  heightPx: number;
  onPickSuggestion: (word: string) => void;
  onRequestAddDict: (word: string) => void;
}

const HOLD_MS = 420;

/** Gboard-style scrollable suggestion drawer with unknown-word styling and long-press/right-click add prompt. */
export function SuggestionsDrawer({
  suggestions,
  heightPx,
  onPickSuggestion,
  onRequestAddDict,
}: SuggestionsDrawerProps) {
  const holdTimerRef = useRef<number | null>(null);
  const longPressedRef = useRef(false);

  const clearHold = () => {
    if (holdTimerRef.current !== null) {
      window.clearTimeout(holdTimerRef.current);
      holdTimerRef.current = null;
    }
  };

  useEffect(() => () => clearHold(), []);

  return (
    <div
      className="mt-1 grid grid-cols-3 gap-1.5 overflow-y-auto rounded-xl border p-2 sm:grid-cols-4"
      style={{
        height: `${heightPx}px`,
        borderColor: "var(--kb-border)",
        background: "color-mix(in srgb, var(--kb-key) 72%, transparent)",
      }}
      role="listbox"
      aria-label="All Bangla suggestions"
    >
      {suggestions.map((item) => {
        const isUnknown = !item.inDict;
        return (
          <button
            key={item.word}
            type="button"
            onContextMenu={(e) => {
              if (!isUnknown) return;
              e.preventDefault();
              clearHold();
              onRequestAddDict(item.word);
            }}
            onPointerDown={(e) => {
              longPressedRef.current = false;
              clearHold();
              if (e.button === 0 && isUnknown) {
                holdTimerRef.current = window.setTimeout(() => {
                  longPressedRef.current = true;
                  onRequestAddDict(item.word);
                }, HOLD_MS);
              }
            }}
            onPointerUp={clearHold}
            onPointerLeave={clearHold}
            onPointerCancel={clearHold}
            onClick={() => {
              if (longPressedRef.current) {
                longPressedRef.current = false;
                return;
              }
              onPickSuggestion(item.word);
            }}
            className={`kb-hover-item flex h-9 cursor-pointer items-center justify-center gap-1 truncate rounded-lg border px-2 font-bn text-[15px] transition-colors ${
              isUnknown ? "border-dashed italic font-normal" : "border-solid font-medium hover:border-[var(--kb-accent)]"
            }`}
            style={{
              borderColor: isUnknown ? "var(--kb-warn)" : "var(--kb-border)",
              background: isUnknown
                ? "color-mix(in srgb, var(--kb-warn) 10%, var(--kb-key))"
                : "var(--kb-key)",
              color: isUnknown ? "var(--kb-warn)" : "var(--kb-ink)",
            }}
            title={
              isUnknown
                ? `${item.word} — ডিকশনারিতে নেই (রাইট-ক্লিক বা ধরে রাখুন যোগ করতে)`
                : item.word
            }
          >
            <span className="truncate">{item.word}</span>
            {isUnknown && <Plus className="h-3 w-3 shrink-0 opacity-80" aria-hidden="true" />}
          </button>
        );
      })}
    </div>
  );
}
