use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ItemType {
    #[serde(rename = "Program", alias = "program")]
    Program,
    #[serde(rename = "Url", alias = "url")]
    Url,
    #[serde(rename = "SystemApp", alias = "systemApp")]
    SystemApp,
    #[serde(rename = "Shell", alias = "shell")]
    Shell,
    #[serde(rename = "Webview", alias = "webview")]
    Webview,
    #[serde(rename = "Explore", alias = "explore")]
    Explore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LauncherItem {
    pub id: String,
    pub name: String,
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub args: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// Optional notes shown as a hover tooltip in the main window. Absent in
    /// legacy `groups.json` files written before this field existed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// When true, launch the target via Windows' UAC elevation. Only honored
    /// by `run_program` and `run_shell` — `run_browser` / `run_system_app`
    /// ignore it. Defaults to false for legacy items and is omitted from the
    /// on-disk JSON when false so the file stays minimal.
    #[serde(default, skip_serializing_if = "is_false")]
    pub elevated: bool,
}

fn is_false(v: &bool) -> bool {
    !*v
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub item_type: ItemType,
    /// Whether this group appears in the main launcher window. Disabled
    /// groups remain editable in the settings UI but are filtered out of
    /// the TabBar. Defaults to true so legacy `groups.json` files (written
    /// before this field existed) load as enabled.
    #[serde(default = "default_enabled_true")]
    pub enabled: bool,
    #[serde(default)]
    pub items: Vec<LauncherItem>,
}

fn default_enabled_true() -> bool {
    true
}

fn default_locale() -> String {
    "en".to_string()
}

fn default_window_opacity() -> f64 {
    1.0
}

fn default_accent_color() -> String {
    "#4a90d9".to_string()
}

fn default_hotkey_enabled() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub hotkey: String,
    /// Whether the global hotkey is registered with the OS. When false, the
    /// `hotkey` string is preserved (so the user can toggle back on without
    /// re-recording) but no shortcut is registered.
    #[serde(default = "default_hotkey_enabled")]
    pub hotkey_enabled: bool,
    pub autostart: bool,
    pub always_on_top: bool,
    pub auto_hide: bool,
    pub theme: String,
    #[serde(default = "default_locale")]
    pub locale: String,
    /// Main-window opacity (0.3 – 1.0). Applied to rendered content; the OS
    /// window itself stays transparent so rounded corners / drop shadow keep
    /// working.
    #[serde(default = "default_window_opacity")]
    pub window_opacity: f64,
    /// Accent / primary color used for tab highlight, buttons, focus rings.
    /// Stored as a `#rrggbb` hex string.
    #[serde(default = "default_accent_color")]
    pub accent_color: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            hotkey: "Alt+A".to_string(),
            hotkey_enabled: true,
            autostart: false,
            always_on_top: false,
            auto_hide: true,
            theme: "system".to_string(),
            locale: default_locale(),
            window_opacity: default_window_opacity(),
            accent_color: default_accent_color(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
    pub settings: AppSettings,
    #[serde(default)]
    pub groups: Vec<Group>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SettingsFile {
    settings: AppSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct GroupsFile {
    #[serde(default)]
    groups: Vec<Group>,
}

fn generate_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

fn default_groups() -> Vec<Group> {
    vec![Group {
        id: generate_id(),
        name: "General".to_string(),
        icon: None,
        item_type: ItemType::Program,
        enabled: true,
        items: vec![],
    }]
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            settings: AppSettings::default(),
            groups: default_groups(),
        }
    }
}

struct LoadedJson<T> {
    value: Option<T>,
    needs_repair: bool,
}

fn path_with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut file_name = path
        .file_name()
        .map(|name| name.to_os_string())
        .unwrap_or_default();
    file_name.push(suffix);
    path.with_file_name(file_name)
}

fn backup_path(path: &Path) -> PathBuf {
    path_with_suffix(path, ".bak")
}

fn temp_path(path: &Path) -> PathBuf {
    path_with_suffix(path, ".tmp")
}

fn read_json_file<T: DeserializeOwned>(path: &Path) -> Option<T> {
    let data = fs::read_to_string(path).ok()?;
    serde_json::from_str(&data).ok()
}

