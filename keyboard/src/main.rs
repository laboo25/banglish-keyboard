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

    {
        let reg = registry.borrow();
        theme_sync::bootstrap_theme_global(&app, &reg.themes);
        refresh_suggestions(&app, &reg);
    }

    app.set_active_layout(SharedString::from("bn-phonetic"));

    // Show window first so the real Win32 HWND exists before applying styles and docking.
    app.show()?;
    {
        let reg = registry.borrow();
        bridge.configure_floating_window("BornoBoard");
        bridge.set_window_opacity(reg.themes.default_opacity);
        bridge.dock_to_bottom();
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

    // Capture-safe native dragging (GetCursorPos + SetWindowPos)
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
        app.on_drag_ended(move || bridge.end_window_drag());
    }

    {
        let bridge = Rc::clone(&bridge);
        app.on_dock_toggled(move |docked| {
            if docked {
                bridge.dock_to_bottom();
            }
        });
    }

    {
        let sound_enabled = Rc::clone(&sound_enabled);
        app.on_sound_toggled(move |enabled| {
            *sound_enabled.borrow_mut() = enabled;
        });
    }

    {
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_options_toggled(move |open| {
            let reg = registry.borrow();
            if let Some(win) = app_weak.upgrade() {
                let tier_id = win.global::<BornoTheme>().get_size_tier();
                let width = reg
                    .themes
                    .find_size(&tier_id)
                    .map(|s| s.width)
                    .unwrap_or(win.global::<BornoTheme>().get_window_width());
                let height = if open {
                    reg.themes.tokens.window_height_with_options
                } else {
                    reg.themes.tokens.window_height_base
                };
                win.window().set_size(slint::LogicalSize::new(width, height));
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_theme_selected(move |theme_id| {
            let reg = registry.borrow();
            if let (Some(win), Some(theme)) = (app_weak.upgrade(), reg.themes.find(&theme_id)) {
                theme_sync::apply_theme_tokens(&win, theme);
            }
        });
    }

    {
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        app.on_opacity_changed(move |value| {
            if let Some(win) = app_weak.upgrade() {
                win.global::<BornoTheme>().set_surface_opacity(value);
            }
            bridge.set_window_opacity(value);
        });
    }

    {
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_size_changed(move |tier| {
            let reg = registry.borrow();
            if let Some(win) = app_weak.upgrade() {
                theme_sync::apply_size_tier(&win, &reg.themes, &tier);
            }
        });
    }

    {
        let registry = Rc::clone(&registry);
        let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak();
        app.on_layout_changed(move |_next| {
            let mut reg = registry.borrow_mut();
            let pending = reg.engine.commit();
            if !pending.is_empty() {
                bridge.send_text(&pending);
            }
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
        app.on_key_pressed(move |text| {
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            let layout = win.get_active_layout();
            if layout == "bn-phonetic" && text.chars().all(|c| c.is_ascii_alphabetic()) {
                reg.engine.push_latin(&text);
                win.set_composing_text(SharedString::from(reg.engine.preview()));
                win.set_composing_raw(SharedString::from(reg.engine.raw_buffer()));
                refresh_suggestions(&win, &reg);
            } else {
                let pending = reg.engine.commit();
                if !pending.is_empty() {
                    bridge.send_text(&pending);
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
        app.on_suggestion_picked(move |word| {
            let mut reg = registry.borrow_mut();
            reg.engine.clear();
            bridge.send_text(&format!("{word} "));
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
        app.on_control_pressed(move |action| {
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            match action.as_str() {
                "space" => {
                    let pending = reg.engine.commit();
                    if !pending.is_empty() {
                        bridge.send_text(&format!("{pending} "));
                    } else {
                        bridge.send_control_key(ControlKey::Space);
                    }
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "backspace" => {
                    if !reg.engine.pop() {
                        bridge.send_control_key(ControlKey::Backspace);
                    }
                    win.set_composing_text(SharedString::from(reg.engine.preview()));
                    win.set_composing_raw(SharedString::from(reg.engine.raw_buffer()));
                }
                "enter" => {
                    let pending = reg.engine.commit();
                    if !pending.is_empty() {
                        bridge.send_text(&pending);
                    }
                    bridge.send_control_key(ControlKey::Enter);
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "close" => {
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
