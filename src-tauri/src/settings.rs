use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// Proxy scheme accepted for the SoundCloud webview.
/// Both are supported by WebView2 (Windows) and WebKitGTK (Linux).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    /// Full proxy URL, e.g. "http://127.0.0.1:8080" or "socks5://127.0.0.1:1080".
    /// Empty string / None means "no proxy".
    #[serde(default)]
    pub proxy_url: String,

    /// Whether the proxy should be applied when opening SoundCloud.
    #[serde(default)]
    pub proxy_enabled: bool,

    /// Optional User-Agent override. When empty, a default desktop Chrome UA is used.
    #[serde(default)]
    pub user_agent: String,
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

pub const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/125.0.0.0 Safari/537.36";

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
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_settings(app: &AppHandle, settings: &AppSettings) -> Result<(), String> {
    let path = settings_path(app)?;
    let raw = serde_json::to_string_pretty(settings)
        .map_err(|error| format!("cannot serialize settings: {error}"))?;
    fs::write(&path, raw).map_err(|error| format!("cannot write settings: {error}"))?;
    Ok(())
}
