import { useEffect, useState } from "react";
import { X, Copy, Check } from "lucide-react";
import {
  KEYBOARD_SOURCE_FILES,
  PROJECT_DOC_FILES,
  type InspectedFile,
} from "../registry/projectFilesRegistry";
import { APP_VERSION } from "../registry/version";

interface SourceInspectorProps {
  open: boolean;
  initialTab: "source" | "docs" | "release";
  onClose: () => void;
}

export function SourceInspector({ open, initialTab, onClose }: SourceInspectorProps) {
  const [tab, setTab] = useState<"source" | "docs" | "release">(initialTab);
  const [selectedPath, setSelectedPath] = useState<string>(KEYBOARD_SOURCE_FILES[0].path);
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    setTab(initialTab);
    if (initialTab === "source") setSelectedPath(KEYBOARD_SOURCE_FILES[0].path);
    if (initialTab === "docs") setSelectedPath(PROJECT_DOC_FILES[0].path);
  }, [open, initialTab]);

  if (!open) return null;

  const list = tab === "docs" ? PROJECT_DOC_FILES : KEYBOARD_SOURCE_FILES;
  const activeFile: InspectedFile =
    list.find((f) => f.path === selectedPath) ?? list[0];

  const handleCopyCode = async () => {
    try {
      await navigator.clipboard.writeText(activeFile.content);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1500);
    } catch {
      setCopied(false);
    }
  };

  return (
    <aside
      className="fixed inset-y-0 right-0 z-50 flex w-full max-w-[780px] flex-col border-l shadow-2xl"
      style={{
        background: "var(--bb-panel-solid)",
        borderColor: "var(--bb-border)",
        color: "var(--bb-ink)",
      }}
      aria-label="Rust and Slint source inspector"
    >
      {/* Top header */}
      <div
        className="flex h-14 shrink-0 items-center justify-between border-b px-5"
        style={{ borderColor: "var(--bb-border)" }}
      >
        <div className="flex items-center gap-5">
          <h2 className="text-sm font-semibold whitespace-nowrap">
            Main Project Explorer
          </h2>
          <div className="flex items-center gap-1 rounded-lg bg-black/5 p-0.5 dark:bg-white/8">
            {(
              [
                ["source", "keyboard/ Code"],
                ["docs", "Project Docs"],
                ["release", "Alpha & Release"],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                onClick={() => {
                  setTab(id);
                  if (id === "source") setSelectedPath(KEYBOARD_SOURCE_FILES[0].path);
                  if (id === "docs") setSelectedPath(PROJECT_DOC_FILES[0].path);
                }}
                className={`cursor-pointer rounded-md px-3 py-1 text-xs font-medium whitespace-nowrap transition-colors ${
                  tab === id
                    ? "bg-white text-slate-900 shadow-sm dark:bg-slate-800 dark:text-slate-100"
                    : "opacity-70 hover:opacity-100"
                }`}
              >
                {label}
              </button>
            ))}
          </div>
        </div>

        <button
          type="button"
          onClick={onClose}
          className="flex h-8 w-8 cursor-pointer items-center justify-center rounded-md hover:bg-black/6 dark:hover:bg-white/10"
          aria-label="Close inspector"
        >
          <X className="h-4 w-4" />
        </button>
      </div>

      {tab === "release" ? (
        <div className="flex-1 overflow-y-auto p-6 space-y-6">
          <div>
            <p className="text-xs font-medium" style={{ color: "var(--bb-muted)" }}>
              Current Version · Free & Open Source (MIT / Apache-2.0)
            </p>
            <h3 className="mt-1 text-2xl font-semibold tracking-tight">
              {APP_VERSION.name} v{APP_VERSION.version}
            </h3>
            <p className="mt-2 text-sm leading-relaxed" style={{ color: "var(--bb-muted)" }}>
              All Alpha phases in <span className="font-mono-code">alpha version.MD</span> are
              completed. The next planned milestone is documented in{" "}
              <span className="font-mono-code">beta version.md</span> (v0.2.0).
            </p>
          </div>

          <div
            className="grid gap-4 border-y py-5 sm:grid-cols-2"
            style={{ borderColor: "var(--bb-border)" }}
          >
            <div>
              <div className="text-xs" style={{ color: "var(--bb-muted)" }}>
                GitHub Windows Setup Installer
              </div>
              <div className="mt-1 font-mono-code text-sm font-medium break-all">
                {APP_VERSION.releaseSetup}
              </div>
            </div>
            <div>
              <div className="text-xs" style={{ color: "var(--bb-muted)" }}>
                GitHub Windows Executable
              </div>
              <div className="mt-1 font-mono-code text-sm font-medium break-all">
                {APP_VERSION.releaseArtifact}
              </div>
            </div>
            <div>
              <div className="text-xs" style={{ color: "var(--bb-muted)" }}>
                GitHub Portable Archive
              </div>
              <div className="mt-1 font-mono-code text-sm font-medium break-all">
                {APP_VERSION.releaseArchive}
              </div>
            </div>
            <div>
              <div className="text-xs" style={{ color: "var(--bb-muted)" }}>
                Main App Location
              </div>
              <div className="mt-1 font-mono-code text-sm font-medium">
                keyboard/ (Rust + Slint)
              </div>
            </div>
            <div>
              <div className="text-xs" style={{ color: "var(--bb-muted)" }}>
                Max File Size Compliance
              </div>
              <div className="mt-1 font-mono-code text-sm font-medium">
                {Math.max(...KEYBOARD_SOURCE_FILES.map((f) => f.lines))} / 550 lines max
              </div>
            </div>
          </div>

          <div className="space-y-3">
            <h4 className="text-sm font-semibold">Build locally on Windows / Linux</h4>
            <pre
              className="overflow-x-auto rounded-lg border p-4 font-mono-code text-xs leading-relaxed"
              style={{ borderColor: "var(--bb-border)" }}
            >{`cd keyboard
cargo run --release

# Windows x64 release artifact (automated in GitHub Actions)
cargo build --release --target x86_64-pc-windows-msvc`}</pre>
          </div>

          <div className="space-y-2">
            <h4 className="text-sm font-semibold">Ready for Beta (v0.2.0)</h4>
            <ul className="space-y-1.5 text-sm" style={{ color: "var(--bb-muted)" }}>
              <li>01. Bundle SIL OFL Hind Siliguri / Noto Sans Bengali TTF into binary</li>
              <li>02. Expand Bangla phonetic dictionary (15,000+ words) with adaptive ranking</li>
              <li>03. Add system tray icon, Win+Shift+B toggle, and startup persistence</li>
              <li>04. Multi-monitor DPI scaling & magnetic edge snapping</li>
            </ul>
          </div>
        </div>
      ) : (
        <div className="flex min-h-0 flex-1">
          {/* File list sidebar */}
          <div
            className="w-60 shrink-0 overflow-y-auto border-r p-3"
            style={{ borderColor: "var(--bb-border)" }}
          >
            <div className="space-y-0.5">
              {list.map((file) => {
                const active = file.path === activeFile.path;
                const fileName = file.path.split("/").pop();
                return (
                  <button
                    key={file.path}
                    type="button"
                    onClick={() => setSelectedPath(file.path)}
                    className={`flex w-full cursor-pointer flex-col items-start rounded-md px-2.5 py-2 text-left transition-colors ${
                      active
                        ? "bg-black/8 dark:bg-white/10"
                        : "hover:bg-black/4 dark:hover:bg-white/5"
                    }`}
                  >
                    <span className="w-full truncate font-mono-code text-xs font-medium">
                      {fileName}
                    </span>
                    <span
                      className="font-mono-code text-[10px]"
                      style={{ color: "var(--bb-muted)" }}
                    >
                      {file.group} · {file.lines} lines
                    </span>
                  </button>
                );
              })}
            </div>
          </div>

          {/* Code / Markdown viewer */}
          <div className="flex min-w-0 flex-1 flex-col">
            <div
              className="flex h-10 shrink-0 items-center justify-between border-b px-4 text-xs"
              style={{ borderColor: "var(--bb-border)" }}
            >
              <span className="truncate font-mono-code" style={{ color: "var(--bb-muted)" }}>
                {activeFile.path}
              </span>
              <button
                type="button"
                onClick={handleCopyCode}
                className="flex cursor-pointer items-center gap-1 rounded px-2 py-1 hover:bg-black/6 dark:hover:bg-white/10"
              >
                {copied ? <Check className="h-3.5 w-3.5" /> : <Copy className="h-3.5 w-3.5" />}
                <span>{copied ? "Copied" : "Copy"}</span>
              </button>
            </div>
            <pre className="flex-1 overflow-auto p-4 font-mono-code text-[12px] leading-relaxed">
              <code>{activeFile.content}</code>
            </pre>
          </div>
        </div>
      )}
    </aside>
  );
}
