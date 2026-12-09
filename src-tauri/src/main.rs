#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod player;
mod settings;
mod playback;
mod tray;

use player::{read_now_playing, PlayerState, SOUNDCLOUD_INIT_SCRIPT};
use playback::{
    do_change_volume, do_press_playback, PlaybackAction, PlaybackResult, PlaybackState,
};
use serde::Serialize;
use settings::{
    export_settings, import_settings, load_settings, reset_settings, save_settings, AppSettings,
    DEFAULT_USER_AGENT,
};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder, WindowEvent};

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
    let proxy = config
        .effective_proxy()
        .unwrap_or_else(|| "direct (no proxy)".to_string());

    PortStatus {
        app: "running",
        stage: "milestone 4: playback controls shell",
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

/// Persists settings. Proxy and User-Agent are applied when the SoundCloud
/// window is created, so the window has to be reopened after saving.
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
        return Err("Proxy URL is empty. Example: http://127.0.0.1:8080".into());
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
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(
            "Proxy login/password is not supported by WebView2 here. Use a local proxy client \
             (v2rayN, Clash, Hiddify, etc.) without auth and point it at 127.0.0.1."
                .into(),
        );
    }

    Ok(parsed)
}

/// Destroys a window off the current call stack. When the page is hung,
/// destroying it inside the close event can leave a black ghost window.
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

/// The webview calls this whenever the player bar reading changes.
#[tauri::command]
async fn report_player_state(
    app: AppHandle,
    state: State<'_, PlayerState>,
    reading: player::PlayerReading,
) -> Result<(), String> {
    let now = read_now_playing(&reading);
    {
        let mut slot = state.0.lock().map_err(|error| error.to_string())?;
        *slot = now.clone();
    }
    if let Some(ref np) = now {
        let _ = app.emit("player-state-changed", np);
    }
    Ok(())
}

/// The local shell polls this to learn what is playing right now.
#[tauri::command]
async fn get_player_state(
    state: State<'_, PlayerState>,
) -> Result<Option<player::NowPlaying>, String> {
    let slot = state.0.lock().map_err(|error| error.to_string())?;
    Ok(slot.clone())
}

/// Play or pause, skip, or go back, as SoundCloud's own buttons do.
#[tauri::command]
fn press_playback(
    app: AppHandle,
    state: State<'_, PlaybackState>,
    action: PlaybackAction,
) -> Result<PlaybackResult, String> {
    let availability = {
        let slot = state
            .availability
            .lock()
            .map_err(|error| error.to_string())?;
        slot.clone()
    };

    if availability.playback != "ready" {
        return Ok(PlaybackResult {
            action,
            result: "unsupported".to_string(),
        });
    }

    Ok(do_press_playback(&app, action))
}

/// Turn BetterSoundCloud up or down by 5% in the system mixer, or mute or unmute it.
#[tauri::command]
fn change_volume(
    app: AppHandle,
    state: State<'_, PlaybackState>,
    action: playback::VolumeAction,
) -> Result<playback::VolumeResult, String> {
    let availability = {
        let slot = state
            .availability
            .lock()
            .map_err(|error| error.to_string())?;
        slot.clone()
    };

    if availability.volume != "ready" {
        return Ok(playback::VolumeResult {
            action,
            level: None,
            muted: None,
        });
    }

    Ok(do_change_volume(&app, action))
}

/// What the playback and volume keys can do here.
#[tauri::command]
fn playback_availability(state: State<'_, PlaybackState>) -> playback::PlaybackAvailability {
    state.availability.lock().unwrap().clone()
}

/// MUST be async: on Windows, creating a webview window from a synchronous
/// command deadlocks WebView2 (white page, then black, window cannot be closed).
#[tauri::command]
async fn open_soundcloud(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window(SOUNDCLOUD_LABEL) {
        let _ = window.show();
        let _ = window.unminimize();
        window.set_focus().map_err(|error| error.to_string())?;
        return Ok(());
    }

    let config = load_settings(&app);
    let url = url::Url::parse(SOUNDCLOUD_URL).map_err(|error| error.to_string())?;

    // Separate WebView2 profile for SoundCloud, so the proxy browser args do not
    // clash with the main window's WebView2 environment. Login cookies persist here.
    let profile_dir = app
        .path()
        .app_local_data_dir()
        .map_err(|error| error.to_string())?
        .join("soundcloud-profile");
    std::fs::create_dir_all(&profile_dir).map_err(|error| error.to_string())?;

    #[allow(unused_mut)]
    let mut builder = WebviewWindowBuilder::new(&app, SOUNDCLOUD_LABEL, WebviewUrl::External(url))
        .title("SoundCloud")
        .inner_size(1280.0, 820.0)
        .min_inner_size(900.0, 600.0)
        .resizable(true)
        .center()
        .focused(true)
        .data_directory(profile_dir)
        .user_agent(&config.effective_user_agent())
        .initialization_script(SOUNDCLOUD_INIT_SCRIPT);

    #[cfg(any(windows, target_os = "linux"))]
    {
        if let Some(proxy) = config.effective_proxy() {
            builder = builder.proxy_url(validate_proxy(&proxy)?);
        }
    }

    builder.build().map_err(|error| error.to_string())?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(PlayerState::default())
        .manage(PlaybackState::default())
        .invoke_handler(tauri::generate_handler![
            get_port_status,
            get_settings,
            update_settings,
            export_settings,
            import_settings,
            reset_settings,
            default_user_agent,
            open_soundcloud,
            close_soundcloud,
            press_playback,
            change_volume,
            playback_availability,
            report_player_state,
            get_player_state
        ])
        .setup(|app| {
            let state = app.state::<PlaybackState>();
            tray::create_tray(app.app_handle(), &state)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let app = window.app_handle().clone();
                let label = window.label().to_string();

                // Always take over closing; a frozen renderer can swallow it.
                api.prevent_close();

                if label == SOUNDCLOUD_LABEL {
                    force_destroy(&app, SOUNDCLOUD_LABEL);
                } else {
                    // Closing the main window quits the app, hung SoundCloud included.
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