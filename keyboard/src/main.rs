#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod platform;
mod registry;
mod theme_sync;

use platform::{create_platform_bridge, ControlKey, DockZone, TrayAction};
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
    let cached_suggestions: Rc<RefCell<Vec<SuggestionItem>>> = Rc::new(RefCell::new(Vec::new()));

    // Restore persisted theme, size tier, opacity, sound, layout, docking, and recent words.
    let (saved_opacity, saved_dock_zone, saved_pos) = {
        let reg = registry.borrow();
        theme_sync::bootstrap_theme_global(&app, &reg.themes);
        if let Some(theme) = reg.themes.find(&reg.state.theme) {
            theme_sync::apply_theme_tokens(&app, theme);
        }
        theme_sync::apply_size_tier(&app, &reg.themes, &reg.state.size);
        app.global::<BornoTheme>().set_surface_opacity(reg.state.opacity);
        app.set_sound_on(reg.state.sound_on);
        app.set_live_typing(reg.state.live_typing);
        app.set_docked(reg.state.docked);
        app.set_dock_zone(SharedString::from(reg.state.dock_zone.as_str()));
        app.set_active_layout(SharedString::from(reg.state.layout.as_str()));
        app.set_previous_layout(SharedString::from(reg.state.layout.as_str()));
        *sound_enabled.borrow_mut() = reg.state.sound_on;
        refresh_suggestions(&app, &reg, &cached_suggestions);
        let pos = match (reg.state.pos_x, reg.state.pos_y) {
            (Some(x), Some(y)) => Some((x, y)),
            _ => None,
        };
        (reg.state.opacity, DockZone::from_id(&reg.state.dock_zone), pos)
    };

    // Show window first so the real Win32 HWND exists before applying DPI size, styles, and position.
    app.show()?;
    {
        let reg = registry.borrow();
        theme_sync::apply_size_tier(&app, &reg.themes, &reg.state.size);
    }
    {
        bridge.set_display_scale(app.window().scale_factor().max(1.0));
        bridge.configure_floating_window("BornoBoard");
        bridge.set_window_opacity(saved_opacity);
        if saved_dock_zone.is_docked() {
            bridge.dock_to_zone(saved_dock_zone);
        } else if let Some((x, y)) = saved_pos {
            bridge.set_window_position(x, y);
        } else {
            bridge.dock_to_zone(DockZone::Bottom);
        }
        bridge.remember_foreground_target();
        bridge.init_tray_and_hotkey();
    }

    // Track the active target Windows app, re-assert NOACTIVATE, and poll tray/hotkey actions.
    let guard_timer = slint::Timer::default();
    {
        let bridge = Rc::clone(&bridge); let registry = Rc::clone(&registry);
        let app_weak = app.as_weak(); let cached_suggestions = Rc::clone(&cached_suggestions);
        let plain_word = Rc::clone(&plain_word);
        guard_timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(120),
            move || {
                match bridge.poll_tray_action() {
                    TrayAction::ToggleVisibility => {
                        bridge.toggle_keyboard_visibility();
                    }
                    TrayAction::Quit => {
                        let mut reg = registry.borrow_mut();
                        if app_weak.upgrade().map(|w| w.get_live_typing()).unwrap_or(true) {
                            reg.engine.finalize_live();
                        }
                        reg.persist_state();
                        bridge.cleanup_tray_and_hotkey();
                        let _ = slint::quit_event_loop();
                        return;
                    }
                    TrayAction::None => {}
                }
                if let Some(win) = app_weak.upgrade() {
                    bridge.set_display_scale(win.window().scale_factor().max(1.0));
                }
                bridge.configure_floating_window("BornoBoard");
                if bridge.remember_foreground_target() {
                    let mut reg = registry.borrow_mut();
                    let had_plain = !plain_word.borrow().is_empty();
                    plain_word.borrow_mut().clear();
                    if !reg.engine.raw_buffer().is_empty() || had_plain {
                        reg.engine.clear();
                        if let Some(win) = app_weak.upgrade() {
                            win.set_composing_text(SharedString::from(""));
                            win.set_composing_raw(SharedString::from(""));
                            refresh_suggestions(&win, &reg, &cached_suggestions);
                        }
                    }
                }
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
        let app_weak = app.as_weak();
        app.on_drag_ended(move || {
            let mut reg = registry.borrow_mut();
            if let Some((x, y, matched)) = bridge.end_window_drag() {
                reg.state.pos_x = Some(x);
                reg.state.pos_y = Some(y);
                let zone = matched.unwrap_or(DockZone::Free);
                reg.state.dock_zone = zone.as_id().to_string();
                reg.state.docked = zone.is_docked();
                if let Some(win) = app_weak.upgrade() {
                    win.set_dock_zone(SharedString::from(zone.as_id()));
                    win.set_docked(zone.is_docked());
                }
            } else {
                reg.state.docked = false;
                reg.state.dock_zone = "free".to_string();
                if let Some(win) = app_weak.upgrade() {
                    win.set_dock_zone(SharedString::from("free"));
                }
            }
            reg.persist_state();
        });
    }

    {
        let bridge = Rc::clone(&bridge);
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_dock_toggled(move |docked| {
            let zone = if docked { DockZone::Bottom } else { DockZone::Free };
            if docked {
                bridge.dock_to_zone(zone);
            }
            let mut reg = registry.borrow_mut();
            reg.state.docked = docked;
            reg.state.dock_zone = zone.as_id().to_string();
            if let Some(win) = app_weak.upgrade() {
                win.set_dock_zone(SharedString::from(zone.as_id()));
            }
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
        let bridge = Rc::clone(&bridge);
        let registry = Rc::clone(&registry);
        let app_weak = app.as_weak();
        app.on_dock_zone_selected(move |zone_id| {
            let zone = DockZone::from_id(&zone_id);
            if zone.is_docked() {
                if let Some(win) = app_weak.upgrade() {
                    bridge.set_display_scale(win.window().scale_factor().max(1.0));
                }
                bridge.dock_to_zone(zone);
            }
            let mut reg = registry.borrow_mut();
            reg.state.dock_zone = zone.as_id().to_string();
            reg.state.docked = zone.is_docked();
            if let Some((x, y)) = bridge.get_window_position() {
                reg.state.pos_x = Some(x);
                reg.state.pos_y = Some(y);
            }
            reg.persist_state();
        });
    }

    {
        let sound_enabled = Rc::clone(&sound_enabled);
        let registry = Rc::clone(&registry);
        app.on_sound_toggled(move |enabled| {
            *sound_enabled.borrow_mut() = enabled;
            if enabled { platform::windows_sound::play_key_click(false); }
            let mut reg = registry.borrow_mut();
            reg.state.sound_on = enabled;
            reg.persist_state();
        });
    }

    {
        let registry = Rc::clone(&registry); let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak(); let cached_suggestions = Rc::clone(&cached_suggestions);
        let plain_word = Rc::clone(&plain_word);
        app.on_live_typing_toggled(move |enabled| {
            let mut reg = registry.borrow_mut();
            plain_word.borrow_mut().clear();
            if !enabled {
                reg.engine.finalize_live();
            } else {
                let pending = reg.engine.commit();
                if !pending.is_empty() {
                    bridge.send_text(&pending);
                }
            }
            reg.state.live_typing = enabled;
            reg.persist_state();
            if let Some(win) = app_weak.upgrade() {
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions(&win, &reg, &cached_suggestions);
            }
        });
    }

    // OptionsPanel now renders in place of the keyboard like a tab, keeping window height constant.
    app.on_options_toggled(|_open| {});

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
                    bridge.set_display_scale(win.window().scale_factor().max(1.0));
                    let zone = DockZone::from_id(&reg.state.dock_zone);
                    if zone.is_docked() {
                        bridge.dock_to_zone(zone);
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
        let registry = Rc::clone(&registry); let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak(); let plain_word = Rc::clone(&plain_word);
        let cached_suggestions = Rc::clone(&cached_suggestions);
        app.on_layout_changed(move |next| {
            let mut reg = registry.borrow_mut();
            let live = app_weak.upgrade().map(|w| w.get_live_typing()).unwrap_or(true);
            if live {
                reg.engine.finalize_live();
            } else {
                let pending = reg.engine.commit();
                if !pending.is_empty() {
                    bridge.send_text(&pending);
                }
            }
            let word = std::mem::take(&mut *plain_word.borrow_mut());
            reg.engine.record_word(&word);
            if matches!(next.as_str(), "bn-phonetic" | "bn-fixed" | "en-qwerty") {
                reg.state.layout = next.to_string();
            }
            reg.persist_state();
            if let Some(win) = app_weak.upgrade() {
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions(&win, &reg, &cached_suggestions);
            }
        });
    }

    {
        let registry = Rc::clone(&registry); let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak(); let cached_suggestions = Rc::clone(&cached_suggestions);
        let sound_on = Rc::clone(&sound_enabled); let plain_word = Rc::clone(&plain_word);
        app.on_key_pressed(move |text| {
            if *sound_on.borrow() { platform::windows_sound::play_key_click(false); }
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            let layout = win.get_active_layout();
            let live = win.get_live_typing();
            if layout == "bn-phonetic" && text.chars().all(|c| c.is_ascii_alphabetic()) {
                plain_word.borrow_mut().clear();
                if live {
                    let (backspaces, insert) = reg.engine.push_latin_live(&text);
                    bridge.replace_text(backspaces, &insert);
                } else {
                    reg.engine.push_latin(&text);
                }
                win.set_composing_text(SharedString::from(reg.engine.preview()));
                win.set_composing_raw(SharedString::from(reg.engine.raw_buffer()));
                refresh_suggestions(&win, &reg, &cached_suggestions);
            } else {
                if live {
                    reg.engine.finalize_live();
                } else {
                    let pending = reg.engine.commit();
                    if !pending.is_empty() {
                        bridge.send_text(&pending);
                    }
                }
                if text.chars().all(|c| c.is_alphanumeric() || ('\u{0980}'..='\u{09FF}').contains(&c)) {
                    plain_word.borrow_mut().push_str(&text);
                } else {
                    let word = std::mem::take(&mut *plain_word.borrow_mut());
                    reg.engine.record_word(&word);
                }
                bridge.send_text(&text);
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions_with_plain(&win, &reg, &plain_word.borrow(), &cached_suggestions);
            }
        });
    }

    {
        let registry = Rc::clone(&registry); let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak(); let cached_suggestions = Rc::clone(&cached_suggestions);
        let sound_on = Rc::clone(&sound_enabled); let plain_word = Rc::clone(&plain_word);
        app.on_suggestion_picked(move |word| {
            let clean = word.trim();
            if clean.is_empty() { return; }
            if *sound_on.borrow() { platform::windows_sound::play_key_click(false); }
            let mut reg = registry.borrow_mut();
            let active_plain = std::mem::take(&mut *plain_word.borrow_mut());
            let live = app_weak.upgrade().map(|w| w.get_live_typing()).unwrap_or(true);
            if !active_plain.is_empty() {
                let target = format!("{clean} ");
                let (backspaces, insert) = registry::bangla_engine::compute_live_diff(&active_plain, &target);
                reg.engine.clear(); reg.engine.record_word(clean);
                bridge.replace_text(backspaces, insert);
            } else if live {
                let (backspaces, insert) = reg.engine.pick_live(clean);
                bridge.replace_text(backspaces, &insert);
            } else {
                reg.engine.clear(); reg.engine.record_word(clean);
                bridge.send_text(&format!("{clean} "));
            }
            reg.persist_state();
            if let Some(win) = app_weak.upgrade() {
                win.set_composing_text(SharedString::from(""));
                win.set_composing_raw(SharedString::from(""));
                refresh_suggestions(&win, &reg, &cached_suggestions);
            }
        });
    }

    {
        let registry = Rc::clone(&registry); let cached_suggestions = Rc::clone(&cached_suggestions);
        let app_weak = app.as_weak(); let plain_word = Rc::clone(&plain_word);
        app.on_add_to_dictionary(move |word| {
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            let latin = if win.get_active_layout() == "bn-phonetic"
                && !reg.engine.raw_buffer().is_empty()
                && word.trim() == reg.engine.preview().trim()
            {
                reg.engine.raw_buffer().to_string()
            } else {
                String::new()
            };
            reg.engine.add_user_word(&latin, &word);
            reg.persist_state();
            refresh_suggestions_with_plain(&win, &reg, &plain_word.borrow(), &cached_suggestions);
        });
    }

    {
        let app_weak = app.as_weak();
        let cache = Rc::clone(&cached_suggestions);
        app.on_suggestions_expand_toggled(move |open| {
            if open {
                if let Some(win) = app_weak.upgrade() {
                    win.set_suggestions(ModelRc::new(VecModel::from(cache.borrow().clone())));
                }
            }
        });
    }

    {
        let registry = Rc::clone(&registry); let bridge = Rc::clone(&bridge);
        let app_weak = app.as_weak(); let cached_suggestions = Rc::clone(&cached_suggestions);
        let sound_on = Rc::clone(&sound_enabled); let plain_word = Rc::clone(&plain_word);
        app.on_control_pressed(move |action| {
            let mut reg = registry.borrow_mut();
            let Some(win) = app_weak.upgrade() else { return };
            let live = win.get_live_typing();
            match action.as_str() {
                "space" => {
                    if *sound_on.borrow() { platform::windows_sound::play_key_click(true); }
                    flush_active_word(&mut reg, &bridge, &plain_word, live, " ");
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "backspace" => {
                    if *sound_on.borrow() { platform::windows_sound::play_key_click(true); }
                    if live {
                        if let Some((backspaces, insert)) = reg.engine.pop_live() {
                            bridge.replace_text(backspaces, &insert);
                        } else {
                            plain_word.borrow_mut().pop();
                            bridge.send_control_key(ControlKey::Backspace);
                        }
                    } else if !reg.engine.pop() {
                        plain_word.borrow_mut().pop();
                        bridge.send_control_key(ControlKey::Backspace);
                    }
                    win.set_composing_text(SharedString::from(reg.engine.preview()));
                    win.set_composing_raw(SharedString::from(reg.engine.raw_buffer()));
                }
                "enter" => {
                    if *sound_on.borrow() { platform::windows_sound::play_key_click(true); }
                    flush_active_word(&mut reg, &bridge, &plain_word, live, "\n");
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "left" | "right" => {
                    flush_active_word(&mut reg, &bridge, &plain_word, live, "");
                    bridge.send_control_key(if action == "left" { ControlKey::Left } else { ControlKey::Right });
                    win.set_composing_text(SharedString::from(""));
                    win.set_composing_raw(SharedString::from(""));
                }
                "close" => {
                    if live {
                        reg.engine.finalize_live();
                    }
                    reg.persist_state();
                    #[cfg(windows)]
                    bridge.toggle_keyboard_visibility();
                    #[cfg(not(windows))]
                    {
                        bridge.cleanup_tray_and_hotkey();
                        let _ = slint::quit_event_loop();
                    }
                }
                _ => {}
            }
            refresh_suggestions_with_plain(&win, &reg, &plain_word.borrow(), &cached_suggestions);
        });
    }

    let result = app.run();
    bridge.cleanup_tray_and_hotkey();
    result
}

fn flush_active_word(
    reg: &mut AppRegistry,
    bridge: &Box<dyn platform::PlatformBridge>,
    plain_word: &RefCell<String>,
    live: bool,
    suffix: &str,
) {
    if live {
        if reg.engine.finalize_live().is_empty() {
            let word = std::mem::take(&mut *plain_word.borrow_mut());
            reg.engine.record_word(&word);
        }
    } else {
        let pending = reg.engine.commit();
        if !pending.is_empty() {
            bridge.send_text(&pending);
        } else {
            let word = std::mem::take(&mut *plain_word.borrow_mut());
            reg.engine.record_word(&word);
        }
    }
    match suffix {
        " " => bridge.send_control_key(ControlKey::Space),
        "\n" => bridge.send_control_key(ControlKey::Enter),
        _ => {}
    }
}

fn refresh_suggestions(app: &MainWindow, reg: &AppRegistry, cache: &RefCell<Vec<SuggestionItem>>) {
    refresh_suggestions_with_plain(app, reg, "", cache);
}

fn refresh_suggestions_with_plain(
    app: &MainWindow,
    reg: &AppRegistry,
    plain_word: &str,
    cache: &RefCell<Vec<SuggestionItem>>,
) {
    let layout = app.get_active_layout();
    let composing = app.get_composing_text();
    app.set_composing_in_dict(composing.is_empty() || reg.engine.is_in_dictionary(&composing));
    let list = if !reg.engine.raw_buffer().is_empty() || plain_word.is_empty() {
        reg.engine.suggestions()
    } else {
        reg.engine.suggestions_for_plain(plain_word, &layout)
    };
    let items: Vec<SuggestionItem> = list.into_iter()
        .filter(|w| composing.is_empty() || w.as_str() != composing.as_str())
        .map(|w| SuggestionItem { in_dict: reg.engine.is_in_dictionary(&w), word: SharedString::from(w) })
        .collect();
    let top: Vec<SuggestionItem> = items.iter().take(4).cloned().collect();
    app.set_has_more_suggestions(items.len() > 4);
    app.set_top_suggestions(ModelRc::new(VecModel::from(top)));
    if app.get_suggestions_expanded() { app.set_suggestions(ModelRc::new(VecModel::from(items.clone()))); }
    *cache.borrow_mut() = items;
}
