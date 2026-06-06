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
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub item_type: ItemType,
    #[serde(default)]
    pub items: Vec<LauncherItem>,
}

fn default_locale() -> String {
    "en".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub hotkey: String,
    pub autostart: bool,
    pub always_on_top: bool,
    pub auto_hide: bool,
    pub theme: String,
    pub window_width: f64,
    pub window_height: f64,
    #[serde(default = "default_locale")]
    pub locale: String,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            hotkey: "Alt+Space".to_string(),
            autostart: false,
            always_on_top: false,
            auto_hide: true,
            theme: "system".to_string(),
            window_width: 480.0,
            window_height: 520.0,
            locale: default_locale(),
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

    let _ = fs::remove_file(&temp);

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
        if backup.exists() && !path.exists() {
            let _ = fs::rename(&backup, path);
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
        let config = self.config.lock().map_err(|e| e.to_string())?;
        let settings = SettingsFile {
            settings: config.settings.clone(),
        };
        write_json_with_backup(&self.config_path, &settings)
    }

    pub fn save_groups(&self) -> Result<(), String> {
        let config = self.config.lock().map_err(|e| e.to_string())?;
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
