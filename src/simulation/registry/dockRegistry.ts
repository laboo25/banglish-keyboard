export type DockZone =
  | "bottom"
  | "bottom-left"
  | "bottom-right"
  | "top-left"
  | "top-right"
  | "free";

export interface DockPreset {
  id: Exclude<DockZone, "free">;
  label: string;
}

export const DOCK_PRESETS: readonly DockPreset[] = [
  { id: "bottom-left", label: "Left" },
  { id: "bottom", label: "Center" },
  { id: "bottom-right", label: "Right" },
  { id: "top-left", label: "Top-L" },
  { id: "top-right", label: "Top-R" },
];

export function isValidDockZone(value: unknown): value is DockZone {
  return (
    value === "bottom" ||
    value === "bottom-left" ||
    value === "bottom-right" ||
    value === "top-left" ||
    value === "top-right" ||
    value === "free"
  );
}

/**
 * Mirrors `keyboard/src/platform/windows_dock.rs` so browser simulation snaps
 * and docks identically to the native Windows floating keyboard.
 */
export function computeDockStyle(
  zone: DockZone,
  pos: { x: number; y: number }
): React.CSSProperties {
  switch (zone) {
    case "bottom":
      return { left: "50%", bottom: "56px", transform: "translateX(-50%)" };
    case "bottom-left":
      return { left: "12px", bottom: "56px" };
    case "bottom-right":
      return { right: "12px", bottom: "56px" };
    case "top-left":
      return { left: "12px", top: "44px" };
    case "top-right":
      return { right: "12px", top: "44px" };
    case "free":
    default:
      return { left: `${pos.x}px`, top: `${pos.y}px` };
  }
}

export function snapDragPosition(
  boundsW: number,
  boundsH: number,
  winW: number,
  winH: number,
  rawX: number,
  rawY: number,
  threshold = 22
): { x: number; y: number; matched: DockZone | null } {
  const marginX = 12;
  const topY = 44;
  const bottomY = Math.max(topY, boundsH - winH - 56);
  const leftX = marginX;
  const rightX = Math.max(marginX, boundsW - winW - marginX);
  const centerX = Math.max(marginX, Math.round((boundsW - winW) / 2));

  let x = Math.max(8, Math.min(boundsW - winW - 8, rawX));
  let y = Math.max(8, Math.min(boundsH - winH - 54, rawY));
  let xEdge: "left" | "center" | "right" | null = null;
  let yEdge: "top" | "bottom" | null = null;

  if (Math.abs(x - leftX) <= threshold) {
    x = leftX;
    xEdge = "left";
  } else if (Math.abs(x - rightX) <= threshold) {
    x = rightX;
    xEdge = "right";
  } else if (Math.abs(x - centerX) <= threshold) {
    x = centerX;
    xEdge = "center";
  }

  if (Math.abs(y - bottomY) <= threshold) {
    y = bottomY;
    yEdge = "bottom";
  } else if (Math.abs(y - topY) <= threshold) {
    y = topY;
    yEdge = "top";
  }

  let matched: DockZone | null = null;
  if (xEdge === "center" && yEdge === "bottom") matched = "bottom";
  else if (xEdge === "left" && yEdge === "bottom") matched = "bottom-left";
  else if (xEdge === "right" && yEdge === "bottom") matched = "bottom-right";
  else if (xEdge === "left" && yEdge === "top") matched = "top-left";
  else if (xEdge === "right" && yEdge === "top") matched = "top-right";

  return { x: Math.round(x), y: Math.round(y), matched };
}
