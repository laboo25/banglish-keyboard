use serde::{Deserialize, Serialize};

/// Single-source-of-truth config embedded from `keyboard/config/themes.json`.
const THEMES_CONFIG_JSON: &str = include_str!("../../config/themes.json");

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeToken {
    pub id: String,
    pub label: String,
    pub is_dark: bool,
    pub surface_bg: String,
    pub key_bg: String,
    pub key_pressed_bg: String,
    pub modifier_bg: String,
    pub accent: String,
    pub accent_ink: String,
    pub ink: String,
    pub muted_ink: String,
    pub border: String,
    pub hover_tint: String,
    pub hover_tint_strong: String,
    pub key_shadow: String,
    pub popup_shadow: String,
    pub window_shadow: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SizeTier {
    pub id: String,
    pub label: String,
    pub width: f32,
    pub key_height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpacityStep {
    pub value: f32,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DesignTokens {
    pub font_ui: String,
    pub font_bn: String,
    pub font_mono: String,
    pub radius_window: f32,
    pub radius_key: f32,
    pub radius_lg: f32,
    pub radius_md: f32,
    pub radius_sm: f32,
    pub radius_xs: f32,
    pub space_xs: f32,
    pub space_sm: f32,
    pub space_md: f32,
    pub key_gap: f32,
    pub toolbar_height: f32,
    pub toolbar_btn_size: f32,
    pub suggestion_height: f32,
    pub suggestion_item_height: f32,
    pub options_height: f32,
    pub window_height_base: f32,
    pub window_height_with_options: f32,
    pub popup_size: f32,
    pub icon_sm: f32,
    pub icon_md: f32,
    pub icon_lg: f32,
    pub font_size_key: f32,
    pub font_size_popup: f32,
    pub font_size_suggestion: f32,
    pub font_size_modifier: f32,
    pub font_size_sm: f32,
    pub font_size_xs: f32,
    pub font_size_hint: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemeRegistry {
    pub default_theme: String,
    pub default_size: String,
    pub default_opacity: f32,
    pub opacity_steps: Vec<OpacityStep>,
    pub tokens: DesignTokens,
    pub size_tiers: Vec<SizeTier>,
    pub themes: Vec<ThemeToken>,
}

impl ThemeRegistry {
    pub fn with_defaults() -> Self {
        serde_json::from_str(THEMES_CONFIG_JSON)
            .expect("keyboard/config/themes.json must be valid JSON")
    }

    pub fn all(&self) -> &[ThemeToken] {
        &self.themes
    }

    pub fn find(&self, id: &str) -> Option<&ThemeToken> {
        self.themes.iter().find(|t| t.id == id)
    }

    pub fn find_size(&self, id: &str) -> Option<&SizeTier> {
        self.size_tiers.iter().find(|s| s.id == id)
    }

    pub fn parse_hex_color(hex: &str) -> Option<(u8, u8, u8, u8)> {
        let h = hex.trim_start_matches('#');
        match h.len() {
            6 => {
                let r = u8::from_str_radix(&h[0..2], 16).ok()?;
                let g = u8::from_str_radix(&h[2..4], 16).ok()?;
                let b = u8::from_str_radix(&h[4..6], 16).ok()?;
                Some((r, g, b, 255))
            }
            8 => {
                let r = u8::from_str_radix(&h[0..2], 16).ok()?;
                let g = u8::from_str_radix(&h[2..4], 16).ok()?;
                let b = u8::from_str_radix(&h[4..6], 16).ok()?;
                let a = u8::from_str_radix(&h[6..8], 16).ok()?;
                Some((r, g, b, a))
            }
            _ => None,
        }
    }
}
