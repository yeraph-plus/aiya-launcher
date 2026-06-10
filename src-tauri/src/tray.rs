use tauri::{
    menu::{Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager,
};
#[cfg(target_os = "windows")]
use winreg::{enums::HKEY_CURRENT_USER, RegKey};

/// Localized strings for the tray menu and settings window title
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
            settings_window_title: "AIYA LAUNCHER",
        },
        _ => TrayStrings {
            show: "Show",
            settings: "Settings...",
            quit: "Quit",
            settings_window_title: "AIYA LAUNCHER",
        },
    }
}

pub fn settings_window_title(locale: &str) -> &'static str {
    tray_strings(locale).settings_window_title
}

/// Return the raw PNG bytes for the tray icon that best matches the given
/// OS theme. The three icon variants are baked into the binary at compile time.
pub(crate) fn icon_bytes_for_theme(theme: &tauri::Theme) -> &'static [u8] {
    match theme {
        tauri::Theme::Dark => include_bytes!("../icons/tray-icon-dark.png"),
        tauri::Theme::Light => include_bytes!("../icons/tray-icon-light.png"),
        _ => include_bytes!("../icons/tray-icon-dark.png"),
    }
}

#[cfg(target_os = "windows")]
fn read_windows_taskbar_theme() -> Option<tauri::Theme> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    let personalize = hkcu
        .open_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize")
        .ok()?;
    let uses_light_theme = personalize.get_value::<u32, _>("SystemUsesLightTheme").ok()?;
    Some(if uses_light_theme == 0 {
        tauri::Theme::Dark
    } else {
        tauri::Theme::Light
    })
}

#[cfg(not(target_os = "windows"))]
fn read_windows_taskbar_theme() -> Option<tauri::Theme> {
    None
}

pub(crate) fn current_tray_theme(app: &AppHandle) -> tauri::Theme {
    read_windows_taskbar_theme()
        .or_else(|| app.get_webview_window("main").and_then(|window| window.theme().ok()))
        .unwrap_or(tauri::Theme::Dark)
}

pub(crate) fn update_tray_icon_for_current_theme(app: &AppHandle) {
    let icon = tauri::image::Image::from_bytes(icon_bytes_for_theme(&current_tray_theme(app)))
        .expect("Failed to load tray icon");
    if let Some(tray) = app.tray_by_id("main") {
        let _ = tray.set_icon(Some(icon));
    }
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

    // On Windows the taskbar follows the system theme, not the app/webview
    // theme, so read the OS setting directly.
    let icon = tauri::image::Image::from_bytes(icon_bytes_for_theme(&current_tray_theme(app)))
        .expect("Failed to load tray icon");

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
