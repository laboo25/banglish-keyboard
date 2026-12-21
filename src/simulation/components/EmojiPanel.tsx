import { EMOJI_REGISTRY, QUICK_BANGLA_PHRASES } from "../registry/layoutRegistry";

interface EmojiPanelProps {
  onPick: (value: string) => void;
  onBack: () => void;
  keyHeight?: number;
}

export function EmojiPanel({ onPick, onBack, keyHeight = 46 }: EmojiPanelProps) {
  const tileHeight = Math.min(48, Math.max(38, keyHeight - 2));
  return (
    <div className="flex flex-col gap-1.5 px-1 pb-1">
      <div className="flex items-center gap-1.5 overflow-x-auto pb-0.5">
        {QUICK_BANGLA_PHRASES.map((phrase) => (
          <button
            key={phrase}
            type="button"
            onClick={() => onPick(`${phrase} `)}
            className="kb-key-cap flex h-8 shrink-0 cursor-pointer items-center rounded-lg px-2.5 font-bn text-[12px] font-medium whitespace-nowrap"
          >
            {phrase}
          </button>
        ))}
      </div>

      <div className="grid grid-cols-8 gap-1.5">
        {EMOJI_REGISTRY.map((emoji) => (
          <button
            key={emoji}
            type="button"
            style={{ height: `${tileHeight}px` }}
            onClick={() => onPick(emoji)}
            className="kb-key-cap flex cursor-pointer items-center justify-center rounded-lg text-xl"
            aria-label={`Insert ${emoji}`}
          >
            {emoji}
          </button>
        ))}
      </div>

      <div className="flex items-center justify-end">
        <button
          type="button"
          onClick={onBack}
          className="kb-key-cap kb-key-modifier flex h-9 cursor-pointer items-center rounded-lg px-4 text-xs font-semibold whitespace-nowrap"
        >
          Back to Keys
        </button>
      </div>
    </div>
  );
}
