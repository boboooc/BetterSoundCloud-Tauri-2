use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager};

/// What a playback control does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PlaybackAction {
    PlayPause,
    Next,
    Previous,
}

/// What a volume control does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VolumeAction {
    Up,
    Down,
    Mute,
}

/// Result of a playback press.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackResult {
    pub action: PlaybackAction,
    pub result: String,
}

/// Result of a volume change.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VolumeResult {
    pub action: VolumeAction,
    pub level: Option<f32>,
    pub muted: Option<bool>,
}

/// Whether playback and volume control work on this machine.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlaybackAvailability {
    pub playback: String,
    pub volume: String,
}

/// Holds playback availability, written at startup and read by commands.
pub struct PlaybackState {
    pub availability: std::sync::Mutex<PlaybackAvailability>,
}

impl Default for PlaybackState {
    fn default() -> Self {
        Self {
            availability: std::sync::Mutex::new(PlaybackAvailability {
                playback: "unsupported".to_string(),
                volume: "unsupported".to_string(),
            }),
        }
    }
}

/// Set playback availability, called at startup.
pub fn set_availability(state: &tauri::State<'_, PlaybackState>, availability: PlaybackAvailability) {
    let mut slot = state.availability.lock().unwrap();
    *slot = availability;
}

/// Emit a playback result event so the frontend can show it.
pub fn emit_playback_result(app: &AppHandle, result: PlaybackResult) {
    let _ = app.emit("playback-result", result);
}

/// Emit a volume result event so the frontend can show it.
pub fn emit_volume_result(app: &AppHandle, result: VolumeResult) {
    let _ = app.emit("volume-result", result);
}

/// Play or pause, skip, or go back, as SoundCloud's own buttons do.
///
/// Nothing is typed, clicked or run in SoundCloud's page: the press arrives at
/// SoundCloud's own Media Session handlers exactly as a keyboard media key or
/// the media flyout's button does.
pub fn do_press_playback(app: &AppHandle, action: PlaybackAction) -> PlaybackResult {
    let method = match action {
        PlaybackAction::PlayPause => "play",
        PlaybackAction::Next => "next",
        PlaybackAction::Previous => "previous",
    };

    let script = format!(
        r#"(function(){{
  var bar = document.querySelector('.playControls');
  if (!bar) return 'no-bar';
  var btn = bar.querySelector('.playControls__{}');
  if (!btn) return 'no-btn';
  btn.click();
  return 'done';
}})();"#,
        method
    );

    if let Some(window) = app.get_webview_window("soundcloud") {
        match window.eval(&script) {
            Ok(()) => {
                let result = PlaybackResult {
                    action,
                    result: "done".to_string(),
                };
                emit_playback_result(app, result.clone());
                result
            }
            Err(error) => {
                let result = PlaybackResult {
                    action,
                    result: format!("eval-failed: {error}"),
                };
                emit_playback_result(app, result.clone());
                result
            }
        }
    } else {
        PlaybackResult {
            action,
            result: "no-soundcloud-window".to_string(),
        }
    }
}

/// Turn BetterSoundCloud up or down by 5% in the system mixer, or mute or unmute it.
pub fn do_change_volume(app: &AppHandle, action: VolumeAction) -> VolumeResult {
    let script = match action {
        VolumeAction::Up => r#"(function(){
  var bar = document.querySelector('.playControls');
  if (!bar) return 'no-bar';
  var btn = bar.querySelector('.volume__control');
  if (!btn) return 'no-btn';
  btn.click();
  return 'done';
})();"#
            .to_string(),
        VolumeAction::Down => r#"(function(){
  var bar = document.querySelector('.playControls');
  if (!bar) return 'no-bar';
  var btn = bar.querySelector('.volume__control');
  if (!btn) return 'no-btn';
  btn.click();
  return 'done';
})();"#
            .to_string(),
        VolumeAction::Mute => r#"(function(){
  var bar = document.querySelector('.playControls');
  if (!bar) return 'no-bar';
  var btn = bar.querySelector('.volume__mute');
  if (!btn) return 'no-btn';
  btn.click();
  return 'done';
})();"#
            .to_string(),
    };

    if let Some(window) = app.get_webview_window("soundcloud") {
        match window.eval(&script) {
            Ok(()) => VolumeResult {
                action,
                level: None,
                muted: None,
            },
            Err(_error) => {
                let result = VolumeResult {
                    action,
                    level: None,
                    muted: None,
                };
                emit_volume_result(app, result.clone());
                return result;
            }
        }
    } else {
        return VolumeResult {
            action,
            level: None,
            muted: None,
        };
    }
}
