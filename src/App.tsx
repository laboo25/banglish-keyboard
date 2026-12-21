import { useEffect, useRef, useState } from "react";
import { Sun, Moon } from "lucide-react";
import { FloatingKeyboard, type KeyboardSize } from "./simulation/components/FloatingKeyboard";
import { TargetEditorWindow } from "./simulation/components/TargetEditorWindow";
import { SourceInspector } from "./simulation/components/SourceInspector";
import type { DockZone } from "./simulation/registry/dockRegistry";
import { KEYBOARD_LAYOUTS, type LayoutId } from "./simulation/registry/layoutRegistry";
import { loadSimulatorState, saveSimulatorState } from "./simulation/registry/stateStore";
import type { KeyboardThemeId } from "./simulation/registry/themeRegistry";
import { APP_VERSION } from "./simulation/registry/version";

const DESKTOP_WALLPAPER = "/src/assets/images/windows_desktop_backdrop_1797686322618.jpg";

export default function App() {
  const desktopRef = useRef<HTMLDivElement | null>(null);
  const editorRef = useRef<HTMLTextAreaElement | null>(null);
  const initialState = useRef(loadSimulatorState()).current;
  const [darkDesktop, setDarkDesktop] = useState(initialState.darkDesktop);

  const [typedText, setTypedText] = useState(
    "আমি বাংলায় লিখছি। বর্ণবোর্ড Windows-এ টাচ ও মাউস দিয়ে ব্যবহার করা যায়।"
  );
  const [kbVisible, setKbVisible] = useState(true);
  const [layout, setLayout] = useState<LayoutId>(initialState.layout);
  const [savedLayout, setSavedLayout] = useState<"bn-phonetic" | "bn-fixed" | "en-qwerty">(
    initialState.layout
  );
  const [themeId, setThemeId] = useState<KeyboardThemeId>(initialState.themeId);
  const [size, setSize] = useState<KeyboardSize>(initialState.size);
  const [opacity, setOpacity] = useState(initialState.opacity);
  const [soundOn, setSoundOn] = useState(initialState.soundOn);
  const [liveTyping, setLiveTyping] = useState(initialState.liveTyping);
  const [docked, setDocked] = useState(initialState.docked);
  const [dockZone, setDockZone] = useState<DockZone>(initialState.dockZone);
  const [pos, setPos] = useState(initialState.pos);
  const [lastEvent, setLastEvent] = useState("Ready");

  const [inspectorOpen, setInspectorOpen] = useState(false);
  const [inspectorTab, setInspectorTab] = useState<"source" | "docs" | "release">("source");

  useEffect(() => {
    if (layout === "bn-phonetic" || layout === "bn-fixed" || layout === "en-qwerty") {
      setSavedLayout(layout);
    }
  }, [layout]);

  useEffect(() => {
    saveSimulatorState({
      themeId,
      size,
      opacity,
      soundOn,
      liveTyping,
      layout: savedLayout,
      docked,
      dockZone,
      pos,
      darkDesktop,
    });
  }, [themeId, size, opacity, soundOn, liveTyping, savedLayout, docked, dockZone, pos, darkDesktop]);

  useEffect(() => {
    document.documentElement.classList.toggle("dark", darkDesktop);
  }, [darkDesktop]);

  const openInspector = (tab: "source" | "docs" | "release") => {
    setInspectorTab(tab);
    setInspectorOpen(true);
  };

  const applyEditAtCaret = (backspaces: number, insert: string) => {
    const el = editorRef.current;
    setTypedText((prev) => {
      if (!el) {
        const base = backspaces > 0 ? Array.from(prev).slice(0, -backspaces).join("") : prev;
        return base + insert;
      }
      const start = el.selectionStart ?? prev.length;
      const end = el.selectionEnd ?? start;
      const before = prev.slice(0, start);
      const after = prev.slice(end);
      const trimmedBefore =
        backspaces > 0 && start === end ? Array.from(before).slice(0, -backspaces).join("") : before;
      const next = trimmedBefore + insert + after;
      const nextPos = trimmedBefore.length + insert.length;
      window.requestAnimationFrame(() => {
        el.focus();
        el.setSelectionRange(nextPos, nextPos);
      });
      return next;
    });
  };

  const graphemeBounds = (text: string): number[] => {
    const bounds: number[] = [0];
    if (typeof Intl !== "undefined" && "Segmenter" in Intl) {
      const seg = new Intl.Segmenter(undefined, { granularity: "grapheme" });
      for (const part of seg.segment(text)) {
        bounds.push(part.index + part.segment.length);
      }
    } else {
      let idx = 0;
      for (const ch of Array.from(text)) {
        idx += ch.length;
        bounds.push(idx);
      }
    }
    return bounds;
  };

  const backspaceGrapheme = () => {
    const el = editorRef.current;
    setTypedText((prev) => {
      if (!el) {
        const bounds = graphemeBounds(prev);
        return bounds.length > 1 ? prev.slice(0, bounds[bounds.length - 2]) : prev;
      }
      const start = el.selectionStart ?? prev.length;
      const end = el.selectionEnd ?? start;
      if (start !== end) {
        const next = prev.slice(0, start) + prev.slice(end);
        window.requestAnimationFrame(() => {
          el.focus();
          el.setSelectionRange(start, start);
        });
        return next;
      }
      const bounds = graphemeBounds(prev);
      const cut = [...bounds].reverse().find((b) => b < start) ?? 0;
      const next = prev.slice(0, cut) + prev.slice(end);
      window.requestAnimationFrame(() => {
        el.focus();
        el.setSelectionRange(cut, cut);
      });
      return next;
    });
  };

  const moveCaret = (direction: "left" | "right") => {
    const el = editorRef.current;
    if (!el) return;
    const text = el.value;
    const posNow = el.selectionStart ?? text.length;
    const bounds = graphemeBounds(text);
    const nextPos =
      direction === "left"
        ? ([...bounds].reverse().find((b) => b < posNow) ?? 0)
        : (bounds.find((b) => b > posNow) ?? text.length);
    el.focus();
    el.setSelectionRange(nextPos, nextPos);
  };

  const activeLayoutLabel =
    layout === "emoji" ? "ইমোজি" : KEYBOARD_LAYOUTS[layout].shortLabel;

  const nowTime = new Date().toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });

  return (
    <div className="flex h-screen flex-col overflow-hidden bg-[var(--bb-canvas)] text-[var(--bb-ink)]">
      {/* Strict 3-zone Top Bar Contract */}
      <header
        className="flex h-14 shrink-0 items-center justify-between gap-8 border-b px-6"
        style={{
          background: "var(--bb-panel-solid)",
          borderColor: "var(--bb-border)",
        }}
      >
        <a
          href="#desktop"
          className="flex items-center gap-2 text-lg font-bold tracking-tight whitespace-nowrap shrink-0"
          onClick={(e) => {
            e.preventDefault();
            setInspectorOpen(false);
          }}
        >
          <img
            src="/bornoboard-icon.png"
            alt="BornoBoard icon"
            className="h-7 w-7 shrink-0"
            referrerPolicy="no-referrer"
          />
          <span>{APP_VERSION.name}</span>
        </a>

        <nav className="hidden items-center gap-6 text-sm font-medium md:flex">
          <button
            type="button"
            onClick={() => {
              setInspectorOpen(false);
              setKbVisible(true);
            }}
            className="cursor-pointer whitespace-nowrap shrink-0 opacity-80 transition-opacity hover:opacity-100 hover:underline underline-offset-4"
          >
            Simulator
          </button>
          <button
            type="button"
            onClick={() => openInspector("source")}
            className="cursor-pointer whitespace-nowrap shrink-0 opacity-80 transition-opacity hover:opacity-100 hover:underline underline-offset-4"
          >
            Rust Code
          </button>
          <button
            type="button"
            onClick={() => openInspector("docs")}
            className="cursor-pointer whitespace-nowrap shrink-0 opacity-80 transition-opacity hover:opacity-100 hover:underline underline-offset-4"
          >
            Docs
          </button>
          <button
            type="button"
            onClick={() => openInspector("release")}
            className="cursor-pointer whitespace-nowrap shrink-0 opacity-80 transition-opacity hover:opacity-100 hover:underline underline-offset-4"
          >
            {APP_VERSION.channel.charAt(0).toUpperCase() + APP_VERSION.channel.slice(1)} v{APP_VERSION.version}
          </button>
        </nav>

        <div className="flex shrink-0 items-center gap-3">
          <button
            type="button"
            onClick={() => openInspector("source")}
            className="cursor-pointer rounded-lg px-4 py-2 text-xs font-semibold text-white whitespace-nowrap shrink-0 transition-opacity hover:opacity-90"
            style={{ background: "var(--bb-accent)" }}
          >
            Inspect keyboard/
          </button>
        </div>
      </header>

      {/* Main Simulated Windows 11 Desktop Stage */}
      <main
        id="desktop"
        ref={desktopRef}
        className="relative flex flex-1 flex-col overflow-hidden p-4 pb-16 sm:p-6 sm:pb-20"
      >
        {/* Minimalist calm desktop wallpaper */}
        <img
          src={DESKTOP_WALLPAPER}
          alt="Calm desktop backdrop"
          referrerPolicy="no-referrer"
          className={`pointer-events-none absolute inset-0 h-full w-full object-cover transition-all duration-300 ${
            darkDesktop ? "brightness-[0.38] contrast-110" : "brightness-100"
          }`}
        />

        {/* Quiet workspace metadata bar (unboxed) */}
        <div
          className="relative z-10 mb-3 flex flex-wrap items-center justify-between gap-2 text-xs font-medium"
          style={{ color: darkDesktop ? "rgba(238,242,246,0.82)" : "rgba(21,32,43,0.78)" }}
        >
          <div className="flex items-center gap-2 whitespace-nowrap">
            <span>Windows Desktop Simulation</span>
            <span aria-hidden="true">·</span>
            <span>Main app: Rust + Slint in keyboard/</span>
            <span aria-hidden="true">·</span>
            <span className="font-mono-code">v{APP_VERSION.version}</span>
          </div>

          <div className="flex items-center gap-3">
            <button
              type="button"
              onClick={() => setDarkDesktop((d) => !d)}
              className="flex cursor-pointer items-center gap-1.5 rounded-md px-2 py-1 hover:bg-black/8 dark:hover:bg-white/10"
              aria-label="Toggle desktop light or dark mode"
            >
              {darkDesktop ? <Sun className="h-3.5 w-3.5" /> : <Moon className="h-3.5 w-3.5" />}
              <span>{darkDesktop ? "Light Desk" : "Dark Desk"}</span>
            </button>
          </div>
        </div>

        {/* Simulated Target Windows Notepad Window */}
        <div className="relative z-10 flex min-h-0 flex-1 items-start pt-1">
          <TargetEditorWindow
            text={typedText}
            onChange={setTypedText}
            lastEvent={lastEvent}
            activeLayoutLabel={activeLayoutLabel}
            editorRef={editorRef}
          />
        </div>

        {/* Headless Movable Floating Keyboard */}
        <FloatingKeyboard
          visible={kbVisible}
          layout={layout}
          onLayoutChange={setLayout}
          themeId={themeId}
          onThemeChange={setThemeId}
          size={size}
          onSizeChange={setSize}
          opacity={opacity}
          onOpacityChange={setOpacity}
          soundOn={soundOn}
          onSoundChange={setSoundOn}
          liveTyping={liveTyping}
          onLiveTypingChange={setLiveTyping}
          docked={docked}
          onDockedChange={setDocked}
          dockZone={dockZone}
          onDockZoneChange={setDockZone}
          pos={pos}
          onPosChange={setPos}
          containerRef={desktopRef}
          onInsertText={(chunk) => applyEditAtCaret(0, chunk)}
          onReplaceText={(backspaces, insert) => applyEditAtCaret(backspaces, insert)}
          onBackspace={backspaceGrapheme}
          onCursorMove={moveCaret}
          onHide={() => setKbVisible(false)}
          onLastEvent={setLastEvent}
        />

        {/* Simulated Windows 11 Taskbar with System Tray Keyboard Toggle */}
        <footer className="desktop-taskbar absolute inset-x-0 bottom-0 z-40 flex h-12 items-center justify-between px-4 text-xs">
          <div className="flex items-center gap-2 font-mono-code opacity-75">
            <span>{APP_VERSION.banglaName}</span>
            <span aria-hidden="true">·</span>
            <span>{APP_VERSION.releaseArtifact}</span>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              type="button"
              onClick={() => setKbVisible((v) => !v)}
              className={`flex h-9 cursor-pointer items-center gap-2 rounded-lg px-3.5 font-medium whitespace-nowrap transition-colors ${
                kbVisible
                  ? "bg-black/10 dark:bg-white/14"
                  : "hover:bg-black/6 dark:hover:bg-white/8"
              }`}
              title="Toggle floating Bangla keyboard (Win+Shift+B on Windows)"
            >
              <img
                src="/bornoboard-icon.png"
                alt=""
                className="h-5 w-5 shrink-0"
                referrerPolicy="no-referrer"
              />
              <span>{kbVisible ? "Hide Keyboard" : "Show Keyboard"}</span>
            </button>
          </div>

          <div className="hidden items-center gap-2 font-mono-code opacity-75 sm:flex">
            <span>{activeLayoutLabel}</span>
            <span aria-hidden="true">·</span>
            <span>{nowTime}</span>
          </div>
        </footer>
      </main>

      {/* Collapsible Rust + Slint Source & Docs Inspector */}
      <SourceInspector
        open={inspectorOpen}
        initialTab={inspectorTab}
        onClose={() => setInspectorOpen(false)}
      />
    </div>
  );
}
