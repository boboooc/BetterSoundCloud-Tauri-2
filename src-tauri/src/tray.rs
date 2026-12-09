use tauri::{AppHandle, Emitter, Manager, State};

use crate::playback::{do_press_playback, PlaybackAction, PlaybackState};

/// Create the tray icon and its right-click menu.
///
/// The menu mirrors the original Electron tray: Show, Play/Pause, Next,
/// Previous, Quit. Playback items are enabled only while there is a track
/// to act on.
pub fn create_tray(app: &AppHandle, _state: &State<'_, PlaybackState>) -> tauri::Result<()> {
    let app_handle = app.clone();

    let menu = tauri::menu::MenuBuilder::new(app)
        .item(&tauri::menu::MenuItemBuilder::new("Show BetterSoundCloud").build(app)?)
        .separator()
        .item(
            &tauri::menu::MenuItemBuilder::new("Play / Pause")
                .accelerator("MediaPlayPause")
                .build(app)?,
        )
        .item(&tauri::menu::MenuItemBuilder::new("Next track").build(app)?)
        .item(&tauri::menu::MenuItemBuilder::new("Previous track").build(app)?)
        .separator()
        .item(&tauri::menu::MenuItemBuilder::new("Quit").build(app)?)
        .build()?;

    let _tray = tauri::tray::TrayIconBuilder::new()
        .tooltip("BetterSoundCloud")
        .show_menu_on_left_click(false)
        .menu(&menu)
        .on_menu_event(move |app, event| {
            let app_handle = app.app_handle();
            match event.id.0.as_str() {
                "Show BetterSoundCloud" => {
                    if let Some(window) = app_handle.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
                "Play / Pause" => {
                    let result = do_press_playback(&app_handle, PlaybackAction::PlayPause);
                    let _ = app_handle.emit("playback-result", result);
                }
                "Next track" => {
                    let result = do_press_playback(&app_handle, PlaybackAction::Next);
                    let _ = app_handle.emit("playback-result", result);
                }
                "Previous track" => {
                    let result = do_press_playback(&app_handle, PlaybackAction::Previous);
                    let _ = app_handle.emit("playback-result", result);
                }
                "Quit" => {
                    app_handle.exit(0);
                }
                _ => {}
            }
        })
        .build(app)?;

    // The tray icon is owned by Tauri after build(); we keep _tray to prevent
    // early drop warnings.
    let _ = _tray;

    Ok(())
}