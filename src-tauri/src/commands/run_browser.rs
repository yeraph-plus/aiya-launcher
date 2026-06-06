#[tauri::command]
pub fn run_browser(url: String) -> Result<String, String> {
    opener::open(&url).map_err(|e| format!("Failed to open URL '{}': {}", url, e))?;
    Ok(format!("Opened URL: {}", url))
}
