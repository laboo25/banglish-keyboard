/// Multi-monitor DPI-aware magnetic edge docking & corner snapping geometry.
/// Uses pure integer work-area math (unit-tested on all platforms) backed by
/// Win32 `MonitorFromWindow` / `MonitorFromPoint` / `GetMonitorInfoW` on Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockZone {
    Bottom,
    BottomLeft,
    BottomRight,
    TopLeft,
    TopRight,
    Free,
}

impl DockZone {
    pub fn from_id(id: &str) -> Self {
        match id {
            "bottom" => Self::Bottom,
            "bottom-left" => Self::BottomLeft,
            "bottom-right" => Self::BottomRight,
            "top-left" => Self::TopLeft,
            "top-right" => Self::TopRight,
            _ => Self::Free,
        }
    }

    pub fn as_id(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::BottomLeft => "bottom-left",
            Self::BottomRight => "bottom-right",
            Self::TopLeft => "top-left",
            Self::TopRight => "top-right",
            Self::Free => "free",
        }
    }

    pub fn is_docked(self) -> bool {
        self != Self::Free
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl WorkRect {
    pub fn width(self) -> i32 {
        (self.right - self.left).max(0)
    }

    pub fn height(self) -> i32 {
        (self.bottom - self.top).max(0)
    }
}

pub fn clamp_to_rect(work: WorkRect, x: i32, y: i32, win_w: i32, win_h: i32) -> (i32, i32) {
    let max_x = (work.right - win_w).max(work.left);
    let max_y = (work.bottom - win_h).max(work.top);
    (x.clamp(work.left, max_x), y.clamp(work.top, max_y))
}

pub fn dock_position(
    work: WorkRect,
    win_w: i32,
    win_h: i32,
    zone: DockZone,
    margin: i32,
) -> (i32, i32) {
    let center_x = work.left + (work.width() - win_w) / 2;
    let left_x = work.left + margin;
    let right_x = work.right - win_w - margin;
    let top_y = work.top + margin;
    let bottom_y = work.bottom - win_h - margin;

    let (raw_x, raw_y) = match zone {
        DockZone::Bottom | DockZone::Free => (center_x, bottom_y),
        DockZone::BottomLeft => (left_x, bottom_y),
        DockZone::BottomRight => (right_x, bottom_y),
        DockZone::TopLeft => (left_x, top_y),
        DockZone::TopRight => (right_x, top_y),
    };
    clamp_to_rect(work, raw_x, raw_y, win_w, win_h)
}

/// Applies magnetic edge & bottom-center snapping relative to a single monitor's work area.
/// Returns `(snapped_x, snapped_y, matched_zone)`.
pub fn snap_drag_position(
    work: WorkRect,
    x: i32,
    y: i32,
    win_w: i32,
    win_h: i32,
    margin: i32,
    threshold: i32,
) -> (i32, i32, Option<DockZone>) {
    let left_x = (work.left + margin).min((work.right - win_w).max(work.left));
    let right_x = (work.right - win_w - margin).max(work.left);
    let center_x = work.left + (work.width() - win_w) / 2;
    let top_y = (work.top + margin).min((work.bottom - win_h).max(work.top));
    let bottom_y = (work.bottom - win_h - margin).max(work.top);

    let mut sx = x;
    let mut sy = y;
    let mut x_edge = None;
    let mut y_edge = None;

    if (x - left_x).abs() <= threshold {
        sx = left_x;
        x_edge = Some("left");
    } else if (x - right_x).abs() <= threshold {
        sx = right_x;
        x_edge = Some("right");
    } else if (x - center_x).abs() <= threshold {
        sx = center_x;
        x_edge = Some("center");
    }

    if (y - bottom_y).abs() <= threshold {
        sy = bottom_y;
        y_edge = Some("bottom");
    } else if (y - top_y).abs() <= threshold {
        sy = top_y;
        y_edge = Some("top");
    }

    let matched = match (x_edge, y_edge) {
        (Some("center"), Some("bottom")) => Some(DockZone::Bottom),
        (Some("left"), Some("bottom")) => Some(DockZone::BottomLeft),
        (Some("right"), Some("bottom")) => Some(DockZone::BottomRight),
        (Some("left"), Some("top")) => Some(DockZone::TopLeft),
        (Some("right"), Some("top")) => Some(DockZone::TopRight),
        _ => None,
    };

    // Only clamp vertical bounds tightly when snapping so users can freely drag across monitors.
    let (final_x, final_y) = if matched.is_some() {
        clamp_to_rect(work, sx, sy, win_w, win_h)
    } else {
        (sx, sy)
    };
    (final_x, final_y, matched)
}

#[cfg(windows)]
pub mod win32 {
    use super::WorkRect;
    use std::mem::size_of;
    use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, HMONITOR, MONITORINFO,
        MONITOR_DEFAULTTONEAREST,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};

    fn fallback_primary() -> WorkRect {
        let w = unsafe { GetSystemMetrics(SM_CXSCREEN) };
        let h = unsafe { GetSystemMetrics(SM_CYSCREEN) };
        WorkRect {
            left: 0,
            top: 0,
            right: w.max(800),
            bottom: (h - 48).max(600),
        }
    }

    fn read_monitor_work(hmon: HMONITOR) -> WorkRect {
        if hmon.is_null() {
            return fallback_primary();
        }
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            rcMonitor: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            rcWork: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            dwFlags: 0,
        };
        if unsafe { GetMonitorInfoW(hmon, &mut info) } != 0 {
            WorkRect {
                left: info.rcWork.left,
                top: info.rcWork.top,
                right: info.rcWork.right,
                bottom: info.rcWork.bottom,
            }
        } else {
            fallback_primary()
        }
    }

    /// Returns the taskbar-aware work area of the monitor hosting `hwnd`.
    pub fn work_area_for_window(hwnd: HWND) -> WorkRect {
        let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
        read_monitor_work(hmon)
    }

    /// Returns the taskbar-aware work area of the monitor nearest `(x, y)` (cross-display safe).
    pub fn work_area_for_point(x: i32, y: i32) -> WorkRect {
        let pt = POINT { x, y };
        let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
        read_monitor_work(hmon)
    }

    /// Converts logical px to physical px using the active display's scale factor.
    pub fn scaled_px(logical_px: i32, scale_factor: f32) -> i32 {
        (logical_px as f32 * scale_factor.max(1.0)).round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn docks_across_primary_and_secondary_negative_origin_monitors() {
        let primary = WorkRect { left: 0, top: 0, right: 1920, bottom: 1032 };
        assert_eq!(dock_position(primary, 680, 300, DockZone::Bottom, 12), (620, 720));
        assert_eq!(dock_position(primary, 680, 300, DockZone::BottomLeft, 12), (12, 720));
        assert_eq!(dock_position(primary, 680, 300, DockZone::BottomRight, 12), (1228, 720));
        assert_eq!(dock_position(primary, 680, 300, DockZone::TopLeft, 12), (12, 12));
        assert_eq!(dock_position(primary, 680, 300, DockZone::TopRight, 12), (1228, 12));

        // Secondary 4K monitor positioned to the left of primary (negative X coordinates)
        let left_4k = WorkRect { left: -3840, top: 0, right: 0, bottom: 2112 };
        assert_eq!(dock_position(left_4k, 1020, 450, DockZone::BottomRight, 18), (-1038, 1644));
        assert_eq!(dock_position(left_4k, 1020, 450, DockZone::TopLeft, 18), (-3822, 18));
    }

    #[test]
    fn snaps_magnetically_within_threshold() {
        let work = WorkRect { left: 0, top: 0, right: 1920, bottom: 1032 };
        let (x, y, zone) = snap_drag_position(work, 26, 708, 680, 300, 12, 24);
        assert_eq!((x, y, zone), (12, 720, Some(DockZone::BottomLeft)));

        let (cx, cy, czone) = snap_drag_position(work, 635, 730, 680, 300, 12, 24);
        assert_eq!((cx, cy, czone), (620, 720, Some(DockZone::Bottom)));

        // Mid-screen drag stays free and unclaimed so cross-monitor drags never get stuck
        let (fx, fy, fzone) = snap_drag_position(work, 400, 300, 680, 300, 12, 24);
        assert_eq!((fx, fy, fzone), (400, 300, None));
    }
}
