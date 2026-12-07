#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod settings;

use serde::Serialize;
use settings::{load_settings, save_settings, AppSettings, DEFAULT_USER_AGENT};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};

const SOUNDCLOUD_LABEL: &str = "soundcloud";
const SOUNDCLOUD_URL: &str = "https://soundcloud.com";

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PortStatus {
    app: &'static str,
    stage: &'static str,
    soundcloud_window: &'static str,
    bridge: &'static str,
    proxy: String,
    user_agent: String,
}

#[tauri::command]
fn get_port_status(app: AppHandle) -> PortStatus {
    let soundcloud_window = if app.get_webview_window(SOUNDCLOUD_LABEL).is_some() {
        "open"
    } else {
        "not opened"
    };

    let config = load_settings(&app);
    let proxy = match config.effective_proxy() {
        Some(url) => url,
        None => "direct (no proxy)".to_string(),
    };

    PortStatus {
        app: "running",
        stage: "milestone 0: feasibility shell",
        soundcloud_window,
        bridge: "not implemented",
        proxy,
        user_agent: config.effective_user_agent(),
    }
}

#[tauri::command]
fn get_settings(app: AppHandle) -> AppSettings {
    load_settings(&app)
}

#[tauri::command]
fn default_user_agent() -> &'static str {
    DEFAULT_USER_AGENT
}

/// Persists settings. The SoundCloud window must be reopened for proxy and
/// user agent changes to take effect, because both are set at creation time.
#[tauri::command]
fn update_settings(app: AppHandle, settings: AppSettings) -> Result<AppSettings, String> {
    if settings.proxy_enabled {
        validate_proxy(&settings.proxy_url)?;
    }
    save_settings(&app, &settings)?;
    Ok(settings)
}

fn validate_proxy(raw: &str) -> Result<url::Url, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err("Proxy URL is empty. Enter something like http://127.0.0.1:8080".into());
    }

    let parsed = url::Url::parse(trimmed)
        .map_err(|error| format!("Invalid proxy URL `{trimmed}`: {error}"))?;

    match parsed.scheme() {
        "http" | "socks5" => {}
        other => {
            return Err(format!(
                "Unsupported proxy scheme `{other}`. Use http:// or socks5://"
            ))
        }
    }

    if parsed.host_str().is_none() {
        return Err("Proxy URL has no host.".into());
    }
    if parsed.port().is_none() {
        return Err("Proxy URL has no port, e.g. http://127.0.0.1:8080".into());
    }

    Ok(parsed)
}

/// Destroys the SoundCloud window off the current call stack.
/// Doing it this way matters: when the page is blocked or hung, calling
/// `destroy()` directly inside the close event can leave the window on screen.
fn force_destroy(app: &AppHandle, label: &str) {
    let app = app.clone();
    let label = label.to_string();
    tauri::async_runtime::spawn(async move {
        if let Some(window) = app.get_webview_window(&label) {
            let _ = window.hide();
            let _ = window.destroy();
        }
    });
}

#[tauri::command]
fn close_soundcloud(app: AppHandle) {
    force_destroy(&app, SOUNDCLOUD_LABEL);
}

#[tauri::command]
fn open_soundcloud(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(SOUNDCLOUD_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        window.set_focus().map_err(|error| error.to_string())?;
        return Ok(());
    }

    let config = load_settings(&app);
    let url = url::Url::parse(SOUNDCLOUD_URL).map_err(|error| error.to_string())?;

    let mut builder = WebviewWindowBuilder::new(&app, SOUNDCLOUD_LABEL, WebviewUrl::External(url))
        .title("SoundCloud")
        .inner_size(1280.0, 820.0)
        .min_inner_size(900.0, 600.0)
        .resizable(true)
        .center()
        .user_agent(&config.effective_user_agent())
        // Keep the window usable while the page is still loading or blocked.
        .incognito(false)
        .focused(true);

    #[cfg(any(windows, target_os = "linux"))]
    if let Some(proxy) = config.effective_proxy() {
        let parsed = validate_proxy(&proxy)?;
        builder = builder.proxy_url(parsed);
    }

    builder.build().map_err(|error| error.to_string())?;

    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            get_port_status,
            get_settings,
            update_settings,
            default_user_agent,
            open_soundcloud,
            close_soundcloud
        ])
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle().clone();
                let label = window.label().to_string();

                // Always take over the close: a frozen WebView2 renderer can
                // swallow the default close and leave a black ghost window.
                api.prevent_close();

                if label == SOUNDCLOUD_LABEL {
                    force_destroy(&app, SOUNDCLOUD_LABEL);
                } else {
                    // Closing the control window shuts the whole app down,
                    // including a hung SoundCloud window.
                    force_destroy(&app, SOUNDCLOUD_LABEL);
                    tauri::async_runtime::spawn(async move {
                        tokio::time::sleep(std::time::Duration::from_millis(80)).await;
                        app.exit(0);
                    });
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running BetterSoundCloud Tauri 2");
}
