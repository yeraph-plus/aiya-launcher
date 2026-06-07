//! Thin wrapper around `tauri-plugin-notification` for backend-initiated
//! system notifications.
//!
//! Intentionally not wired into any existing command or component yet — this
//! is the bare API surface that other modules can call once a use case
//! shows up (e.g. "background icon refresh failed", "elevated launch was
//! denied by UAC"). The plugin itself IS registered in `lib.rs` so calls
//! work the moment a caller appears.

use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

/// Show a system notification.
///
/// - `title` — short headline; OS truncates aggressively on Windows toast.
/// - `body`  — longer message line. Pass `None` for title-only toasts.
///
/// Errors from the plugin are stringified for symmetry with the rest of the
/// command layer. The OS may still drop the notification silently if the
/// user has Focus Assist enabled or the app hasn't been granted notification
/// permission — we don't try to detect that here.
#[allow(dead_code)] // Wrapper is intentionally unused until a caller appears.
pub fn notify(app: &AppHandle, title: &str, body: Option<&str>) -> Result<(), String> {
    let mut builder = app.notification().builder().title(title);
    if let Some(text) = body {
        builder = builder.body(text);
    }
    builder.show().map_err(|e| e.to_string())
}
// 调用方式（备查）：
// use crate::notification;
// notification::notify(&app_handle, "Title", Some("body line"))?;
// notification::notify(&app_handle, "Title only", None)?;