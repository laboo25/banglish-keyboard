import { useEffect, useRef } from "react";
import { ChevronDown, ChevronUp, Plus } from "lucide-react";
import type { SuggestionItem } from "./SuggestionsDrawer";

interface SuggestionStripProps {
  composingRaw: string;
  composingBangla: string;
  composingInDict: boolean;
  suggestions: SuggestionItem[];
  expanded: boolean;
  pendingDictWord: string;
  onToggleExpand: () => void;
  onPickSuggestion: (word: string) => void;
  onRequestAddDict: (word: string) => void;
  onConfirmAddDict: (word: string) => void;
  onCancelAddDict: () => void;
}

const VISIBLE_COUNT = 4;
const HOLD_MS = 420;

/** Gboard-style candidate bar with unknown-word styling and right-click/hold add-to-dictionary confirmation. */
export function SuggestionStrip({
  composingRaw,
  composingBangla,
  composingInDict,
  suggestions,
  expanded,
  pendingDictWord,
  onToggleExpand,
  onPickSuggestion,
  onRequestAddDict,
  onConfirmAddDict,
  onCancelAddDict,
}: SuggestionStripProps) {
  const holdTimerRef = useRef<number | null>(null);
  const longPressedRef = useRef(false);

  const clearHold = () => {
    if (holdTimerRef.current !== null) {
      window.clearTimeout(holdTimerRef.current);
      holdTimerRef.current = null;
    }
  };

  useEffect(() => () => clearHold(), []);

  if (pendingDictWord) {
    return (
      <div
        className="flex h-10 items-center justify-between gap-2 rounded-lg border border-dashed px-2.5"
        style={{
          borderColor: "var(--kb-warn)",
          background: "color-mix(in srgb, var(--kb-warn) 10%, transparent)",
        }}
        role="alertdialog"
        aria-label="Add word to dictionary confirmation"
      >
        <p className="min-w-0 truncate font-bn text-[12.5px] font-medium" style={{ color: "var(--kb-ink)" }}>
          <span className="font-semibold" style={{ color: "var(--kb-warn)" }}>
            “{pendingDictWord}”
          </span>{" "}
          ডিকশনারিতে যোগ করবেন?
        </p>
        <div className="flex shrink-0 items-center gap-1.5">
          <button
            type="button"
            onClick={() => onConfirmAddDict(pendingDictWord)}
            className="h-7 cursor-pointer rounded-md px-2.5 font-bn text-[12px] font-semibold whitespace-nowrap transition-opacity hover:opacity-90"
            style={{ background: "var(--kb-accent)", color: "var(--kb-accent-ink)" }}
          >
            যোগ করুন
          </button>
          <button
            type="button"
            onClick={onCancelAddDict}
            className="kb-hover-item h-7 cursor-pointer rounded-md border px-2 font-bn text-[12px] font-medium whitespace-nowrap"
            style={{ borderColor: "var(--kb-border)", color: "var(--kb-muted)" }}
          >
            বাতিল
          </button>
        </div>
      </div>
    );
  }

  const hasMore = suggestions.length > VISIBLE_COUNT;
  const inlineSuggestions = suggestions.slice(0, VISIBLE_COUNT);
  const bindUnknownHandlers = (word: string, isUnknown: boolean) => ({
    onContextMenu: (e: React.MouseEvent<HTMLButtonElement>) => {
      if (!isUnknown) return;
      e.preventDefault();
      clearHold();
      onRequestAddDict(word);
    },
    onPointerDown: (e: React.PointerEvent<HTMLButtonElement>) => {
      longPressedRef.current = false;
      clearHold();
      if (e.button === 0 && isUnknown) {
        holdTimerRef.current = window.setTimeout(() => {
          longPressedRef.current = true;
          onRequestAddDict(word);
        }, HOLD_MS);
      }
    },
    onPointerUp: clearHold,
    onPointerLeave: clearHold,
    onPointerCancel: clearHold,
    onClick: () => {
      if (longPressedRef.current) {
        longPressedRef.current = false;
        return;
      }
      onPickSuggestion(word);
    },
  });

  return (
    <div className="flex h-10 items-center gap-1.5 px-2.5">
      {composingBangla && (
        <button
          type="button"
          {...bindUnknownHandlers(composingBangla, !composingInDict)}
          className={`flex h-8 shrink-0 cursor-pointer items-center gap-1.5 rounded-lg px-2.5 font-bn text-[14px] whitespace-nowrap ${
            !composingInDict ? "border border-dashed font-medium italic" : "font-semibold"
          }`}
          style={{
            borderColor: !composingInDict ? "var(--kb-warn)" : "transparent",
            background: !composingInDict
              ? "color-mix(in srgb, var(--kb-warn) 12%, transparent)"
              : "color-mix(in srgb, var(--kb-accent) 14%, transparent)",
            color: !composingInDict ? "var(--kb-warn)" : "var(--kb-accent)",
          }}
          title={
            !composingInDict
              ? `${composingBangla} — ডিকশনারিতে নেই (রাইট-ক্লিক বা ধরে রাখুন যোগ করতে)`
              : "Commit current word"
          }
        >
          <span>{composingBangla}</span>
          <span className="font-mono-code text-[10px] opacity-70">{composingRaw}</span>
          {!composingInDict && <Plus className="h-3 w-3 shrink-0 opacity-85" aria-hidden="true" />}
        </button>
      )}

      <div className="flex min-w-0 flex-1 items-center gap-1 overflow-hidden">
        {inlineSuggestions.map((item) => {
          const isUnknown = !item.inDict;
          return (
            <button
              key={item.word}
              type="button"
              {...bindUnknownHandlers(item.word, isUnknown)}
              className={`kb-hover-item flex h-8 min-w-0 flex-1 cursor-pointer items-center justify-center gap-1 truncate rounded-lg px-2 font-bn text-[15px] whitespace-nowrap transition-colors focus-visible:outline-2 focus-visible:outline-[var(--kb-accent)] ${
                isUnknown ? "border border-dashed italic font-normal" : "font-medium"
              }`}
              style={{
                borderColor: isUnknown ? "var(--kb-warn)" : "transparent",
                background: isUnknown
                  ? "color-mix(in srgb, var(--kb-warn) 9%, transparent)"
                  : undefined,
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

      {hasMore && (
        <button
          type="button"
          onClick={onToggleExpand}
          className="flex h-8 w-8 shrink-0 cursor-pointer items-center justify-center rounded-lg transition-colors focus-visible:outline-2 focus-visible:outline-[var(--kb-accent)]"
          style={{
            background: expanded
              ? "color-mix(in srgb, var(--kb-accent) 16%, transparent)"
              : "transparent",
            color: expanded ? "var(--kb-accent)" : "var(--kb-muted)",
          }}
          aria-expanded={expanded}
          aria-label={expanded ? "Collapse suggestions" : "Show all suggestions"}
          title={expanded ? "Collapse suggestions" : `Show all ${suggestions.length} suggestions`}
        >
          {expanded ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
        </button>
      )}
    </div>
  );
}
