use tauri::{Emitter, State};

use crate::commands::{run_browser, run_explore, run_program, run_shell, run_system_app, run_webview};
use crate::config_manager::{AppConfig, AppSettings, ConfigManager, Group, ItemType, LauncherItem};
use crate::hotkey;

#[tauri::command]
pub fn get_config(config_mgr: State<ConfigManager>) -> Result<AppConfig, String> {
    let config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    Ok(config.clone())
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
    // Snapshot everything we need to diff after the write. Cloned strings
    // outlive the lock, so the hotkey-apply step at the end runs without
    // holding it.
    let (prev_locale, prev_enabled, prev_hotkey, new_locale, new_enabled, new_hotkey) = {
        let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
        let prev_locale = config.settings.locale.clone();
        let prev_enabled = config.settings.hotkey_enabled;
        let prev_hotkey = config.settings.hotkey.clone();
        let new_locale = settings.locale.clone();
        let new_enabled = settings.hotkey_enabled;
        let new_hotkey = settings.hotkey.clone();
        config.settings = settings;
        (
            prev_locale,
            prev_enabled,
            prev_hotkey,
            new_locale,
            new_enabled,
            new_hotkey,
        )
    };
    config_mgr.save_settings()?;
    emit_config_changed(&app);
    if prev_locale != new_locale {
        let _ = app.emit("locale-changed", new_locale);
    }

    // Reconcile the OS-level global shortcut with the new settings so the
    // change takes effect immediately (no restart required). The error from
    // register/unregister is returned to the caller — config is already saved
    // either way, so the user can see and retry the failure.
    match (prev_enabled, new_enabled) {
        (false, false) => {}
        (true, true) if prev_hotkey == new_hotkey => {}
        (_, true) => hotkey::register_hotkey(&app, &new_hotkey)?,
        (true, false) => hotkey::unregister_hotkey(&app)?,
    }

    Ok(())
}

// ── Group commands ──

/// Format / required-field validation for a group payload. Called from
/// `add_group` and `update_group` so a buggy or third-party client can't
/// persist a group with an empty name.
fn validate_group(group: &Group) -> Result<(), String> {
    if group.name.trim().is_empty() {
        return Err("Group name is required".to_string());
    }
    Ok(())
}

/// Dispatch item validation based on the parent group's item type. Each arm
/// delegates to the `validate_*` function exported by the corresponding
/// `run_*.rs`, so save-time and run-time agree on what counts as a valid
/// item. Scope is intentionally format / required / enum only — no
/// filesystem existence checks.
fn validate_item_for_group(group: &Group, item: &LauncherItem) -> Result<(), String> {
    if item.name.trim().is_empty() {
        return Err("Item name is required".to_string());
    }
    match group.item_type {
        ItemType::Program => run_program::validate_program(&item.path, item.args.as_deref()),
        ItemType::Url => run_browser::validate_browser(&item.path),
        ItemType::SystemApp => run_system_app::validate_system_app(&item.path),
        ItemType::Shell => {
            run_shell::validate_shell(&item.path, item.args.as_deref().unwrap_or(""))
        }
        ItemType::Webview => run_webview::validate_webview(&item.path),
        ItemType::Explore => run_explore::validate_explore(&item.path),
    }
}

#[tauri::command]
pub fn add_group(
    app: tauri::AppHandle,
    config_mgr: State<ConfigManager>,
    group: Group,
) -> Result<(), String> {
    validate_group(&group)?;
    let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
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
    validate_group(&group)?;
    let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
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
    let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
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
    let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let group = config
        .groups
        .iter_mut()
        .find(|g| g.id == group_id)
        .ok_or_else(|| format!("Group with id '{}' not found", group_id))?;
    // Validate against the parent group's itemType BEFORE mutating, so a
    // rejected item leaves the config untouched.
    validate_item_for_group(group, &item)?;
    group.items.push(item);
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
    let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    let group = config
        .groups
        .iter_mut()
        .find(|g| g.id == group_id)
        .ok_or_else(|| format!("Group with id '{}' not found", group_id))?;
    validate_item_for_group(group, &item)?;
    if let Some(existing) = group.items.iter_mut().find(|i| i.id == item.id) {
        *existing = item;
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
    let mut config = config_mgr
        .config
        .lock()
        .unwrap_or_else(|poison| poison.into_inner());
    if let Some(group) = config.groups.iter_mut().find(|g| g.id == group_id) {
        group.items.retain(|i| i.id != item_id);
    }
    drop(config);
    config_mgr.save_groups()?;
    emit_config_changed(&app);
    Ok(())
}
