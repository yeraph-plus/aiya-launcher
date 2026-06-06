use tauri::{
    menu::{Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};

/// Localized strings for the tray menu and settings window title.
/// Keep this map in lockstep with `messages/<locale>.json` for the
/// `tray_*` and `settings_window_title` keys.
struct TrayStrings {
    show: &'static str,
    settings: &'static str,
    quit: &'static str,
    settings_window_title: &'static str,
}

fn tray_strings(locale: &str) -> TrayStrings {
    match locale {
        "zh" => TrayStrings {
            show: "显示",
            settings: "设置",
            quit: "退出",
            settings_window_title: "设置 - Aiya 启动器",
        },
        _ => TrayStrings {
            show: "Show",
            settings: "Settings",
            quit: "Quit",
            settings_window_title: "Settings - Aiya Launcher",
        },
    }
}

pub fn settings_window_title(locale: &str) -> &'static str {
    tray_strings(locale).settings_window_title
}

fn build_menu(app: &AppHandle, locale: &str) -> tauri::Result<Menu<tauri::Wry>> {
    let s = tray_strings(locale);
    let show_item = MenuItemBuilder::with_id("show", s.show).build(app)?;
    let settings_item = MenuItemBuilder::with_id("settings", s.settings).build(app)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit_item = MenuItemBuilder::with_id("quit", s.quit).build(app)?;

    MenuBuilder::new(app)
        .item(&show_item)
        .item(&settings_item)
        .item(&separator)
        .item(&quit_item)
        .build()
}

pub fn create_tray(app: &AppHandle, locale: &str) -> tauri::Result<TrayIcon> {
    let menu = build_menu(app, locale)?;

    // Use the app's default window icon for the tray
    let icon = app
        .default_window_icon()
        .expect("Failed to load default window icon")
        .clone();

    let tray = TrayIconBuilder::with_id("main")
        .icon(icon)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(move |app, event| match event.id().as_ref() {
            "show" => {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.show();
                    let _ = window.set_focus();
                }
            }
            "settings" => {
                let _ = app.emit("open-settings", ());
            }
            "quit" => {
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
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
        .build(app)?;

    Ok(tray)
}

/// Rebuild the tray menu in place with strings for the given locale.
/// Called when the user changes language in Settings.
pub fn update_tray_locale(app: &AppHandle, locale: &str) -> tauri::Result<()> {
    let menu = build_menu(app, locale)?;
    if let Some(tray) = app.tray_by_id("main") {
        tray.set_menu(Some(menu))?;
    }
    Ok(())
}
