#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod platform;
mod registry;
mod theme_sync;

use platform::{create_platform_bridge, ControlKey};
use registry::AppRegistry;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;

slint::include_modules!();

fn main() -> Result<(), slint::PlatformError> {
    let app = MainWindow::new()?;
    let registry = Rc::new(RefCell::new(AppRegistry::bootstrap()));
    let bridge = Rc::new(create_platform_bridge());
    let sound_enabled = Rc::new(RefCell::new(true));
    let plain_word = Rc::new(RefCell::new(String::new()));

    // Restore persisted theme, size tier, opacity, sound, layout, docking, and recent words.
    let (saved_opacity, saved_docked, saved_pos) = {
        let reg = registry.borrow();
        theme_sync::bootstrap_theme_global(&app, &reg.themes);
        if let Some(theme) = reg.themes.find(&reg.state.theme) {
            theme_sync::apply_theme_tokens(&app, theme);
        }
        theme_sync::apply_size_tier(&app, &reg.themes, &reg.state.size);
        app.global::<BornoTheme>().set_surface_opacity(reg.state.opacity);
        app.set_sound_on(reg.state.sound_on);
        app.set_docked(reg.state.docked);
        app.set_active_layout(SharedString::from(reg.state.layout.as_str()));
        app.set_previous_layout(SharedString::from(reg.state.layout.as_str()));
        *sound_enabled.borrow_mut() = reg.state.sound_on;
        refresh_suggestions(&app, &reg);
        let pos = match (reg.state.pos_x, reg.state.pos_y) {
            (Some(x), Some(y)) => Some((x, y)),
            _ => None,
        };
        (reg.state.opacity, reg.state.docked, pos)
    };

    // Show window first so the real Win32 HWND exists before applying DPI size, styles, and position.
    app.show()?;
    {
        let reg = registry.borrow();
        theme_sync::apply_size_tier(&app, &reg.themes, &reg.state.size);
    }
    {
        bridge.configure_floating_window("BornoBoard");
        bridge.set_window_opacity(saved_opacity);
        if saved_docked {
            bridge.dock_to_bottom();
        } else if let Some((x, y)) = saved_pos {
            bridge.set_window_position(x, y);
        } else {
            bridge.dock_to_bottom();
        }
        bridge.remember_foreground_target();
    }

    // Track the active target Windows app and re-assert NOACTIVATE + drag safety.
    let guard_timer = slint::Timer::default();
    {
        let bridge = Rc::clone(&bridge);
        guard_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(200),
            move || {
                bridge.configure_floating_window("BornoBoard");
                bridge.remember_foreground_target();
            },
        );
    }

    // Capture-safe native dragging (GetCursorPos + SetWindowPos) + position persistence
    {
        let bridge = Rc::clone(&bridge);
        app.on_drag_started(move || bridge.begin_window_drag());
    }
    {
        let bridge = Rc::clone(&bridge);
        app.on_drag_moved(move || bridge.update_window_drag());
    }
    {
        let bridge = Rc::clone(&bridge);
        let registry = Rc::clone(&registry);
        app.on_drag_ended(move || {
            bridge.end_window_drag();
            let mut reg = registry.borrow_mut();
            reg.state.docked = false;
            if let Some((x, y)) = bridge.get_window_position() {
                reg.state.pos_x = Some(x);
                reg.state.pos_y = Some(y);
            }
            reg.persist_state();
        });
    }

    {
        let bridge = Rc::clone(&bridge);
        let registry = Rc::clone(&registry);
        app.on_dock_toggled(move |docked| {
            if docked {
                bridge.dock_to_bottom();
            }
            let mut reg = registry.borrow_mut();
            reg.state.docked = docked;
            if !docked {
                if let Some((x, y)) = bridge.get_window_position() {
                    reg.state.pos_x = Some(x);
                    reg.state.pos_y = Some(y);
                }
            }
            reg.persist_state();
        });
    }

    {
        let sound_enabled = Rc::clone(&sound_enabled);
        let registry = Rc::clone(&registry);
        app.on_sound_toggled(move |enabled| {
            *sound_enabled.borrow_mut() = enabled;
            let mut reg = registry.borrow_mut();
            reg.state.sound_on = enabled;
            reg.persist_state();
        });
    }

    {
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_options_toggled(move |open| {
            let reg = registry.borrow();
            if let Some(win) = app_weak.upgrade() {
                let tier_id = win.global::<BornoTheme>().get_size_tier();
                let (width, key_h) = reg
                    .themes
                    .find_size(&tier_id)
                    .map(|s| (s.width, s.key_height))
                    .unwrap_or((
                        win.global::<BornoTheme>().get_window_width(),
                        win.global::<BornoTheme>().get_key_height(),
                    ));
                let height = theme_sync::window_height_for(&reg.themes, key_h, open);
                let scale = win.window().scale_factor().max(1.0);
                win.window()
                    .set_size(slint::LogicalSize::new(width, height).to_physical(scale));
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_theme_selected(move |theme_id| {
            let mut reg = registry.borrow_mut();
            if let (Some(win), Some(theme)) = (app_weak.upgrade(), reg.themes.find(&theme_id).cloned()) {
                theme_sync::apply_theme_tokens(&win, &theme);
                reg.state.theme = theme.id;
                reg.persist_state();
            }
        });
    }

    {
        let bridge = Rc::clone(&bridge);
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_opacity_changed(move |value| {
            if let Some(win) = app_weak.upgrade() {
                win.global::<BornoTheme>().set_surface_opacity(value);
            }
            bridge.set_window_opacity(value);
            let mut reg = registry.borrow_mut();
            reg.state.opacity = value.clamp(0.45, 1.0);
            reg.persist_state();
        });
    }

    {
        let registry = Rc::clone(&registry);
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        app.on_size_changed(move |tier| {
            let mut reg = registry.borrow_mut();
            if let Some(win) = app_weak.upgrade() {
                if reg.themes.find_size(&tier).is_some() {
                    theme_sync::apply_size_tier(&win, &reg.themes, &tier);
                    if win.get_docked() {
                        bridge.dock_to_bottom();
                    } else if let Some((x, y)) = bridge.get_window_position() {
                        bridge.set_window_position(x, y);
                    }
                    reg.state.size = tier.to_string();
                    reg.persist_state();
                }
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        let plain_word = Rc::clone(&plain_word);
        app.on_layout_changed(move |next| {
            let mut reg = registry.borrow_mut();
            reg.engine.finalize_live();
            let word = std::mem::take(&mut *plain_word.borrow_mut());
            reg.engine.record_word(&word);
            if matches!(next.as_str(), "bn-phonetic" | "bn-fixed" | "en-qwerty") {
                reg.state.layout = next.to_string();
            }
            reg.persist_state();
            if let Some(win) = app_weak.upgrade() {
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions(&win, &reg);
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        let plain_word = Rc::clone(&plain_word);
        app.on_key_pressed(move |text| {
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            let layout = win.get_active_layout();
            if layout == "bn-phonetic" && text.chars().all(|c| c.is_ascii_alphabetic()) {
                plain_word.borrow_mut().clear();
                let (backspaces, insert) = reg.engine.push_latin_live(&text);
                bridge.replace_text(backspaces, &insert);
                win.set_composing_text(SharedString::from(reg.engine.preview()));
                win.set_composing_raw(SharedString::from(reg.engine.raw_buffer()));
                refresh_suggestions(&win, &reg);
            } else {
                reg.engine.finalize_live();
                if text.chars().all(|c| c.is_alphanumeric() || ('\u{0980}'..='\u{09FF}').contains(&c)) {
                    plain_word.borrow_mut().push_str(&text);
                } else {
                    let word = std::mem::take(&mut *plain_word.borrow_mut());
                    reg.engine.record_word(&word);
                }
                bridge.send_text(&text);
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions(&win, &reg);
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        let plain_word = Rc::clone(&plain_word);
        app.on_suggestion_picked(move |word| {
            let mut reg = registry.borrow_mut();
            plain_word.borrow_mut().clear();
            let (backspaces, insert) = reg.engine.pick_live(&word);
            reg.persist_state();
            bridge.replace_text(backspaces, &insert);
            if let Some(win) = app_weak.upgrade() {
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions(&win, &reg);
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        let plain_word = Rc::clone(&plain_word);
        app.on_control_pressed(move |action| {
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            match action.as_str() {
                "space" => {
                    let committed = reg.engine.finalize_live();
                    if committed.is_empty() {
                        let word = std::mem::take(&mut *plain_word.borrow_mut());
                        reg.engine.record_word(&word);
                    }
                    bridge.send_control_key(ControlKey::Space);
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "backspace" => {
                    if let Some((backspaces, insert)) = reg.engine.pop_live() {
                        bridge.replace_text(backspaces, &insert);
                    } else {
                        plain_word.borrow_mut().pop();
                        bridge.send_control_key(ControlKey::Backspace);
                    }
                    win.set_composing_text(SharedString::from(reg.engine.preview()));
                    win.set_composing_raw(SharedString::from(reg.engine.raw_buffer()));
                }
                "enter" => {
                    let committed = reg.engine.finalize_live();
                    if committed.is_empty() {
                        let word = std::mem::take(&mut *plain_word.borrow_mut());
                        reg.engine.record_word(&word);
                    }
                    bridge.send_control_key(ControlKey::Enter);
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "close" => {
                    reg.engine.finalize_live();
                    reg.persist_state();
                    let _ = slint::quit_event_loop();
                }
                _ => {}
            }
            refresh_suggestions(&win, &reg);
        });
    }

    app.run()
}

fn refresh_suggestions(app: &MainWindow, reg: &AppRegistry) {
    let items: Vec<SharedString> = reg
        .engine
        .suggestions()
        .into_iter()
        .map(SharedString::from)
        .collect();
    app.set_suggestions(ModelRc::new(VecModel::from(items)));
}
