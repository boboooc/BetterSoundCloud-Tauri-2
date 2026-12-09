# BetterSoundCloud Tauri 2

A Tauri 2 rewrite experiment for [BetterSoundCloud](https://github.com/AlirezaKJ/BetterSoundCloud).

This repository starts from a clean Tauri 2 shell instead of copying the Electron app directly. The goal is to port features one by one while keeping the SoundCloud page isolated and avoiding unsafe DOM mutation.

## Current status

- Tauri 2 starter app is in place.
- The local control window can open a separate SoundCloud webview.
- Milestone 2 (code-level): read-only player-state bridge — the SoundCloud webview reports the player bar (title, artist, time, playing, liked, artwork, URL) via `invoke` without touching SoundCloud's DOM; the local shell shows it in a Now Playing panel.
- Milestone 3 (code-level): settings shell — Settings page with tabs (Network, General, Appearance, Discord, Import/Export), schema_version persistence, export/import/reset commands.
- Milestone 4 (code-level): playback controls — tray icon with menu (Show, Play/Pause, Next, Previous, Quit), press_playback/change_volume/playback_availability commands, Now Playing control buttons in the frontend.
- No Electron code has been copied yet.
- Feature parity is not expected in the first milestones.

> Verified on this machine: `cargo build`, `npm run build` and `npm run tauri:dev` all succeed. See `docs/FEASIBILITY.md` for the runtime verification checklist.

## Why not a direct copy

The original app is built around Electron, Electron preloads, Electron IPC, WebContentsView, electron-builder, Castlabs Electron with Widevine support, and native Node helpers. Tauri 2 has a different process model:

- system webviews instead of bundled Chromium;
- Rust backend commands instead of Electron main APIs;
- capabilities and permissions instead of unrestricted IPC;
- different behaviour on Windows, macOS and Linux;
- no guaranteed Widevine parity across platforms.

Because of that, this port should be treated as a rewrite with reused product logic, selectors, tests and UI ideas.

## Quick start

```bash
npm install
npm run tauri:dev
```

Build:

```bash
npm run tauri:build
```

On Linux, install the system packages required by Tauri/WebKitGTK before running the app.

## Repository layout

```text
src/                  Local Tauri frontend shell
src-tauri/            Rust backend and Tauri config
docs/                 Migration notes and project map
MIGRATION_PLAN.md     Porting roadmap
```

## First milestones

1. Verify that `https://soundcloud.com` loads and login works inside the Tauri webview.
2. Verify playback for normal and protected tracks on Windows and Linux.
3. Add a read-only player-state bridge for title, artist, URL, artwork, elapsed time and playing state.
4. Port settings storage and the local UI shell.
5. Port tray, global shortcuts, Discord presence, Last.fm and lyrics.
6. Re-evaluate plugins, equaliser, pitch and visualiser after Web Audio tests.

## Important risk

The original project uses a Castlabs Electron build with Widevine support. Tauri 2 relies on platform webviews, so DRM/protected SoundCloud tracks are the main technical risk. Do not spend time porting advanced features before the DRM and login prototype is tested.