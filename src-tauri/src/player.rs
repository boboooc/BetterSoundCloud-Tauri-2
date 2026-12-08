use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::{AppHandle, EventEmitter, State};
use url::Url;

const MAX_TITLE: usize = 300;
const MAX_ARTIST: usize = 200;
const MAX_URL: usize = 2048;
/** Ten hours. Longer than any real upload, so anything past it is a misread. */
const MAX_SECONDS: u64 = 10 * 60 * 60;

/// Raw text and flags from SoundCloud's player bar, exactly as the webview reads them.
/// Treated as hostile input: every field is optional and may be garbage.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayerReading {
    pub title: Option<String>,
    pub artwork_label: Option<String>,
    pub artist: Option<String>,
    pub href: Option<String>,
    pub artwork_href: Option<String>,
    pub uploader_href: Option<String>,
    pub artwork_style: Option<String>,
    pub elapsed: Option<String>,
    pub duration: Option<String>,
    pub seek_bar_max: Option<String>,
    pub playing: Option<bool>,
    pub liked: Option<bool>,
}

/// A track, cleaned up and ready for anything that wants to show or report it.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub title: String,
    pub artist: String,
    /// The track's page, `https://soundcloud.com/artist/track`, with no query.
    pub url: String,
    /// The artwork at 500×500 on SoundCloud's image host. Empty if there is none.
    pub artwork: String,
    /// Whole seconds. 0 if unreadable.
    pub elapsed: u64,
    /// Whole seconds. 0 if unreadable.
    pub duration: u64,
    pub playing: bool,
    pub liked: bool,
}

/// Holds the last known now-playing state, written by the SoundCloud webview
/// and read by the local control window.
pub struct PlayerState(pub Mutex<Option<NowPlaying>>);

impl Default for PlayerState {
    fn default() -> Self {
        Self(Mutex::new(None))
    }
}

