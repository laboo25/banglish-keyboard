use crate::registry::bangla_engine::RecentWord;
use crate::registry::theme_registry::ThemeRegistry;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// Persisted user state saved under `%APPDATA%\BornoBoard\state.json` on Windows.
/// Keeps theme, size tier, opacity, sound, layout, docking/position, and recent words across restarts.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PersistedState {
    pub theme: String,
    pub size: String,
    pub opacity: f32,
    pub sound_on: bool,
    pub layout: String,
    pub docked: bool,
    pub pos_x: Option<i32>,
    pub pos_y: Option<i32>,
    #[serde(default)]
    pub recent_words: Vec<RecentWord>,
}

impl PersistedState {
    pub fn defaults(themes: &ThemeRegistry) -> Self {
        Self {
            theme: themes.default_theme.clone(),
            size: themes.default_size.clone(),
            opacity: themes.default_opacity,
            sound_on: true,
            layout: "bn-phonetic".to_string(),
            docked: true,
            pos_x: None,
            pos_y: None,
            recent_words: Vec::new(),
        }
    }

    /// Normalize loaded values against valid registry entries so corrupt files never break UI.
    pub fn sanitized(mut self, themes: &ThemeRegistry) -> Self {
        if themes.find(&self.theme).is_none() {
            self.theme = themes.default_theme.clone();
        }
        if themes.find_size(&self.size).is_none() {
            self.size = themes.default_size.clone();
        }
        self.opacity = self.opacity.clamp(0.45, 1.0);
        if !matches!(self.layout.as_str(), "bn-phonetic" | "bn-fixed" | "en-qwerty") {
            self.layout = "bn-phonetic".to_string();
        }
        self
    }

    pub fn load(themes: &ThemeRegistry) -> Self {
        let Some(path) = state_file_path() else {
            return Self::defaults(themes);
        };
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::defaults(themes);
        };
        serde_json::from_str::<PersistedState>(&raw)
            .map(|s| s.sanitized(themes))
            .unwrap_or_else(|_| Self::defaults(themes))
    }

    pub fn save(&self) {
        let Some(path) = state_file_path() else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let Ok(json) = serde_json::to_string_pretty(self) else {
            return;
        };
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(tmp, path);
        }
    }
}

fn state_file_path() -> Option<PathBuf> {
    if let Some(appdata) = std::env::var_os("APPDATA") {
        return Some(PathBuf::from(appdata).join("BornoBoard").join("state.json"));
    }
    if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME") {
        return Some(PathBuf::from(xdg).join("bornoboard").join("state.json"));
    }
    std::env::var_os("HOME").map(|h| {
        PathBuf::from(h)
            .join(".config")
            .join("bornoboard")
            .join("state.json")
    })
}
