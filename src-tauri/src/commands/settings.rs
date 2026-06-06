use tauri::{Emitter, State};

use crate::config_manager::{AppConfig, AppSettings, ConfigManager, Group, LauncherItem};
use crate::hotkey;

#[tauri::command]
pub fn get_config(config_mgr: State<ConfigManager>) -> Result<AppConfig, String> {
    config_mgr
        .config
        .lock()
        .map(|c| c.clone())
        .map_err(|e| e.to_string())
}

fn emit_config_changed(app: &tauri::AppHandle) {
    let _ = app.emit("config-changed", ());
}

#[tauri::command]
pub fn is_hotkey_occupied(app: tauri::AppHandle, hotkey: String) -> Result<bool, String> {
    hotkey::is_hotkey_occupied(&app, &hotkey)
}

#[tauri::command]
pub fn update_settings(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    settings: AppSettings,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    let prev_locale = config.settings.locale.clone();
    let new_locale = settings.locale.clone();
    config.settings = settings;
    drop(config);
    config_mgr.save_settings()?;
    emit_config_changed(&app);
    if prev_locale != new_locale {
        let _ = app.emit("locale-changed", new_locale);
    }
    Ok(())
}

// ── Group commands ──

#[tauri::command]
pub fn add_group(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group: Group,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    config.groups.push(group);
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn update_group(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group: Group,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    if let Some(existing) = config.groups.iter_mut().find(|g| g.id == group.id) {
        *existing = group;
    }
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn remove_group(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group_id: String,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    config.groups.retain(|g| g.id != group_id);
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}

// ── Item commands (scoped to group) ──

#[tauri::command]
pub fn add_item(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group_id: String,
    item: LauncherItem,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    if let Some(group) = config.groups.iter_mut().find(|g| g.id == group_id) {
        group.items.push(item);
    } else {
        return Err(format!("Group with id '{}' not found", group_id));
    }
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn update_item(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group_id: String,
    item: LauncherItem,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    if let Some(group) = config.groups.iter_mut().find(|g| g.id == group_id) {
        if let Some(existing) = group.items.iter_mut().find(|i| i.id == item.id) {
            *existing = item;
        }
    } else {
        return Err(format!("Group with id '{}' not found", group_id));
    }
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}

#[tauri::command]
pub fn delete_item(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group_id: String,
    item_id: String,
) -> Result<(), String> {
    let mut config = config_mgr.config.lock().map_err(|e| e.to_string())?;
    if let Some(group) = config.groups.iter_mut().find(|g| g.id == group_id) {
        group.items.retain(|i| i.id != item_id);
    }
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}