fn read_json_with_backup<T: DeserializeOwned>(path: &Path) -> LoadedJson<T> {
    if let Some(value) = read_json_file(path) {
        // Clean up any stale recovery marker from a previous dual-rename failure.
        let _ = fs::remove_file(temp_path(path).with_extension("recovery-needed"));
        return LoadedJson {
            value: Some(value),
            needs_repair: false,
        };
    }

    let backup = backup_path(path);
    if let Some(value) = read_json_file(&backup) {
        return LoadedJson {
            value: Some(value),
            needs_repair: true,
        };
    }

    let temp = temp_path(path);
    if let Some(value) = read_json_file(&temp) {
        // Data was recovered from .tmp — clean up the recovery marker.
        let _ = fs::remove_file(temp.with_extension("recovery-needed"));
        return LoadedJson {
            value: Some(value),
            needs_repair: true,
        };
    }

    LoadedJson {
        value: None,
        needs_repair: true,
    }
}

fn write_json_with_backup<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string_pretty(value).map_err(|e| e.to_string())?;
    let temp = temp_path(path);
    let backup = backup_path(path);
    let recovery_marker = temp.with_extension("recovery-needed");

    // If a previous write left a recovery marker, keep the .tmp around so
    // read_json_with_backup can still find it on next start.  Otherwise clean
    // up any stale .tmp from a prior successful write.
    if !recovery_marker.exists() {
        let _ = fs::remove_file(&temp);
    }

    {
        let mut file = File::create(&temp).map_err(|e| e.to_string())?;
        file.write_all(json.as_bytes()).map_err(|e| e.to_string())?;
        file.sync_all().map_err(|e| e.to_string())?;
    }

    if path.exists() {
        let _ = fs::remove_file(&backup);
        fs::rename(path, &backup).map_err(|e| e.to_string())?;
    }

    if let Err(err) = fs::rename(&temp, path) {
        // Try to restore the backup so the user isn't left without a config
        // file.  If this ALSO fails, we keep the .tmp around (skip cleanup at
        // the top of the next write) so the latest data isn't lost.
        if backup.exists() && !path.exists() {
            if let Err(restore_err) = fs::rename(&backup, path) {
                // Both rename attempts failed — leave .tmp on disk so it can be
                // recovered by read_json_with_backup on next start.  Don't
                // remove it at the top of the next write.
                let _ = File::create(temp_path(path).with_extension("recovery-needed"));
                return Err(format!(
                    "Failed to write config (rename: {}), restore also failed ({}).  \
                     Data preserved in .tmp — will attempt recovery on next start.",
                    err, restore_err,
                ));
            }
        }
        return Err(err.to_string());
    }

    Ok(())
}

pub struct ConfigManager {
    pub config: Mutex<AppConfig>,
    config_path: PathBuf,
    groups_path: PathBuf,
}

impl ConfigManager {
    pub fn new(app: &AppHandle) -> Self {
        let config_dir = app
            .path()
            .app_config_dir()
            .expect("failed to resolve app config dir");
        std::fs::create_dir_all(&config_dir).ok();
        let config_path = config_dir.join("config.json");
        let groups_path = config_dir.join("groups.json");

        let settings_file = read_json_with_backup::<SettingsFile>(&config_path);
        let groups_file = read_json_with_backup::<GroupsFile>(&groups_path);

        let config = AppConfig {
            settings: settings_file
                .value
                .map(|file| file.settings)
                .unwrap_or_default(),
            groups: groups_file
                .value
                .map(|file| file.groups)
                .unwrap_or_else(default_groups),
        };

        let manager = Self {
            config: Mutex::new(config),
            config_path,
            groups_path,
        };

        if settings_file.needs_repair {
            let _ = manager.save_settings();
        }
        if groups_file.needs_repair {
            let _ = manager.save_groups();
        }

        manager
    }

    pub fn save_settings(&self) -> Result<(), String> {
        let config = self
            .config
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let settings = SettingsFile {
            settings: config.settings.clone(),
        };
        write_json_with_backup(&self.config_path, &settings)
    }

    pub fn save_groups(&self) -> Result<(), String> {
        let config = self
            .config
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let groups = GroupsFile {
            groups: config.groups.clone(),
        };
        write_json_with_backup(&self.groups_path, &groups)
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_settings()?;
        self.save_groups()?;
        Ok(())
    }
}
