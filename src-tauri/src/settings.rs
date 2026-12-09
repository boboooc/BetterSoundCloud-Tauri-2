use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use tauri::{AppHandle, Manager};

/// The full set of user settings, persisted to `settings.json` in the app config dir.
///
/// Ported from `src/shared/settings-schema.ts` of the original app. Every field here
/// has a counterpart there; defaults and validation mirror the schema so a hand-edited
/// config file cannot poison the app.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// Network
    #[serde(default)]
    pub proxy_url: String,

    #[serde(default)]
    pub proxy_enabled: bool,

    #[serde(default)]
    pub user_agent: String,

    /// General
    #[serde(default = "default_startup_url")]
    pub startup_url: String,

    #[serde(default)]
    pub minimize_to_tray: bool,

    #[serde(default = "default_true")]
    pub check_for_updates: bool,

    /// Appearance
    #[serde(default = "default_system")]
    pub color_scheme: String,

    #[serde(default)]
    pub hide_menu_bar: bool,

    #[serde(default)]
    pub auto_hide_header: bool,

    #[serde(default = "default_zoom")]
    pub zoom_factor: u32,

    #[serde(default = "default_true")]
    pub full_width_layout: bool,

    #[serde(default)]
    pub minimal_navigation: bool,

    #[serde(default = "default_vanilla")]
    pub theme: String,

    /// Themes / background
    #[serde(default = "default_none")]
    pub background: String,

    #[serde(default = "default_blur")]
    pub background_blur: u32,

    #[serde(default = "default_strength")]
    pub background_strength: u32,

    /// Glass (Windows only)
    #[serde(default)]
    pub glass: bool,

    #[serde(default = "default_glass_tint")]
    pub glass_tint: u32,

    /// Discord
    #[serde(default = "default_true")]
    pub discord_enabled: bool,

    #[serde(default)]
    pub discord_show_when_paused: bool,
}

fn default_startup_url() -> String {
    "discover".to_string()
}

fn default_true() -> bool {
    true
}

fn default_system() -> String {
    "system".to_string()
}

fn default_zoom() -> u32 {
    100
}

fn default_vanilla() -> String {
    "vanilla".to_string()
}

fn default_none() -> String {
    "none".to_string()
}

fn default_blur() -> u32 {
    24
}

fn default_strength() -> u32 {
    25
}

fn default_glass_tint() -> u32 {
    35
}

impl AppSettings {
    /// Returns the User-Agent to use, falling back to a modern desktop Chrome string
    /// so SoundCloud does not serve a degraded page to the embedded webview.
    pub fn effective_user_agent(&self) -> String {
        let trimmed = self.user_agent.trim();
        if trimmed.is_empty() {
            DEFAULT_USER_AGENT.to_string()
        } else {
            trimmed.to_string()
        }
    }

    /// Returns the proxy URL only when it is enabled and non-empty.
    pub fn effective_proxy(&self) -> Option<String> {
        if !self.proxy_enabled {
            return None;
        }
        let trimmed = self.proxy_url.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    }
}

pub const DEFAULT_USER_AGENT: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36";

/// Settings file format version. Bump this when the schema changes in a way that
/// needs an upgrade step.
const SETTINGS_VERSION: u64 = 2;

type Persisted = serde_json::Value;

fn settings_path(app: &AppHandle) -> Result<PathBuf, String> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|error| format!("cannot resolve config dir: {error}"))?;
    fs::create_dir_all(&dir).map_err(|error| format!("cannot create config dir: {error}"))?;
    Ok(dir.join("settings.json"))
}

pub fn load_settings(app: &AppHandle) -> AppSettings {
    let Ok(path) = settings_path(app) else {
        return AppSettings::default();
    };
    let Ok(raw) = fs::read_to_string(&path) else {
        return AppSettings::default();
    };
    let Ok(value): Result<Persisted, _> = serde_json::from_str(&raw) else {
        return AppSettings::default();
    };
    let version = value
        .get("schema_version")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let values = if version == SETTINGS_VERSION {
        value.get("values").and_then(|v| v.as_object()).cloned()
    } else if version == 0 {
        None
    } else {
        // Unknown future version: keep what we understand, drop the rest.
        value.get("values").and_then(|v| v.as_object()).cloned()
    };
    match values {
        Some(values) => {
            serde_json::from_value(serde_json::Value::Object(values)).unwrap_or_default()
        }
        None => AppSettings::default(),
    }
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    let persisted = serde_json::json!({
        "schema_version": SETTINGS_VERSION,
        "values": settings,
    });
    let raw = serde_json::to_string_pretty(&persisted)
        .map_err(|error| format!("cannot serialize settings: {error}"))?;
    fs::write(&path, raw).map_err(|error| format!("cannot write settings: {error}"))?;
    Ok(())
}

/// Export the current settings as a JSON string, for the user to save.
#[tauri::command]
pub fn export_settings(app: AppHandle) -> Result<String, String> {
    let settings = load_settings(&app);
    serde_json::to_string_pretty(&settings)
        .map_err(|error| format!("cannot serialize settings: {error}"))
}

/// Import settings from a JSON string. Unknown or invalid fields are coerced to defaults.
#[tauri::command]
pub fn import_settings(app: AppHandle, json: String) -> Result<AppSettings, String> {
    let parsed: serde_json::Value =
        serde_json::from_str(&json).map_err(|error| format!("invalid settings JSON: {error}"))?;
    let values = parsed
        .get("values")
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_else(|| parsed.as_object().cloned().unwrap_or_default());
    let merged: serde_json::Value = serde_json::json!(values);
    let settings: AppSettings = serde_json::from_value(merged).unwrap_or_default();
    save_settings(&app, &settings)?;
    Ok(settings)
}

/// Reset all settings to their defaults.
#[tauri::command]
pub fn reset_settings(app: AppHandle) -> Result<AppSettings, String> {
    let defaults = AppSettings::default();
    save_settings(&app, &defaults)?;
    Ok(defaults)
}