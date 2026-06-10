/// Pure validation for a `Url` launcher item. Uses the `url` crate for
/// proper RFC 3986 parsing, which supports all schemes (`http`, `https`,
/// `mailto`, `steam`, `vscode`, …) while rejecting bare hostnames like
/// `example.com` that `opener::open` would silently treat as paths.
pub fn validate_browser(url_str: &str) -> Result<(), String> {
    let trimmed = url_str.trim();
    if trimmed.is_empty() {
        return Err("URL is required".to_string());
    }
    url::Url::parse(trimmed).map_err(|e| format!("Invalid URL: {}", e))?;
    Ok(())
}

#[tauri::command]
pub fn run_browser(url: String) -> Result<String, String> {
    validate_browser(&url)?;
    opener::open(&url).map_err(|e| format!("Failed to open URL '{}': {}", url, e))?;
    Ok(format!("Opened URL: {}", url))
}
