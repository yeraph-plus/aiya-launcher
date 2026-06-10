use std::path::Path;

/// Pure validation for an `Explore` launcher item.
/// Checks that the path is non-empty and exists as either a file or directory.
pub fn validate_explore(path_str: &str) -> Result<(), String> {
    let trimmed = path_str.trim();
    if trimmed.is_empty() {
        return Err("Path is required".to_string());
    }
    let p = Path::new(trimmed);
    if !p.exists() {
        return Err(format!("Path does not exist: {}", trimmed));
    }
    if !p.is_file() && !p.is_dir() {
        return Err(format!("Path is neither a file nor a directory: {}", trimmed));
    }
    Ok(())
}

#[tauri::command]
pub fn run_explore(path: String) -> Result<String, String> {
    validate_explore(&path)?;
    opener::open(&path).map_err(|e| format!("Failed to open path '{}': {}", path, e))?;
    Ok(format!("Opened: {}", path))
}
