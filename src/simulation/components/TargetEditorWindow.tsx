import { Copy, Check, Trash2, FileText } from "lucide-react";
import { useState } from "react";

interface TargetEditorWindowProps {
  text: string;
  onChange: (value: string) => void;
  lastEvent: string;
  activeLayoutLabel: string;
  editorRef?: React.RefObject<HTMLTextAreaElement | null>;
}

const SAMPLE_LINES = [
  "আমি বাংলায় গান গাই।",
  "বর্ণবোর্ড — Windows টাচ ও মাউস বাংলা কীবোর্ড।",
  "ধন্যবাদ! কেমন আছেন?",
];

/** Simulated Windows 11 Notepad target window proving focus never steals from target app. */
export function TargetEditorWindow({
  text,
  onChange,
  lastEvent,
  activeLayoutLabel,
  editorRef,
}: TargetEditorWindowProps) {
  const [copied, setCopied] = useState(false);

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(text);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1600);
    } catch {
      setCopied(false);
    }
  };

  const charCount = Array.from(text).length;
  const wordCount = text.trim() ? text.trim().split(/\s+/).length : 0;

  return (
    <div className="desktop-glass relative z-20 mx-auto flex h-full max-h-[340px] w-full max-w-2xl flex-col overflow-hidden rounded-xl shadow-lg">
      {/* Simulated Windows title bar */}
      <div
        className="flex h-10 items-center justify-between border-b px-3.5 text-xs select-none"
        style={{ borderColor: "var(--bb-border)" }}
      >
        <div className="flex items-center gap-2">
          <FileText className="h-3.5 w-3.5 opacity-70" />
          <span className="font-medium">bangla-notes.txt</span>
          <span className="opacity-45" aria-hidden="true">
            ·
          </span>
          <span style={{ color: "var(--bb-muted)" }}>Target Windows App</span>
        </div>

        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={handleCopy}
            className="flex h-7 cursor-pointer items-center gap-1 rounded-md px-2 text-xs font-medium hover:bg-black/6 dark:hover:bg-white/10"
            title="Copy typed Bangla text"
          >
            {copied ? <Check className="h-3.5 w-3.5" /> : <Copy className="h-3.5 w-3.5" />}
            <span>{copied ? "Copied" : "Copy"}</span>
          </button>
          <button
            type="button"
            onClick={() => onChange("")}
            className="flex h-7 cursor-pointer items-center gap-1 rounded-md px-2 text-xs font-medium hover:bg-black/6 dark:hover:bg-white/10"
            title="Clear editor"
          >
            <Trash2 className="h-3.5 w-3.5" />
            <span>Clear</span>
          </button>
        </div>
      </div>

      {/* Live text area receiving injected Unicode characters */}
      <textarea
        ref={editorRef}
        value={text}
        onChange={(e) => onChange(e.target.value)}
        placeholder="Tap or click keys on the floating keyboard below — e.g. type a-m-i to see আমি typed live…"
        className="w-full flex-1 resize-none bg-transparent p-4 font-bn text-lg leading-relaxed outline-none placeholder:opacity-50"
        style={{ color: "var(--bb-ink)" }}
      />

      {/* Quiet bottom status line with quick sample inserts */}
      <div
        className="flex flex-wrap items-center justify-between gap-2 border-t px-3.5 py-2 text-[11px]"
        style={{ borderColor: "var(--bb-border)", color: "var(--bb-muted)" }}
      >
        <div className="flex items-center gap-2 font-mono-code">
          <span>{wordCount} words</span>
          <span aria-hidden="true">·</span>
          <span>{charCount} chars</span>
          <span aria-hidden="true">·</span>
          <span>{activeLayoutLabel}</span>
          {lastEvent && (
            <>
              <span aria-hidden="true">·</span>
              <span className="truncate max-w-[160px]">{lastEvent}</span>
            </>
          )}
        </div>

        <div className="flex items-center gap-1.5">
          {SAMPLE_LINES.map((sample, i) => (
            <button
              key={sample}
              type="button"
              onClick={() => onChange(text ? `${text}\n${sample}` : sample)}
              className="cursor-pointer rounded px-1.5 py-0.5 font-bn text-[11px] hover:bg-black/8 dark:hover:bg-white/10"
            >
              Sample {i + 1}
            </button>
          ))}
        </div>
      </div>
    </div>
  );
}
