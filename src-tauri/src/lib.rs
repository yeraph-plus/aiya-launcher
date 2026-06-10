pub mod commands;
mod config_manager;
mod fs;
mod hotkey;
mod notification;
mod tray;

use config_manager::ConfigManager;
use tauri::{Listener, Manager, WebviewUrl, WebviewWindowBuilder};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Single-instance MUST be the first plugin registered
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.show();
                let _ = window.set_focus();
            }
        }))
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(tauri_plugin_window_state::StateFlags::POSITION)
                .with_filter(|label| label == "main")
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs_pro::init())
        .plugin(tauri_plugin_cache::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            // Initialize config manager
            let config_mgr = ConfigManager::new(&app.handle());
            let (hotkey_str, hotkey_enabled, locale_str, always_on_top) = {
                let config = config_mgr
                    .config
                    .lock()
                    .unwrap_or_else(|poison| poison.into_inner());
                (
                    config.settings.hotkey.clone(),
                    config.settings.hotkey_enabled,
                    config.settings.locale.clone(),
                    config.settings.always_on_top,
                )
            };
            app.manage(config_mgr);

            // Apply the persisted "always on top" setting to the main window.
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_always_on_top(always_on_top);
            }

            // Setup global shortcut plugin with handler
            let handle = app.handle().clone();
            app.handle().plugin(
                tauri_plugin_global_shortcut::Builder::new()
                    .with_handler(move |app, _shortcut, event| {
                        use tauri_plugin_global_shortcut::ShortcutState;
                        if event.state() == ShortcutState::Pressed {
                            if let Some(window) = app.get_webview_window("main") {
                                if window.is_visible().unwrap_or(false) {
                                    let _ = window.hide();
                                } else {
                                    let _ = window.show();
                                    let _ = window.set_focus();
                                }
                            }
                        }
                    })
                    .build(),
            )?;

            // Register the saved hotkey only if enabled and non-empty
            if hotkey_enabled && !hotkey_str.trim().is_empty() {
                hotkey::register_hotkey(&handle, &hotkey_str).ok();
            }

            // Create system tray with the persisted locale
            let tray_icon = tray::create_tray(&app.handle(), &locale_str)?;
            app.manage(tray_icon);

            // Auto-hide on focus loss
            if let Some(window) = app.get_webview_window("main") {
                let window_clone = window.clone();
                // NOTE: This is the single window event handler for the main window.
                // All window-level events (auto-hide, theme-aware tray icon, etc.)
                // must be dispatched here — adding another on_window_event() call
                // would replace this handler.
                let tray_app = app.handle().clone();
                window.on_window_event(move |event| {
                    match event {
                        tauri::WindowEvent::Focused(false) => {
                            let state = window_clone.state::<ConfigManager>();
                            let auto_hide = {
                                let config = state
                                    .config
                                    .lock()
                                    .unwrap_or_else(|poison| poison.into_inner());
                                config.settings.auto_hide
                            };
                            if auto_hide {
                                let _ = window_clone.hide();
                            }
                        }
                        tauri::WindowEvent::ThemeChanged(_) => {
                            tray::update_tray_icon_for_current_theme(&tray_app);
                        }
                        _ => {}
                    }
                });
            }

            // Listen for open-settings event to create the settings window
            let settings_app = app.handle().clone();
            app.handle().listen("open-settings", move |_event| {
                // Check if settings window already exists
                if settings_app.get_webview_window("settings").is_some() {
                    let _ = settings_app
                        .get_webview_window("settings")
                        .unwrap()
                        .set_focus();
                    return;
                }

                let title_locale = {
                    let state = settings_app.state::<ConfigManager>();
                    let config = state
                        .config
                        .lock()
                        .unwrap_or_else(|poison| poison.into_inner());
                    config.settings.locale.clone()
                };

                // Mirror the main window's always-on-top state so the settings
                // window stays above it and remains operable when pinning is on.
                let main_on_top = settings_app
                    .get_webview_window("main")
                    .and_then(|w| w.is_always_on_top().ok())
                    .unwrap_or(false);

                let _ = WebviewWindowBuilder::new(
                    &settings_app,
                    "settings",
                    WebviewUrl::App("index.html#/settings".into()),
                )
                .title(tray::settings_window_title(&title_locale))
                .inner_size(700.0, 550.0)
                .decorations(true)
                .resizable(true)
                .always_on_top(main_on_top)
                .center()
                .build();
            });

            // Listen for locale changes to rebuild the tray menu in place.
            let locale_app = app.handle().clone();
            app.handle().listen("locale-changed", move |event| {
                let new_locale = event.payload().trim_matches('"').to_string();
                let _ = tray::update_tray_locale(&locale_app, &new_locale);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_config,
            commands::settings::is_hotkey_occupied,
            commands::settings::update_settings,
            commands::settings::add_item,
            commands::settings::update_item,
            commands::settings::delete_item,
            commands::settings::add_group,
            commands::settings::update_group,
            commands::settings::remove_group,
            commands::run_program::run_program,
            commands::run_browser::run_browser,
            commands::run_explore::run_explore,
            commands::run_system_app::run_system_app,
            commands::run_shell::run_shell,
            commands::run_webview::run_webview,
            commands::fetch_url_meta::get_icon_data_url,
            commands::fetch_url_meta::fetch_url_meta,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
