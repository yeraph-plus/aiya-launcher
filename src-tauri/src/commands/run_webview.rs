use std::path::PathBuf;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};
use url::Url;

/// Pure validation for a `Webview` launcher item. Unlike `validate_browser`
/// (which delegates to the OS via `opener` and so can accept `vscode://`,
/// `obsidian://`, etc.), the webview path is rendered directly by WebView2,
/// so non-http schemes either fail to load or — in the case of `file://` —
/// break the isolation guarantee. Allowlist http and https only.
pub fn validate_webview(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("URL is required".to_string());
    }
    let parsed = Url::parse(trimmed)
        .map_err(|e| format!("Invalid URL '{}': {}", trimmed, e))?;
    match parsed.scheme() {
        "http" | "https" => Ok(()),
        other => Err(format!(
            "Webview only supports http:// or https:// URLs (got '{}://')",
            other
        )),
    }
}

/// Per-window user-data directory under the app data dir. WebView2 keys
/// cookies / localStorage / cache / IndexedDB off this path, so each item
/// gets a completely isolated session that persists across opens.
fn data_dir_for(app: &AppHandle, id: &str) -> Result<PathBuf, String> {
    let base = app
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to resolve app data dir: {}", e))?;
    let dir = base.join("webview-contexts").join(id);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("Failed to create webview data dir: {}", e))?;
    Ok(dir)
}

/// Open a launcher item in its own independent Tauri WebviewWindow.
///
/// The window deliberately is NOT listed in any capability file (see
/// `src-tauri/capabilities/default.json`), which is what prevents Tauri
/// from injecting `window.__TAURI__` / `window.__TAURI_INTERNALS__` into
/// the page — it renders as a plain WebView2 with no IPC bridge.
///
/// Repeat clicks on the same item focus the existing window instead of
/// spawning a duplicate; the per-item `data_directory` keeps cookies and
/// storage isolated per launcher entry.
#[tauri::command]
pub async fn run_webview(
    app: AppHandle,
    id: String,
    url: String,
    title: Option<String>,
) -> Result<String, String> {
    validate_webview(&url)?;

    // UUIDs are [0-9a-f-]; lowercase defensively in case the ID generator
    // ever changes. Tauri labels allow [a-zA-Z0-9-_/:#] so this is safe.
    let label = format!("webview-{}", id.to_ascii_lowercase());

    // Repeat-click handling — focus existing window instead of building a
    // second one. The read-only Manager API is safe to call from any thread.
    if let Some(win) = app.get_webview_window(&label) {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return Ok(format!("Focused existing webview: {}", label));
    }

    let data_dir = data_dir_for(&app, &id)?;
    let parsed = Url::parse(url.trim())
        .map_err(|e| format!("Invalid URL '{}': {}", url, e))?;
    let window_title = title.unwrap_or_else(|| url.clone());

    // WebviewWindowBuilder::build() must run on the main thread on Windows.
    // Commands default to the async runtime, so hop via run_on_main_thread
    // and report success/failure back through a oneshot.
    let (tx, rx) = tokio::sync::oneshot::channel::<Result<(), String>>();
    let app_for_main = app.clone();
    let label_for_main = label.clone();

    app.run_on_main_thread(move || {
        let result = WebviewWindowBuilder::new(
            &app_for_main,
            &label_for_main,
            WebviewUrl::External(parsed),
        )
        .title(window_title)
        .inner_size(1100.0, 750.0)
        .decorations(true)
        .resizable(true)
        .center()
        .data_directory(data_dir)
        .build()
        .map(|_| ())
        .map_err(|e| format!("Failed to open webview window: {}", e));
        let _ = tx.send(result);
    })
    .map_err(|e| format!("Failed to dispatch to main thread: {}", e))?;

    rx.await
        .map_err(|e| format!("Main-thread task dropped: {}", e))??;

    Ok(format!("Opened webview: {}", label))
}
