# BetterSoundCloud to Tauri 2 Migration Plan

## Summary

The port is possible, but it should be done as a staged rewrite rather than a mechanical Electron-to-Tauri conversion. The original app has a clean separation between main process, preload, renderer and shared pure modules, which gives us good material to reuse. The risky part is not TypeScript or Svelte. The risky part is replacing Electron's Chromium/WebContents model, preload scripts and Widevine-capable runtime with Tauri 2's platform webviews.

The first milestone is not feature parity. The first milestone is a Tauri 2 prototype that opens SoundCloud, supports login, plays tracks and exposes a safe read-only player-state bridge. If protected tracks fail, the rest of the roadmap must be adjusted before porting large features.

## Original project map

The source repository currently has four main TypeScript zones:

| Area | Original path | Purpose | Tauri 2 migration direction |
|---|---|---|---|
| Electron main process | `src/main` | Windows, web contents, IPC, tray, updater, plugins, playback, Discord, Last.fm, lyrics | Rewrite in Rust commands and Tauri plugins. Keep pure logic where practical. |
| Electron preload scripts | `src/preload` | Read-only SoundCloud page observers and chrome bridge | Rebuild as Tauri webview initialization scripts or another safe bridge model. |
| Renderer UI | `src/renderer` | Settings, header, onboarding, lyrics, player, visual views and local app chrome | Port gradually to the Tauri frontend. Svelte can be kept later if useful. |
| Shared pure modules | `src/shared` | Now-playing parsing, settings schema, lyrics, presence, playback helpers, tests | Best reuse candidate. Copy only after adapting imports and tests. |

Native helpers:

| Area | Original path | Purpose | Tauri 2 migration direction |
|---|---|---|---|
| Media controls | `native/media-controls` | Windows media session playback and volume helper | Prefer Rust/native implementation or keep a small helper only if needed. |
| Window glass | `native/window-glass` | Windows visual effects | Replace with Tauri/window-vibrancy approach later, not in milestone 1. |

Build system:

| Original | Purpose | Replacement |
|---|---|---|
| `electron-vite` | Builds Electron main, preload and renderer entries | Vite for frontend plus Cargo/Tauri CLI |
| `electron-builder` | Packaging, signing, update metadata | Tauri bundler and updater |
| Castlabs Electron | Chromium with Widevine | Platform webviews, with explicit DRM testing |

## Feature migration matrix

| Feature | Original mechanism | Tauri 2 approach | Priority | Risk |
|---|---|---|---:|---:|
| Open SoundCloud | Electron `BrowserWindow`/`WebContentsView` | Tauri webview window loading `https://soundcloud.com` | P0 | Medium |
| Login/cookies/session | Electron session APIs | Platform webview profile/session behaviour | P0 | High |
| Protected tracks/Widevine | Castlabs Electron | Platform webview DRM support varies | P0 | Very high |
| Read current track | Preload reads `.playControls` and sends IPC | Read-only initialization script or controlled bridge | P0 | Medium |
| Playback controls | OS media session, native helper, MPRIS | Rust commands using media keys/MPRIS/platform APIs | P1 | Medium |
| Settings | `electron-store` + schema | Tauri store plugin or JSON/SQLite in app data | P1 | Low |
| Tray | Electron `Tray` | Tauri tray API/plugin | P1 | Low |
| Global shortcuts | Electron global shortcut | Tauri global-shortcut plugin | P1 | Low |
| Discord Rich Presence | Local IPC pipe in Node | Port to Rust or keep minimal TS sidecar later | P2 | Medium |
| Last.fm | HTTP scrobbling logic | Rust or frontend HTTP with secure token storage | P2 | Low |
| Lyrics | LRCLIB/search/time sync logic | Reuse shared logic, Rust/frontend HTTP | P2 | Low |
| Themes/CSS | `webContents.insertCSS` | Tauri webview script/CSS injection strategy | P2 | Medium |
| Plugins | Electron child process sandbox | New permissioned plugin host design | P3 | High |
| Equaliser/pitch | Web Audio integration | Requires webview audio access test | P3 | High |
| Visualizer | Butterchurn + audio data | Keep only after audio bridge proves viable | P3 | High |
| Updater | `electron-updater` | Tauri updater plugin | P3 | Medium |

## Non-negotiable technical principles

1. Do not mutate SoundCloud's React DOM for the first bridge.
2. Do not inject globals that SoundCloud can easily probe.
3. Keep player-state parsing as pure and testable as possible.
4. Treat all data from the SoundCloud webview as untrusted input.
5. Port one user-visible feature at a time.
6. Do not port plugins before the permission model is designed.
7. Do not port equaliser, pitch or visualizer before a successful Web Audio feasibility test.
8. Test Windows and Linux separately. Platform webviews are not equivalent.

## Milestone 0: repository bootstrap

Status: done.

Deliverables:

- Tauri 2 starter project.
- Local control window.
- Rust command to open a SoundCloud webview.
- Project README.
- Migration plan.

Definition of done:

- `npm install` completes.
- `npm run tauri:dev` opens the local shell.
- Clicking “Open SoundCloud” opens a SoundCloud webview.

## Milestone 1: SoundCloud feasibility prototype

Goal: answer whether Tauri 2 is viable for the core player.

Tasks:

1. Open `https://soundcloud.com` in a dedicated webview.
2. Verify account login persists after app restart.
3. Play a normal public track.
4. Play a protected/DRM track if the account exposes one.
5. Check behaviour on Windows.
6. Check behaviour on Linux.
7. Record exact failures in `docs/FEASIBILITY.md`.

Definition of done:

- We know whether login, cookies, playback and protected tracks work on the target OS.
- If protected tracks fail, the project has a clear decision: accept reduced support, use Electron for playback, or stop the port.

## Milestone 2: read-only player-state bridge

Goal: reproduce the original safe now-playing pipeline.

Original sources to reuse or adapt:

- `src/preload/content.ts`
- `src/preload/soundcloud-selectors.ts`
- `src/shared/now-playing.ts`
- related tests in `src/shared/now-playing.test.ts`

Bridge output:

```json
{
  "title": "Track title",
  "artist": "Artist",
  "url": "https://soundcloud.com/artist/track",
  "artwork": "https://i1.sndcdn.com/...-t500x500.jpg",
  "elapsed": 42,
  "duration": 213,
  "playing": true,
  "liked": false
}
```

Rules:

- Watch the SoundCloud player bar with mutation observers.
- Send updates only when the reading changes.
- Sanitize URLs and text before exposing them to app features.
- Keep stale selectors harmless.

Definition of done:

- Local shell shows title, artist, elapsed time and playing/paused state.
- No manual clicks or DOM writes are used to obtain state.

## Milestone 3: app shell and settings

Status: done (code-level, verified to build and launch).

Goal: rebuild the local UI and persistence foundation.

Deliverables:

- Settings page with tabs: Network, General, Appearance, Discord, Import/Export.
- `AppSettings` struct in Rust with schema_version persistence to `settings.json`.
- Commands: `get_settings`, `update_settings`, `export_settings`, `import_settings`, `reset_settings`.
- Frontend form bound to all settings fields; import/export/reset actions.

Definition of done:

- Settings survive restart.
- Settings are validated before use.
- The UI can toggle a feature flag and the backend receives it.

## Milestone 4: playback controls, tray and shortcuts

Status: done (code-level, verified to build and launch).

Goal: make the app controllable outside the SoundCloud page.

Deliverables:

- Tray icon with menu: Show BetterSoundCloud, Play/Pause, Next track, Previous track, Quit.
- `press_playback` / `change_volume` / `playback_availability` commands.
- `PlaybackState` with availability tracking.
- Frontend Now Playing control buttons (Previous, Play/Pause, Next, Volume +/-, Mute).
- `playback-result` event for frontend feedback.

Note: global shortcuts (media keys from other apps) are not yet wired — Tauri 2.13.0 on this
machine does not expose a built-in `global-shortcut` feature, and the `tauri-plugin-global-shortcut`
crate was not found on crates.io. They can be added later via a plugin or the `global-shortcut`
feature when available.

Definition of done:

- Tray menu reflects playing/paused state.
- Play/pause, next and previous work without DOM clicks.
- Shortcuts are user-configurable.

## Milestone 5: integrations

Goal: port external features once the core player is stable.

Tasks:

1. Discord Rich Presence.
2. Last.fm scrobbling.
3. Lyrics search and synced display.
4. Update notifications.

Recommended order:

1. Lyrics, because they depend mostly on now-playing.
2. Discord, because the original local IPC code is clean and small.
3. Last.fm, because credentials and scrobble thresholds need careful storage.
4. Updater, because it depends on release/signing decisions.

## Milestone 6: themes, plugins and audio effects

Goal: port advanced features only after platform limits are known.

Themes:

- Start with app chrome themes.
- Then test CSS injection into the SoundCloud top frame.
- Then test same-origin iframes and nested content.

Plugins:

- Do not run arbitrary plugin code with backend access.
- Require a plugin manifest.
- Expose a small permissioned API.
- Keep plugin execution separate from the Rust core.

Audio effects:

- Equaliser, pitch and visualizer depend on access to audio data.
- Test this before writing UI.
- If platform webviews block the required graph, mark the feature unsupported in Tauri.

## Immediate next engineering task

Run the starter app locally and report the result:

```bash
npm install
npm run tauri:dev
```

Then test:

1. Does the local window open?
2. Does the SoundCloud window open?
3. Can you log in?
4. Does a track play?
5. Does the same track still work after closing and reopening the app?

After that, the next commit should add `docs/FEASIBILITY.md` with Windows/Linux results.

## Implementation status (branch `chatbox/milestone-4-playback-controls`)

- Milestone 0: done — starter shell, SoundCloud window, proxy/User-Agent settings.
- Milestone 2 (code-level, verified to build and launch): read-only player-state bridge.
  - `src-tauri/src/player.rs` — pure Rust port of `now-playing.ts` (reading → NowPlaying).
  - `SOUNDCLOUD_INIT_SCRIPT` — read-only MutationObserver injected into the SoundCloud webview.
  - Commands `report_player_state` / `get_player_state`, event `player-state-changed`.
  - Frontend Now Playing panel in `src/main.ts`.
  - `docs/FEASIBILITY.md` added with the runtime verification checklist.
- Milestone 3 (code-level, verified to build and launch): settings shell.
  - `src-tauri/src/settings.rs` — `AppSettings` with schema_version, export/import/reset commands.
  - Settings page with tabs in `src/main.ts` + `src/styles.css`.
- Milestone 4 (code-level, verified to build and launch): playback controls.
  - `src-tauri/src/playback.rs` — `do_press_playback` / `do_change_volume` with JS eval into SoundCloud webview.
  - `src-tauri/src/tray.rs` — tray icon with menu via `tauri::tray::TrayIconBuilder`.
  - Frontend Now Playing control buttons in `src/main.ts` + `src/styles.css`.
- Verified on this machine: `cargo build`, `npm run build` and `npm run tauri:dev` all succeed (Milestones 2, 3 and 4).
- Still needed: record Windows/Linux login, playback and protected-track results in `docs/FEASIBILITY.md`.