/// The webview calls this whenever the player bar reading changes.
#[tauri::command]
async fn report_player_state(
    app: AppHandle,
    state: State<'_, PlayerState>,
    reading: PlayerReading,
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
async fn get_player_state(state: State<'_, PlayerState>) -> Result<Option<NowPlaying>, String> {
    let slot = state.0.lock().map_err(|error| error.to_string())?;
    Ok(slot.clone())
}

/* ---------------------------------------------------------------------------
 * Pure parsing, ported from src/shared/now-playing.ts of the original app.
 * Every judgement call lives here so the webview stays a plain reader.
 * ------------------------------------------------------------------------- */

/// Turn a reading from the page into a track, or None when nothing is loaded.
pub fn read_now_playing(input: &PlayerReading) -> Option<NowPlaying> {
    let title =
        clean_text(&input.title, MAX_TITLE).or_else(|| clean_text(&input.artwork_label, MAX_TITLE));
    let title = if title.is_empty() {
        return None;
    } else {
        title
    };
    let elapsed = clock_to_seconds(&input.elapsed);
    Some(NowPlaying {
        title,
        artist: clean_text(&input.artist, MAX_ARTIST),
        url: track_link(input),
        artwork: artwork_url(&input.artwork_style),
        elapsed,
        duration: track_length(input, elapsed),
        playing: input.playing.unwrap_or(false),
        liked: input.liked.unwrap_or(false),
    })
}

/// A string fit to show: control characters become spaces, the ends are trimmed,
/// and it is capped at `max_length` characters. Anything that is not a string becomes ''.
fn clean_text(value: &Option<String>, max_length: usize) -> String {
    let value = value.as_deref().unwrap_or("");
    let printable: String = value
        .chars()
        .map(|c| if is_control_character(c) { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string();
    printable.chars().take(max_length).collect()
}

fn is_control_character(c: char) -> bool {
    let code = c as u32;
    code < 32 || code == 127
}

/// The track's page, from the best of the player bar's three links: the title's,
/// then the artwork's, and when both are broken, the uploader's page joined to
/// the rest of the title's.
fn track_link(raw: &PlayerReading) -> String {
    track_url(&raw.href)
        .or_else(|| track_url(&raw.artwork_href))
        .or_else(|| join_uploader(&raw.uploader_href, &raw.href))
        .unwrap_or_default()
}

/// The track's page, without the `?in=…` query SoundCloud adds. '' for anything
/// not on soundcloud.com, and for a link SoundCloud built from a missing value.
fn track_url(value: &Option<String>) -> String {
    let url = parse_https_url(value)?;
    if !is_on_host(&url, "soundcloud.com") {
        return String::new();
    }
    let segments: Vec<&str> = url.path().split('/').collect();
    if segments.iter().any(|s| *s == "undefined" || *s == "null") {
        return String::new();
    }
    let mut u = url.clone();
    u.set_query(None);
    u.set_fragment(None);
    u.to_string()
}

/// `https://soundcloud.com/<uploader>/<the rest>`, from a track link missing only
/// its first part and the uploader's own link. '' unless both are plain addresses.
fn join_uploader(uploader_href: &Option<String>, broken_href: &Option<String>) -> String {
    let uploader = parse_https_url(uploader_href)?;
    let broken = parse_https_url(broken_href)?;
    if !is_on_host(&uploader, "soundcloud.com") || !is_on_host(&broken, "soundcloud.com") {
        return String::new();
    }
    let user: Vec<&str> = uploader
        .path()
        .split('/')
        .filter(|s| !s.is_empty())
        .collect();
    let broken_parts: Vec<&str> = broken.path().split('/').filter(|s| !s.is_empty()).collect();
    let (first, rest) = broken_parts.split_first()?;
    if user.len() != 1 {
        return String::new();
    }
    if *first != "undefined" && *first != "null" {
        return String::new();
    }
    if rest.is_empty() {
        return String::new();
    }
    let parts: Vec<&str> = [user.as_slice(), rest].concat();
    let sound = parts
        .iter()
        .all(|p| is_permalink(p) && *p != "undefined" && *p != "null");
    if sound {
        format!("https://soundcloud.com/{}", parts.join("/"))
    } else {
        String::new()
    }
}

/// A SoundCloud permalink: what its user and track addresses are made of.
fn is_permalink(part: &str) -> bool {
    !part.is_empty()
        && part
            .bytes()
            .all(|b| matches!(b, b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_'))
}

/// The artwork URL out of an inline `background-image`, at 500×500.
/// Only SoundCloud's image host is accepted.
fn artwork_url(value: &Option<String>) -> String {
    let value = value.as_deref().unwrap_or("");
    if value.is_empty() {
        return String::new();
    }
    let inner = match capture_url_in_css(value) {
        Some(inner) => inner,
        None => return String::new(),
    };
    let url = match parse_https_url(&Some(inner.to_string())) {
        Some(url) => url,
        None => return String::new(),
    };
    if !is_on_host(&url, "sndcdn.com") {
        return String::new();
    }
    let mut u = url.clone();
    let new_path = resize_artwork_pathname(u.path());
    u.set_path(&new_path);
    u.to_string()
}

/// `url("https://…")`, `url('…')` or `url(…)`. Returns the inner URL without quotes.
fn capture_url_in_css(value: &str) -> Option<String> {
    let start = value.find("url(")?;
    let after = &value[start + 4..];
    let trimmed = after.trim_start();
    let (rest, quote) = match trimmed.as_bytes().first() {
        Some(b'"') | Some(b'\'') => (&trimmed[1..], trimmed.as_bytes()[0] as char),
        _ => (trimmed, '\0'),
    };
    let end = if quote == '\0' {
        rest.find(')')?
    } else {
        rest.find(quote)?
    };
    Some(rest[..end].trim().to_string())
}

/// SoundCloud's clock text in whole seconds: `3:33` is 213, `1:02:03` is 3723.
/// Anything else is 0.
fn clock_to_seconds(value: &Option<String>) -> u64 {
    clock_to_seconds_str(value.as_deref().unwrap_or(""))
}

fn clock_to_seconds_str(text: &str) -> u64 {
    let text = text.trim();
    if text.is_empty() {
        return 0;
    }
    let parts: Vec<&str> = text.split(':').collect();
    if parts.len() != 2 && parts.len() != 3 {
        return 0;
    }
    if !parts
        .iter()
        .all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
    {
        return 0;
    }
    if parts[0].len() > 3 {
        return 0;
    }
    if parts.iter().skip(1).any(|p| p.len() != 2) {
        return 0;
    }
    let mut seconds = 0u64;
    for part in &parts {
        let n: u64 = part.parse().unwrap_or(0);
        seconds = seconds.checked_mul(60)?.checked_add(n)?;
    }
    if seconds > MAX_SECONDS {
        return 0;
    }
    seconds
}

/// The track's length in whole seconds, 0 if it cannot be read.
fn track_length(raw: &PlayerReading, elapsed: u64) -> u64 {
    whole_seconds(&raw.seek_bar_max)
        .or_else(|| length_from_clock(&raw.duration, elapsed))
        .unwrap_or(0)
}

/// A plain count of seconds, `213`. Anything else, or an implausibly long time, is 0.
fn whole_seconds(value: &Option<String>) -> Option<u64> {
    let text = value.as_deref().unwrap_or("").trim();
    if text.is_empty() || text.len() > 6 {
        return None;
    }
    if !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let seconds: u64 = text.parse().unwrap_or(0);
    if seconds > MAX_SECONDS {
        None
    } else {
        Some(seconds)
    }
}

/// The length from SoundCloud's clock: `3:33` as it is, and `-2:28`, the time left,
/// added to the time passed. A countdown that cannot be read is 0.
fn length_from_clock(value: &Option<String>, elapsed: u64) -> Option<u64> {
    let text = value.as_deref().unwrap_or("").trim();
    if text.is_empty() {
        return None;
    }
    if !text.starts_with('-') {
        return Some(clock_to_seconds_str(text));
    }
    let left = clock_to_seconds_str(&text[1..]);
    if left == 0 {
        return None;
    }
    let length = elapsed.checked_add(left)?;
    if length > MAX_SECONDS {
        None
    } else {
        Some(length)
    }
}

fn parse_https_url(value: &Option<String>) -> Option<Url> {
    let value = value.as_deref()?;
    if value.len() > MAX_URL {
        return None;
    }
    let url = Url::parse(value).ok()?;
    if url.scheme() != "https" {
        return None;
    }
    Some(url)
}

fn is_on_host(url: &Url, host: &str) -> bool {
    url.host_str() == Some(host)
        || url
            .host_str()
            .is_some_and(|h| h.ends_with(&format!(".{host}")))
}

/// Replace the first `-t<digits>x<digits>.` in a pathname with `-t500x500.`.
fn resize_artwork_pathname(pathname: &str) -> String {
    let bytes = pathname.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'-' && bytes[i + 1] == b't' {
            let mut j = i + 2;
            while j < bytes.len() && bytes[j].is_ascii_digit() {
                j += 1;
            }
            if j > i + 2 && j < bytes.len() && bytes[j] == b'x' {
                let mut k = j + 1;
                while k < bytes.len() && bytes[k].is_ascii_digit() {
                    k += 1;
                }
                if k > j + 1 && k < bytes.len() && bytes[k] == b'.' {
                    let mut result = String::with_capacity(pathname.len() + 8);
                    result.push_str(&pathname[..i]);
                    result.push_str("-t500x500.");
                    result.push_str(&pathname[k + 1..]);
                    return result;
                }
            }
        }
        i += 1;
    }
    pathname.to_string()
}

/// Initialization script injected into the SoundCloud webview before the page loads.
/// Read-only: it only observes the player bar and reports changes via `invoke`.
/// It leaks no globals and never touches SoundCloud's DOM.
pub const SOUNDCLOUD_INIT_SCRIPT: &str = r#"(function(){
  'use strict';
  var BAR = '.playControls';
  var SEL = {
    playButton: '.playControls__play',
    playingClass: 'playing',
    titleLink: '.playbackSoundBadge__titleLink',
    artist: '.playbackSoundBadge__lightLink',
    artworkLink: '.playbackSoundBadge__avatar',
    artwork: '.playbackSoundBadge__avatar .image__lightOutline span',
    elapsed: '.playbackTimeline__timePassed span:last-child',
    duration: '.playbackTimeline__duration span:last-child',
    seekBar: '.playbackTimeline__progressWrapper',
    likeButton: '.playbackSoundBadge__like',
    likedClass: 'sc-button-selected'
  };
  function text(el){ return el ? (el.textContent || '').trim() : ''; }
  function hasClass(el, cls){ return el ? el.classList.contains(cls) : false; }
  function href(el){ return el && el.href ? el.href : ''; }
  function readBar(bar){
    var titleLink = bar.querySelector(SEL.titleLink);
    var artwork = bar.querySelector(SEL.artwork);
    var seek = bar.querySelector(SEL.seekBar);
    return {
      title: titleLink ? (titleLink.getAttribute('title') || '') : '',
      artworkLabel: artwork ? (artwork.getAttribute('aria-label') || '') : '',
      artist: text(bar.querySelector(SEL.artist)),
      href: href(bar.querySelector(SEL.titleLink)),
      artworkHref: href(bar.querySelector(SEL.artworkLink)),
      uploaderHref: href(bar.querySelector(SEL.artist)),
      artworkStyle: artwork ? (artwork.style.backgroundImage || '') : '',
      elapsed: text(bar.querySelector(SEL.elapsed)),
      duration: text(bar.querySelector(SEL.duration)),
      seekBarMax: seek ? (seek.getAttribute('aria-valuemax') || '') : '',
      playing: hasClass(bar.querySelector(SEL.playButton), SEL.playingClass),
      liked: hasClass(bar.querySelector(SEL.likeButton), SEL.likedClass)
    };
  }
  var last = '';
  var tauri = window.__TAURI__;
  function send(reading){
    if (!tauri || !tauri.core || !tauri.core.invoke) return;
    tauri.core.invoke('report_player_state', { reading: reading });
  }
  function watch(bar){
    function tick(){
      var r = readBar(bar);
      var s = JSON.stringify(r);
      if (s !== last){ last = s; send(r); }
    }
    tick();
    try{
      var obs = new MutationObserver(tick);
      obs.observe(bar, { subtree: true, childList: true, characterData: true, attributes: true });
    } catch(e){}
  }
  function start(){
    var found = document.querySelector(BAR);
    if (found){ watch(found); return; }
    try{
      var obs = new MutationObserver(function(){
        var f = document.querySelector(BAR);
        if (f){ obs.disconnect(); watch(f); }
      });
      obs.observe(document.body, { childList: true, subtree: true });
    } catch(e){}
  }
  if (document.readyState === 'loading'){
    document.addEventListener('DOMContentLoaded', start, { once: true });
  } else {
    start();
  }
})();"#;
