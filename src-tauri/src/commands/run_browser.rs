/// Pure validation for a `Url` launcher item. We require a scheme (`://`)
/// rather than allowlisting protocols so custom handlers like `vscode://`,
/// `obsidian://`, or `file://` still work; bare strings like `example.com`
/// are rejected because `opener::open` would silently treat them as paths.
pub fn validate_browser(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("URL is required".to_string());
    }
    if !trimmed.contains("://") {
        return Err("URL must include a scheme (e.g. https://...)".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn run_browser(url: String) -> Result<String, String> {
    validate_browser(&url)?;
    opener::open(&url).map_err(|e| format!("Failed to open URL '{}': {}", url, e))?;
    Ok(format!("Opened URL: {}", url))
}
