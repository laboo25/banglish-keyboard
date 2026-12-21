import { useMemo, useRef, useState } from "react";
import {
  KEYBOARD_LAYOUTS,
  type KeySpec,
  type LayoutId,
} from "../registry/layoutRegistry";
import {
  computeDockStyle,
  snapDragPosition,
  type DockZone,
} from "../registry/dockRegistry";
import {
  getKeyboardTheme,
  getSizeTier,
  themeToCssVars,
  type KeyboardSizeId,
  type KeyboardThemeId,
} from "../registry/themeRegistry";
import {
  addUserDictEntry,
  computeLiveDiff,
  getBanglaSuggestions,
  getPlainSuggestions,
  isWordInDictionary,
  loadRecentWords,
  loadUserDict,
  recordRecentWord,
  saveRecentWords,
  saveUserDict,
  transliterateBangla,
  type RecentWordEntry,
  type UserDictEntry,
} from "../registry/banglaEngine";
import { playKeyTap } from "../registry/soundFeedback";
import { KeyCap, type ShiftMode } from "./KeyCap";
import { KeyboardToolbar } from "./KeyboardToolbar";
import { SuggestionStrip } from "./SuggestionStrip";
import { SuggestionsDrawer, type SuggestionItem } from "./SuggestionsDrawer";
import { EmojiPanel } from "./EmojiPanel";
import { KeyboardOptionsPanel } from "./KeyboardOptionsPanel";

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
  liveTyping: boolean;
  onLiveTypingChange: (value: boolean) => void;
  docked: boolean;
  onDockedChange: (value: boolean) => void;
  dockZone: DockZone;
  onDockZoneChange: (zone: DockZone) => void;
  pos: { x: number; y: number };
  onPosChange: (pos: { x: number; y: number }) => void;
  containerRef: React.RefObject<HTMLDivElement | null>;
  onInsertText: (text: string) => void;
  onReplaceText: (backspaces: number, insert: string) => void;
  onBackspace: () => void;
  onCursorMove: (direction: "left" | "right") => void;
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
  liveTyping,
  onLiveTypingChange,
  docked,
  onDockedChange,
  dockZone,
  onDockZoneChange,
  pos,
  onPosChange,
  containerRef,
  onInsertText,
  onReplaceText,
  onBackspace,
  onCursorMove,
  onHide,
  onLastEvent,
}: FloatingKeyboardProps) {
  const [shiftMode, setShiftMode] = useState<ShiftMode>("off");
  const [previousLayout, setPreviousLayout] = useState<LayoutId>("bn-phonetic");
  const [composingRaw, setComposingRaw] = useState("");
  const emittedRef = useRef("");
  const [plainWord, setPlainWord] = useState("");
  const [recentWords, setRecentWords] = useState<RecentWordEntry[]>(() => loadRecentWords());
  const [userDict, setUserDict] = useState<UserDictEntry[]>(() => loadUserDict());
  const [pendingDictWord, setPendingDictWord] = useState("");
  const [showOptions, setShowOptions] = useState(false);
  const [suggestionsExpanded, setSuggestionsExpanded] = useState(false);
  const dragRef = useRef<{ startX: number; startY: number; origX: number; origY: number } | null>(
    null
  );
  const shellRef = useRef<HTMLDivElement | null>(null);

  const theme = getKeyboardTheme(themeId);
  const sizeSpec = getSizeTier(size);
  const composingBangla = useMemo(() => transliterateBangla(composingRaw), [composingRaw]);
  const composingInDict = useMemo(
    () => (composingBangla ? isWordInDictionary(composingBangla, userDict) : true),
    [composingBangla, userDict]
  );
  const suggestions = useMemo<SuggestionItem[]>(() => {
    const dictMode = layout === "bn-fixed" ? "bn" : layout === "en-qwerty" ? "en" : "none";
    const words = composingRaw
      ? getBanglaSuggestions(composingRaw, recentWords, userDict)
      : plainWord
        ? getPlainSuggestions(plainWord, recentWords, dictMode, userDict)
        : getBanglaSuggestions("", recentWords, userDict);
    return words.map((word) => ({ word, inDict: isWordInDictionary(word, userDict) }));
  }, [composingRaw, plainWord, layout, recentWords, userDict]);

  if (!visible) return null;

  const rememberWord = (word: string) => {
    setRecentWords((prev) => {
      const next = recordRecentWord(prev, word);
      if (next !== prev) saveRecentWords(next);
      return next;
    });
  };

  const finalizeOrCommit = (): string => {
    if (plainWord) {
      rememberWord(plainWord);
      setPlainWord("");
    }
    if (liveTyping) {
      const word = emittedRef.current || (composingRaw ? transliterateBangla(composingRaw) : "");
      emittedRef.current = "";
      setComposingRaw("");
      if (word) rememberWord(word);
      return word;
    }
    if (!composingRaw) return "";
    const word = transliterateBangla(composingRaw);
    setComposingRaw("");
    emittedRef.current = "";
    rememberWord(word);
    return word;
  };

  const handleDragStart = (e: React.PointerEvent<HTMLDivElement>) => {
    e.preventDefault();
    const container = containerRef.current;
    const shell = shellRef.current;
    if (!container || !shell) return;

    const cRect = container.getBoundingClientRect();
    const sRect = shell.getBoundingClientRect();
    const currentX = Math.round(sRect.left - cRect.left);
    const currentY = Math.round(sRect.top - cRect.top);

    if (docked) {
      onDockedChange(false);
      onDockZoneChange("free");
      onPosChange({ x: currentX, y: currentY });
    }

    dragRef.current = { startX: e.clientX, startY: e.clientY, origX: currentX, origY: currentY };
    let lastMatched: DockZone | null = null;
    const handleMove = (ev: PointerEvent) => {
      if (!dragRef.current || !containerRef.current || !shellRef.current) return;
      const bounds = containerRef.current.getBoundingClientRect();
      const kbBounds = shellRef.current.getBoundingClientRect();
      const rawX = dragRef.current.origX + (ev.clientX - dragRef.current.startX);
      const rawY = dragRef.current.origY + (ev.clientY - dragRef.current.startY);
      const snapped = snapDragPosition(
        bounds.width,
        bounds.height,
        kbBounds.width,
        kbBounds.height,
        rawX,
        rawY,
        20
      );
      lastMatched = snapped.matched;
      onPosChange({ x: snapped.x, y: snapped.y });
    };
    const handleUp = () => {
      dragRef.current = null;
      window.removeEventListener("pointermove", handleMove);
      window.removeEventListener("pointerup", handleUp);
      if (lastMatched) {
        onDockZoneChange(lastMatched);
        onDockedChange(true);
        onLastEvent(`Snapped: ${lastMatched}`);
      }
    };
    window.addEventListener("pointermove", handleMove);
    window.addEventListener("pointerup", handleUp);
  };

  const handleKeyTrigger = (spec: KeySpec, value: string) => {
    const isMod = spec.kind !== "char";
    playKeyTap(soundOn, isMod);
    if (pendingDictWord) setPendingDictWord("");

    switch (spec.kind) {
      case "shift":
        setShiftMode((prev) => {
          const next: ShiftMode =
            layout === "bn-fixed"
              ? prev === "off"
                ? "lock"
                : "off"
              : layout === "bn-phonetic"
                ? prev === "off"
                  ? "once"
                  : "off"
                : prev === "off"
                  ? "once"
                  : prev === "once"
                    ? "lock"
                    : "off";
          onLastEvent(
            next === "off"
              ? layout === "bn-fixed"
                ? "Base Layer"
                : "Lowercase"
              : next === "once"
                ? "Shift (1 key)"
                : layout === "bn-fixed"
                  ? "Shifted Layer"
                  : "Caps Lock ON"
          );
          return next;
        });
        return;
      case "symbols": {
        const word = finalizeOrCommit();
        setSuggestionsExpanded(false);
        if (layout === "bn-symbols") {
          onLayoutChange(previousLayout);
        } else {
          if (!liveTyping && word) onInsertText(word);
          if (layout !== "emoji") setPreviousLayout(layout);
          onLayoutChange("bn-symbols");
        }
        setShiftMode("off");
        return;
      }
      case "emoji": {
        const word = finalizeOrCommit();
        setSuggestionsExpanded(false);
        if (!liveTyping && word) onInsertText(word);
        if (layout === "emoji") {
          onLayoutChange(previousLayout);
        } else {
          if (layout !== "bn-symbols") setPreviousLayout(layout);
          onLayoutChange("emoji");
        }
        setShiftMode("off");
        return;
      }
      case "lang": {
        const word = finalizeOrCommit();
        setSuggestionsExpanded(false);
        if (!liveTyping && word) onInsertText(word);
        const nextLayout: LayoutId =
          layout === "bn-phonetic" ? "bn-fixed" : layout === "bn-fixed" ? "en-qwerty" : "bn-phonetic";
        setPreviousLayout(nextLayout);
        onLayoutChange(nextLayout);
        setShiftMode("off");
        return;
      }
      case "backspace":
        if (composingRaw.length > 0) {
          const nextRaw = composingRaw.slice(0, -1);
          setComposingRaw(nextRaw);
          if (liveTyping) {
            const nextBn = transliterateBangla(nextRaw);
            const { backspaces, insert } = computeLiveDiff(emittedRef.current, nextBn);
            emittedRef.current = nextBn;
            onReplaceText(backspaces, insert);
            onLastEvent(backspaces > 0 || insert ? `Live -${backspaces} "${insert}"` : "Buffer pop");
          } else {
            onLastEvent("Buffer pop");
          }
        } else {
          setPlainWord((prev) => prev.slice(0, -1));
          onBackspace();
          onLastEvent("VK_BACK");
        }
        return;
      case "space": {
        const finalized = finalizeOrCommit();
        setSuggestionsExpanded(false);
        if (!liveTyping && finalized) {
          onInsertText(`${finalized} `);
          onLastEvent(`Commit "${finalized}"`);
        } else {
          onInsertText(" ");
          onLastEvent(finalized ? `Finalized "${finalized}"` : "VK_SPACE");
        }
        return;
      }
      case "enter": {
        const finalized = finalizeOrCommit();
        setSuggestionsExpanded(false);
        onInsertText(!liveTyping && finalized ? `${finalized}\n` : "\n");
        onLastEvent("VK_RETURN");
        return;
      }
      case "char": {
        const isAsciiAlpha = /^[a-zA-Z]$/.test(value);
        if (layout === "bn-phonetic" && isAsciiAlpha) {
          if (plainWord) setPlainWord("");
          const nextRaw = composingRaw + value;
          setComposingRaw(nextRaw);
          if (liveTyping) {
            const nextBn = transliterateBangla(nextRaw);
            const { backspaces, insert } = computeLiveDiff(emittedRef.current, nextBn);
            emittedRef.current = nextBn;
            onReplaceText(backspaces, insert);
            onLastEvent(`Live "${nextBn}"`);
          } else {
            onLastEvent(`Buffer "${nextRaw}"`);
          }
        } else {
          const pending = finalizeOrCommit();
          if (/^[\p{L}\p{N}\u0980-\u09FF]+$/u.test(value)) {
            setPlainWord((prev) => prev + value);
          } else if (plainWord) {
            rememberWord(plainWord);
            setPlainWord("");
          }
          const out = !liveTyping && pending ? pending + value : value;
          onInsertText(out);
          onLastEvent(`Unicode "${out}"`);
        }
        if (shiftMode === "once") setShiftMode("off");
        return;
      }
    }
  };

  const handleSuggestionPick = (word: string) => {
    playKeyTap(soundOn, false);
    if (plainWord && !composingRaw) {
      onReplaceText(Array.from(plainWord).length, `${word} `);
    } else if (liveTyping) {
      const { backspaces, insert } = computeLiveDiff(emittedRef.current, `${word} `);
      emittedRef.current = "";
      onReplaceText(backspaces, insert);
    } else {
      emittedRef.current = "";
      onInsertText(`${word} `);
    }
    setComposingRaw("");
    setPlainWord("");
    setPendingDictWord("");
    setSuggestionsExpanded(false);
    rememberWord(word);
    onLastEvent(`Pick "${word}"`);
  };

  const handleConfirmAddDict = (word: string) => {
    const latin = layout === "bn-phonetic" && composingRaw && word.trim() === composingBangla.trim() ? composingRaw : "";
    setUserDict((prev) => {
      const next = addUserDictEntry(prev, latin, word);
      if (next !== prev) saveUserDict(next);
      return next;
    });
    rememberWord(word);
    setPendingDictWord("");
    onLastEvent(`Added "${word}" to dictionary`);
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
    ...computeDockStyle(docked ? dockZone : "free", pos),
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
        onToggleDock={() => {
          const nextDocked = !docked;
          onDockedChange(nextDocked);
          onDockZoneChange(nextDocked ? "bottom" : "free");
        }}
        onToggleOptions={() => setShowOptions((prev) => !prev)}
        onHide={onHide}
      />

      {showOptions ? (
        <KeyboardOptionsPanel
          themeId={themeId} onThemeChange={onThemeChange}
          size={size} onSizeChange={onSizeChange}
          opacity={opacity} onOpacityChange={onOpacityChange}
          liveTyping={liveTyping}
          onToggleLiveTyping={() => {
            if (!liveTyping && composingRaw) {
              onInsertText(transliterateBangla(composingRaw));
              setComposingRaw("");
            }
            emittedRef.current = "";
            onLiveTypingChange(!liveTyping);
          }}
          dockZone={docked ? dockZone : "free"}
          onDockZoneChange={(zone) => {
            onDockZoneChange(zone);
            onDockedChange(zone !== "free");
            onLastEvent(`Docked: ${zone}`);
          }}
          minHeightPx={4 * sizeSpec.keyHeight + 18 + 38}
          onClose={() => setShowOptions(false)}
        />
      ) : (
        <>
      {layout !== "emoji" && (
        <SuggestionStrip
          composingRaw={composingRaw}
          composingBangla={composingBangla}
          composingInDict={composingInDict}
          suggestions={suggestions}
          expanded={suggestionsExpanded && suggestions.length > 4}
          pendingDictWord={pendingDictWord}
          onToggleExpand={() => setSuggestionsExpanded((prev) => !prev)}
          onPickSuggestion={handleSuggestionPick}
          onRequestAddDict={(word) => setPendingDictWord(word)}
          onConfirmAddDict={handleConfirmAddDict}
          onCancelAddDict={() => setPendingDictWord("")}
        />
      )}

      {layout === "emoji" ? (
        <EmojiPanel
          onPick={(val) => {
            playKeyTap(soundOn, false);
            onInsertText(val);
            onLastEvent(`Emoji "${val}"`);
          }}
          keyHeight={sizeSpec.keyHeight} onBack={() => onLayoutChange(previousLayout)}
        />
      ) : suggestionsExpanded && suggestions.length > 4 ? (
        <SuggestionsDrawer
          suggestions={suggestions}
          heightPx={4 * sizeSpec.keyHeight + 18}
          onPickSuggestion={handleSuggestionPick}
          onRequestAddDict={(word) => setPendingDictWord(word)}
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
                  shiftMode={shiftMode} layoutId={layout}
                  heightPx={sizeSpec.keyHeight}
                  onTrigger={handleKeyTrigger}
                  onCursorMove={(dir) => {
                    const pending = finalizeOrCommit();
                    if (!liveTyping && pending) onInsertText(pending);
                    onCursorMove(dir);
                    onLastEvent(dir === "left" ? "VK_LEFT" : "VK_RIGHT");
                  }}
                />
              ))}
            </div>
          ))}
        </div>
      )}
        </>
      )}
    </div>
  );
}
