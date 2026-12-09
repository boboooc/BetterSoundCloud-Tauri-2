# SoundCloud feasibility — Tauri 2 webview

Results of running the starter shell and the player-state bridge. Verified on this machine (Windows, Rust 1.100.1 + MSVC Build Tools).

## What works

- `npm install` completes (19 packages, 0 vulnerabilities).
- `npm run build` (tsc + vite) passes — frontend builds to `dist/`.
- `cargo build` passes — Rust backend compiles with the MSVC linker.
- `npm run tauri:dev` launches the app: Vite dev server on `http://127.0.0.1:1420/`, Tauri binary running.
- The `open_soundcloud` command creates a dedicated WebView2 window at `https://soundcloud.com` with a separate `soundcloud-profile` data directory, so login cookies persist across restarts.
- Proxy (http/socks5) and User-Agent are applied per SoundCloud window and persisted in `settings.json`.
- The SoundCloud window has its own capability (`capabilities/soundcloud.json`) granting only `core:default` — enough for `invoke('report_player_state', …)`, nothing more.

## Player-state bridge (Milestone 2)

- `src-tauri/src/player.rs` — pure Rust port of `src/shared/now-playing.ts` from the original app: `read_now_playing`, `clean_text`, `clock_to_seconds`, `track_length`, `track_link`, `track_url`, `artwork_url`. All input from the page is treated as hostile (capped lengths, https-only, soundcloud.com/sndcdn.com hosts only, `undefined`/`null` segments rejected).
- `SOUNDCLOUD_INIT_SCRIPT` — an IIFE injected into the SoundCloud webview before load. It observes `.playControls` with a `MutationObserver`, reads the player bar, and calls `invoke('report_player_state', …)` only when the serialized reading changes. It never writes to SoundCloud's DOM and leaks no globals.
- Commands: `report_player_state` (stores state, emits `player-state-changed`), `get_player_state` (current snapshot).
- Frontend `src/main.ts` — Now Playing panel (title, artist, time, state, liked, URL, artwork) subscribed to `player-state-changed` and seeded with `get_player_state`.

## What still needs runtime verification

The app builds and launches, but the following have not been exercised end-to-end on this machine:

1. Does the SoundCloud window open and load `https://soundcloud.com`?
2. Can you log in, and does the session survive a restart?
3. Does a normal public track play?
4. Does the Now Playing panel update (title, artist, elapsed, playing/paused, liked)?
5. Does a protected/DRM track play?

To test, run `npm run tauri:dev` and work through the checklist in the app's "Next check" panel.

## Main risk: protected tracks / Widevine

The original project uses a Castlabs Electron build with Widevine. Tauri 2 relies on platform webviews (WebView2 on Windows, WebKitGTK on Linux), and DRM/Widevine parity is not guaranteed across platforms. Protected SoundCloud tracks are the main technical risk of the port. Per `MIGRATION_PLAN.md`, no advanced features (plugins, equaliser, pitch, visualizer) should be ported before login + playback + protected-track behavior is recorded here for both Windows and Linux.

## Platform notes

- Windows: `open_soundcloud` is `async` because creating a webview window from a sync command deadlocks WebView2 (white page, then black).
- Linux: WebKitGTK system packages must be installed before running (see README).
- The same feasibility steps must be repeated on Windows and Linux — platform webviews are not equivalent.
