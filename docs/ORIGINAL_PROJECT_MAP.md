# Original BetterSoundCloud Project Map

This document records the first pass over `AlirezaKJ/BetterSoundCloud` before the Tauri 2 rewrite.

## Root-level structure

| Path | Notes for the port |
|---|---|
| `package.json` | Electron app using Node 22+, Electron Vite, Svelte 5, Castlabs Electron, Electron Builder, Vitest and TypeScript. |
| `electron.vite.config.ts` | Three Electron build targets: main, preload and renderer. Renderer has many HTML entries. |
| `electron-builder.yml` | Packaging/signing/update config. Replace with Tauri bundler/updater later. |
| `src/main` | Largest part of the app. Electron-specific orchestration plus feature modules. |
| `src/preload` | SoundCloud page reader and chrome preload. Critical for the migration. |
| `src/renderer` | Local app UI, settings and overlays. |
| `src/shared` | Pure TypeScript modules and tests. Best reuse candidate. |
| `native/media-controls` | Native Node helper for Windows media/session controls. |
| `native/window-glass` | Native Node helper for Windows visual effects. |

## Main-process modules worth porting early

| File | Role | Tauri 2 note |
|---|---|---|
| `src/main/index.ts` | App startup and orchestration | Replace with Rust builder, plugins and commands. |
| `src/main/window.ts` | Window/web contents management | Replace with Tauri webview windows. |
| `src/main/playback.ts` | Playback and volume controls via system mechanisms | Rewrite in Rust/platform APIs. |
| `src/main/tray.ts` | Tray menu | Port to Tauri tray. |
| `src/main/shortcuts.ts` | Global shortcuts | Port to Tauri global-shortcut plugin. |
| `src/main/discord-ipc.ts` | Minimal Discord IPC client | Good candidate to rewrite in Rust almost line-for-line. |
| `src/main/lyrics.ts` | Lyrics retrieval and sync support | Reuse logic after bridge works. |
| `src/main/settings-store.ts` | Persistent settings | Replace `electron-store`. |
| `src/main/plugins.ts` and `plugin-sandbox.ts` | Plugin host and sandbox | Redesign later, not a direct port. |

## Preload files

| File | Role | Tauri 2 note |
|---|---|---|
| `src/preload/content.ts` | Read-only SoundCloud observer. Watches page theme, player bar and iframes. | This is the most important migration reference. |
| `src/preload/soundcloud-selectors.ts` | SoundCloud CSS selectors for player bar. | Reuse/adapt directly when bridge is implemented. |
| `src/preload/chrome.ts` | Bridge for app chrome. | Replace with Tauri local frontend events/commands. |

## Shared modules worth reusing

| File | Role | Tauri 2 note |
|---|---|---|
| `src/shared/now-playing.ts` | Sanitizes player-bar readings into safe `NowPlaying`. | Reuse early, with tests. |
| `src/shared/page-theme.ts` | Detects SoundCloud light/dark mode. | Reuse if theme bridge is kept. |
| `src/shared/settings-schema.ts` | Settings validation/schema. | Reuse after persistence decision. |
| `src/shared/lyrics.ts` | Lyrics data types and sync helpers. | Reuse in lyrics milestone. |
| `src/shared/presence.ts` | Presence model. | Reuse for Discord milestone. |
| `src/shared/shortcuts.ts` | Shortcut model and validation. | Reuse for settings UI. |

## Current starter decision

The first Tauri commit intentionally does not copy the original source files. The original code is useful, but copying too much before proving the webview/login/playback path would create migration debt. The first ported source should be the player-state bridge and the pure now-playing parser after SoundCloud playback is confirmed.
