use crate::registry::theme_registry::{ThemeRegistry, ThemeToken};
use crate::{BornoTheme, MainWindow, OpacityOption, SizeOption, ThemeOption};
use slint::{Color, ComponentHandle, ModelRc, SharedString, VecModel};

fn to_color(hex: &str) -> Color {
    let (r, g, b, a) = ThemeRegistry::parse_hex_color(hex).unwrap_or((128, 128, 128, 255));
    Color::from_argb_u8(a, r, g, b)
}

/// Pushes all geometry tokens, registry option lists, and initial theme from
/// `keyboard/config/themes.json` into Slint's global `BornoTheme` hub.
pub fn bootstrap_theme_global(app: &MainWindow, reg: &ThemeRegistry) {
    let ui = app.global::<BornoTheme>();
    let t = &reg.tokens;

    ui.set_version(SharedString::from(env!("CARGO_PKG_VERSION")));
    ui.set_surface_opacity(reg.default_opacity);

    // Typography tokens
    ui.set_font_ui(SharedString::from(t.font_ui.as_str()));
    ui.set_font_bn(SharedString::from(t.font_bn.as_str()));
    ui.set_font_size_key(t.font_size_key);
    ui.set_font_size_popup(t.font_size_popup);
    ui.set_font_size_suggestion(t.font_size_suggestion);
    ui.set_font_size_modifier(t.font_size_modifier);
    ui.set_font_size_sm(t.font_size_sm);
    ui.set_font_size_xs(t.font_size_xs);
    ui.set_font_size_hint(t.font_size_hint);

    // Radii & spacing tokens
    ui.set_radius_window(t.radius_window);
    ui.set_radius_key(t.radius_key);
    ui.set_radius_lg(t.radius_lg);
    ui.set_radius_md(t.radius_md);
    ui.set_radius_sm(t.radius_sm);
    ui.set_radius_xs(t.radius_xs);
    ui.set_space_xs(t.space_xs);
    ui.set_space_sm(t.space_sm);
    ui.set_space_md(t.space_md);
    ui.set_key_gap(t.key_gap);

    // Component sizing tokens
    ui.set_toolbar_height(t.toolbar_height);
    ui.set_toolbar_btn_size(t.toolbar_btn_size);
    ui.set_suggestion_height(t.suggestion_height);
    ui.set_suggestion_item_height(t.suggestion_item_height);
    ui.set_window_height_base(t.window_height_base);
    ui.set_window_height_options(t.window_height_with_options);
    ui.set_popup_size(t.popup_size);
    ui.set_icon_sm(t.icon_sm);
    ui.set_icon_md(t.icon_md);
    ui.set_icon_lg(t.icon_lg);

    // Dynamic dropdown/button models for OptionsPanel
    let theme_models: Vec<ThemeOption> = reg
        .all()
        .iter()
        .map(|th| ThemeOption {
            id: SharedString::from(th.id.as_str()),
            label: SharedString::from(th.label.as_str()),
        })
        .collect();
    ui.set_theme_options(ModelRc::new(VecModel::from(theme_models)));

    let size_models: Vec<SizeOption> = reg
        .size_tiers
        .iter()
        .map(|s| SizeOption {
            id: SharedString::from(s.id.as_str()),
            label: SharedString::from(s.label.as_str()),
            width: s.width,
            key_height: s.key_height,
        })
        .collect();
    ui.set_size_options(ModelRc::new(VecModel::from(size_models)));

    let opacity_models: Vec<OpacityOption> = reg
        .opacity_steps
        .iter()
        .map(|o| OpacityOption {
            value: o.value,
            label: SharedString::from(o.label.as_str()),
        })
        .collect();
    ui.set_opacity_options(ModelRc::new(VecModel::from(opacity_models)));

    if let Some(theme) = reg.find(&reg.default_theme) {
        apply_theme_tokens(app, theme);
    }
    apply_size_tier(app, reg, &reg.default_size);
}

pub fn apply_theme_tokens(app: &MainWindow, theme: &ThemeToken) {
    let ui = app.global::<BornoTheme>();
    ui.set_active_theme(SharedString::from(theme.id.as_str()));
    ui.set_surface_bg(to_color(&theme.surface_bg));
    ui.set_key_bg(to_color(&theme.key_bg));
    ui.set_key_pressed_bg(to_color(&theme.key_pressed_bg));
    ui.set_modifier_bg(to_color(&theme.modifier_bg));
    ui.set_accent(to_color(&theme.accent));
    ui.set_accent_ink(to_color(&theme.accent_ink));
    ui.set_ink(to_color(&theme.ink));
    ui.set_muted_ink(to_color(&theme.muted_ink));
    ui.set_border(to_color(&theme.border));
    ui.set_hover_tint(to_color(&theme.hover_tint));
    ui.set_hover_tint_strong(to_color(&theme.hover_tint_strong));
    ui.set_key_shadow(to_color(&theme.key_shadow));
    ui.set_popup_shadow(to_color(&theme.popup_shadow));
    ui.set_window_shadow(to_color(&theme.window_shadow));
}

pub fn window_height_for(reg: &ThemeRegistry, key_height: f32, options_open: bool) -> f32 {
    let t = &reg.tokens;
    let rows_h = 4.0 * key_height + 3.0 * t.key_gap + 2.0;
    let base = t.toolbar_height + t.suggestion_height + rows_h + (t.space_sm * 2.0) + (t.space_xs * 2.0) + 4.0;
    if options_open {
        base + t.options_height + t.space_xs
    } else {
        base
    }
}

pub fn apply_size_tier(app: &MainWindow, reg: &ThemeRegistry, tier_id: &str) {
    let Some(size) = reg.find_size(tier_id) else { return };
    let ui = app.global::<BornoTheme>();
    let base_h = window_height_for(reg, size.key_height, false);
    let opts_h = window_height_for(reg, size.key_height, true);
    ui.set_size_tier(SharedString::from(size.id.as_str()));
    ui.set_window_width(size.width);
    ui.set_key_height(size.key_height);
    ui.set_window_height_base(base_h);
    ui.set_window_height_options(opts_h);

    let height = if app.get_options_open() { opts_h } else { base_h };
    let scale = app.window().scale_factor().max(1.0);
    app.window()
        .set_size(slint::LogicalSize::new(size.width, height).to_physical(scale));
}
