use serde::Serialize;
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PortStatus {
    app: &'static str,
    stage: &'static str,
    soundcloud_window: &'static str,
    bridge: &'static str,
}

#[tauri::command]
fn get_port_status(app: tauri::AppHandle) -> PortStatus {
    let soundcloud_window = if app.get_webview_window("soundcloud").is_some() {
        "open"
    } else {
        "not opened"
    };

    PortStatus {
        app: "running",
        stage: "milestone 0: feasibility shell",
        soundcloud_window,
        bridge: "not implemented",
    }
}

#[tauri::command]
fn open_soundcloud(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_webview_window("soundcloud") {
        window.set_focus().map_err(|error| error.to_string())?;
        return Ok(());
    }

    let url = url::Url::parse("https://soundcloud.com").map_err(|error| error.to_string())?;

    WebviewWindowBuilder::new(&app, "soundcloud", WebviewUrl::External(url))
        .title("SoundCloud")
        .inner_size(1280.0, 820.0)
        .resizable(true)
        .center()
        .build()
        .map_err(|error| error.to_string())?;

    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![get_port_status, open_soundcloud])
        .run(tauri::generate_context!())
        .expect("error while running BetterSoundCloud Tauri 2");
}
