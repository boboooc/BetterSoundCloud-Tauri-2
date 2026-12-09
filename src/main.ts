import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import './styles.css'

type PortStatus = {
  app: string
  stage: string
  soundcloudWindow: string
  bridge: string
  proxy: string
  userAgent: string
}

type AppSettings = {
  proxyUrl: string
  proxyEnabled: boolean
  userAgent: string
  startupUrl: string
  minimizeToTray: boolean
  checkForUpdates: boolean
  colorScheme: string
  hideMenuBar: boolean
  autoHideHeader: boolean
  zoomFactor: number
  fullWidthLayout: boolean
  minimalNavigation: boolean
  theme: string
  background: string
  backgroundBlur: number
  backgroundStrength: number
  glass: boolean
  glassTint: number
  discordEnabled: boolean
  discordShowWhenPaused: boolean
}

type NowPlaying = {
  title: string
  artist: string
  url: string
  artwork: string
  elapsed: number
  duration: number
  playing: boolean
  liked: boolean
}

const app = document.querySelector<HTMLDivElement>('#app')

if (!app) {
  throw new Error('Missing #app root')
}

app.innerHTML = `
  <section class="shell">
    <p class="eyebrow">Tauri 2 rewrite prototype</p>
    <h1>BetterSoundCloud Tauri 2</h1>
    <p class="lead">
      Clean starter shell for the rewrite. First goal: prove that SoundCloud login,
      playback and protected tracks work inside a Tauri webview.
    </p>

    <div class="actions">
      <button id="open-soundcloud" type="button">Open SoundCloud</button>
      <button id="close-soundcloud" type="button" class="secondary">Force close SoundCloud</button>
      <button id="refresh-status" type="button" class="secondary">Refresh status</button>
    </div>

    <dl class="status" id="status">
      <div><dt>App</dt><dd>Loading…</dd></div>
      <div><dt>Stage</dt><dd>Loading…</dd></div>
      <div><dt>SoundCloud window</dt><dd>Loading…</dd></div>
      <div><dt>Bridge</dt><dd>Loading…</dd></div>
    </dl>

    <section class="panel">
      <h2>Now Playing</h2>
      <dl class="now-playing" id="now-playing">
        <div><dt>Track</dt><dd id="np-title">—</dd></div>
        <div><dt>Artist</dt><dd id="np-artist">—</dd></div>
        <div><dt>Time</dt><dd id="np-time"><span id="np-elapsed">0:00</span> / <span id="np-duration">0:00</span></dd></div>
        <div><dt>State</dt><dd id="np-state">Stopped</dd></div>
        <div><dt>Liked</dt><dd id="np-liked">No</dd></div>
        <div class="wide"><dt>URL</dt><dd id="np-url" class="mono">—</dd></div>
        <div class="wide"><dt>Artwork</dt><dd id="np-artwork-wrap"></dd></div>
      </dl>
      <div class="np-controls">
        <button id="np-previous" type="button" class="np-btn secondary">Previous</button>
        <button id="np-play-pause" type="button" class="np-btn">Play / Pause</button>
        <button id="np-next" type="button" class="np-btn secondary">Next</button>
        <button id="np-volume-up" type="button" class="np-btn secondary">Volume +</button>
        <button id="np-volume-down" type="button" class="np-btn secondary">Volume -</button>
        <button id="np-volume-mute" type="button" class="np-btn secondary">Mute</button>
      </div>
      <p id="np-hint" class="hint">
        Open SoundCloud, log in and play a track. The player bar is read without touching
        SoundCloud's DOM; state arrives over the player-state-changed event.
      </p>
    </section>

    <section class="panel settings-page">
      <h2>Settings</h2>
      <nav class="settings-tabs">
        <button class="tab active" data-tab="network">Network</button>
        <button class="tab" data-tab="general">General</button>
        <button class="tab" data-tab="appearance">Appearance</button>
        <button class="tab" data-tab="discord">Discord</button>
        <button class="tab" data-tab="import-export">Import / Export</button>
      </nav>

      <form id="settings-form" class="settings">
        <section class="settings-section tab-panel active" id="panel-network">
          <label class="toggle">
            <input id="proxy-enabled" type="checkbox" />
            <span>Use proxy</span>
          </label>
          <label class="field">
            <span>Proxy URL</span>
            <input id="proxy-url" type="text" spellcheck="false"
              placeholder="http://127.0.0.1:8080 or socks5://127.0.0.1:1080" />
          </label>
          <label class="field">
            <span>User-Agent (empty = default Chrome)</span>
            <input id="user-agent" type="text" spellcheck="false" />
          </label>
          <button id="reset-ua" type="button" class="secondary">Reset User-Agent</button>
        </section>

        <section class="settings-section tab-panel" id="panel-general">
          <label class="field">
            <span>Startup page</span>
            <input id="startup-url" type="text" spellcheck="false" placeholder="discover" />
          </label>
          <label class="toggle">
            <input id="minimize-to-tray" type="checkbox" />
            <span>Minimize to tray</span>
          </label>
          <label class="toggle">
            <input id="check-for-updates" type="checkbox" />
            <span>Check for updates</span>
          </label>
        </section>

        <section class="settings-section tab-panel" id="panel-appearance">
          <label class="field">
            <span>Color scheme</span>
            <select id="color-scheme">
              <option value="system">System</option>
              <option value="light">Light</option>
              <option value="dark">Dark</option>
            </select>
          </label>
          <label class="toggle">
            <input id="hide-menu-bar" type="checkbox" />
            <span>Hide menu bar</span>
          </label>
          <label class="toggle">
            <input id="auto-hide-header" type="checkbox" />
            <span>Auto-hide header</span>
          </label>
          <label class="field">
            <span>Zoom factor (%)</span>
            <input id="zoom-factor" type="number" min="50" max="200" step="10" />
          </label>
          <label class="toggle">
            <input id="full-width-layout" type="checkbox" />
            <span>Full-width layout</span>
          </label>
          <label class="toggle">
            <input id="minimal-navigation" type="checkbox" />
            <span>Minimal navigation</span>
          </label>
          <label class="field">
            <span>Theme</span>
            <select id="theme">
              <option value="vanilla">Vanilla</option>
              <option value="midnight">Midnight</option>
              <option value="sunset">Sunset</option>
            </select>
          </label>
          <label class="field">
            <span>Background</span>
            <select id="background">
              <option value="none">None</option>
              <option value="blur">Blur</option>
              <option value="image">Image</option>
            </select>
          </label>
          <label class="field">
            <span>Background blur</span>
            <input id="background-blur" type="number" min="0" max="100" />
          </label>
          <label class="field">
            <span>Background strength</span>
            <input id="background-strength" type="number" min="0" max="100" />
          </label>
          <label class="toggle">
            <input id="glass" type="checkbox" />
            <span>Glass (Windows)</span>
          </label>
          <label class="field">
            <span>Glass tint</span>
            <input id="glass-tint" type="number" min="0" max="100" />
          </label>
        </section>

        <section class="settings-section tab-panel" id="panel-discord">
          <label class="toggle">
            <input id="discord-enabled" type="checkbox" />
            <span>Enable Discord Rich Presence</span>
          </label>
          <label class="toggle">
            <input id="discord-show-when-paused" type="checkbox" />
            <span>Show when paused</span>
          </label>
        </section>

        <section class="settings-section tab-panel" id="panel-import-export">
          <p class="hint">
            Export downloads your settings as JSON. Import replaces all settings with
            the pasted JSON.
          </p>
          <button id="export-settings" type="button">Export settings</button>
          <label class="field">
            <span>Import JSON</span>
            <textarea id="import-json" spellcheck="false" rows="6"
              placeholder="Paste settings JSON here…"></textarea>
          </label>
          <button id="import-settings" type="button">Import settings</button>
          <button id="reset-settings" type="button" class="secondary">Reset to defaults</button>
        </section>

        <div class="actions compact">
          <button type="submit">Save settings</button>
        </div>

        <p id="settings-message" class="message" role="status"></p>
      </form>
    </section>

    <section class="panel">
      <h2>Next check</h2>
      <ol>
        <li>Enable proxy and save.</li>
        <li>Open SoundCloud and log in.</li>
        <li>Play a normal track.</li>
        <li>Restart the app and verify that the session survives.</li>
        <li>Test a protected track before porting advanced features.</li>
      </ol>
    </section>
  </section>
`

const $ = <T extends HTMLElement>(selector: string): T => {
  const el = document.querySelector<T>(selector)
  if (!el) throw new Error(`Missing ${selector}`)
  return el
}

const statusEl = $<HTMLElement>('#status')
const openButton = $<HTMLButtonElement>('#open-soundcloud')
const closeButton = $<HTMLButtonElement>('#close-soundcloud')
const refreshButton = $<HTMLButtonElement>('#refresh-status')
const form = $<HTMLFormElement>('#settings-form')
const message = $<HTMLParagraphElement>('#settings-message')

// Network fields
const proxyEnabled = $<HTMLInputElement>('#proxy-enabled')
const proxyUrl = $<HTMLInputElement>('#proxy-url')
const userAgent = $<HTMLInputElement>('#user-agent')
const resetUa = $<HTMLButtonElement>('#reset-ua')

// General fields
const startupUrl = $<HTMLInputElement>('#startup-url')
const minimizeToTray = $<HTMLInputElement>('#minimize-to-tray')
const checkForUpdates = $<HTMLInputElement>('#check-for-updates')

// Appearance fields
const colorScheme = $<HTMLSelectElement>('#color-scheme')
const hideMenuBar = $<HTMLInputElement>('#hide-menu-bar')
const autoHideHeader = $<HTMLInputElement>('#auto-hide-header')
const zoomFactor = $<HTMLInputElement>('#zoom-factor')
const fullWidthLayout = $<HTMLInputElement>('#full-width-layout')
const minimalNavigation = $<HTMLInputElement>('#minimal-navigation')
const theme = $<HTMLSelectElement>('#theme')
const background = $<HTMLSelectElement>('#background')
const backgroundBlur = $<HTMLInputElement>('#background-blur')
const backgroundStrength = $<HTMLInputElement>('#background-strength')
const glass = $<HTMLInputElement>('#glass')
const glassTint = $<HTMLInputElement>('#glass-tint')

// Discord fields
const discordEnabled = $<HTMLInputElement>('#discord-enabled')
const discordShowWhenPaused = $<HTMLInputElement>('#discord-show-when-paused')

// Import/export fields
const exportButton = $<HTMLButtonElement>('#export-settings')
const importJson = $<HTMLTextAreaElement>('#import-json')
const importButton = $<HTMLButtonElement>('#import-settings')
const resetButton = $<HTMLButtonElement>('#reset-settings')

// Now Playing fields
const npTitle = $<HTMLParagraphElement>('#np-title')
const npArtist = $<HTMLParagraphElement>('#np-artist')
const npElapsed = $<HTMLSpanElement>('#np-elapsed')
const npDuration = $<HTMLSpanElement>('#np-duration')
const npState = $<HTMLParagraphElement>('#np-state')
const npLiked = $<HTMLParagraphElement>('#np-liked')
const npUrl = $<HTMLParagraphElement>('#np-url')
const npArtworkWrap = $<HTMLElement>('#np-artwork-wrap')
const npHint = $<HTMLParagraphElement>('#np-hint')
const npPrevious = $<HTMLButtonElement>('#np-previous')
const npPlayPause = $<HTMLButtonElement>('#np-play-pause')
const npNext = $<HTMLButtonElement>('#np-next')
const npVolumeUp = $<HTMLButtonElement>('#np-volume-up')
const npVolumeDown = $<HTMLButtonElement>('#np-volume-down')
const npVolumeMute = $<HTMLButtonElement>('#np-volume-mute')

// Settings tabs
const tabs = Array.from(document.querySelectorAll<HTMLElement>('.tab'))
const panels = Array.from(document.querySelectorAll<HTMLElement>('.tab-panel'))

function showTab(tabId: string): void {
  tabs.forEach((t) => {
    t.classList.toggle('active', t.dataset.tab === tabId)
  })
  panels.forEach((p) => {
    p.classList.toggle('active', p.id === `panel-${tabId}`)
  })
}

tabs.forEach((tab) => {
  tab.addEventListener('click', () => {
    showTab(tab.dataset.tab ?? '')
  })
})

function renderStatus(status: PortStatus): void {
  statusEl.innerHTML = `
    <div><dt>App</dt><dd>${escapeHtml(status.app)}</dd></div>
    <div><dt>Stage</dt><dd>${escapeHtml(status.stage)}</dd></div>
    <div><dt>SoundCloud window</dt><dd>${escapeHtml(status.soundcloudWindow)}</dd></div>
    <div><dt>Bridge</dt><dd>${escapeHtml(status.bridge)}</dd></div>
    <div class="wide"><dt>Proxy</dt><dd>${escapeHtml(status.proxy)}</dd></div>
    <div class="wide"><dt>User-Agent</dt><dd class="mono">${escapeHtml(status.userAgent)}</dd></div>
  `
}

async function refreshStatus(): Promise<void> {
  renderStatus(await invoke<PortStatus>('get_port_status'))
}

async function loadSettings(): Promise<void> {
  const settings = await invoke<AppSettings>('get_settings')
  applySettingsToForm(settings)
}

function applySettingsToForm(s: AppSettings): void {
  proxyEnabled.checked = s.proxyEnabled
  proxyUrl.value = s.proxyUrl
  userAgent.value = s.userAgent

  startupUrl.value = s.startupUrl
  minimizeToTray.checked = s.minimizeToTray
  checkForUpdates.checked = s.checkForUpdates

  colorScheme.value = s.colorScheme
  hideMenuBar.checked = s.hideMenuBar
  autoHideHeader.checked = s.autoHideHeader
  zoomFactor.value = String(s.zoomFactor)
  fullWidthLayout.checked = s.fullWidthLayout
  minimalNavigation.checked = s.minimalNavigation
  theme.value = s.theme
  background.value = s.background
  backgroundBlur.value = String(s.backgroundBlur)
  backgroundStrength.value = String(s.backgroundStrength)
  glass.checked = s.glass
  glassTint.value = String(s.glassTint)

  discordEnabled.checked = s.discordEnabled
  discordShowWhenPaused.checked = s.discordShowWhenPaused
}

function readSettingsFromForm(): AppSettings {
  return {
    proxyEnabled: proxyEnabled.checked,
    proxyUrl: proxyUrl.value.trim(),
    userAgent: userAgent.value.trim(),
    startupUrl: startupUrl.value.trim(),
    minimizeToTray: minimizeToTray.checked,
    checkForUpdates: checkForUpdates.checked,
    colorScheme: colorScheme.value,
    hideMenuBar: hideMenuBar.checked,
    autoHideHeader: autoHideHeader.checked,
    zoomFactor: Number(zoomFactor.value) || 100,
    fullWidthLayout: fullWidthLayout.checked,
    minimalNavigation: minimalNavigation.checked,
    theme: theme.value,
    background: background.value,
    backgroundBlur: Number(backgroundBlur.value) || 0,
    backgroundStrength: Number(backgroundStrength.value) || 0,
    glass: glass.checked,
    glassTint: Number(glassTint.value) || 0,
    discordEnabled: discordEnabled.checked,
    discordShowWhenPaused: discordShowWhenPaused.checked,
  }
}

async function loadPlayerState(): Promise<void> {
  try {
    const state = await invoke<NowPlaying | null>('get_player_state')
    renderNowPlaying(state)
  } catch {
    // Bridge not ready yet; the event will catch up once the webview reports.
  }
}

function renderNowPlaying(np: NowPlaying | null): void {
  if (!np) {
    npTitle.textContent = '—'
    npArtist.textContent = '—'
    npElapsed.textContent = '0:00'
    npDuration.textContent = '0:00'
    npState.textContent = 'Stopped'
    npLiked.textContent = 'No'
    npUrl.textContent = '—'
    npUrl.style.display = ''
    npArtworkWrap.innerHTML = ''
    npHint.textContent = 'No track loaded yet.'
    return
  }

  npTitle.textContent = np.title || '—'
  npArtist.textContent = np.artist || '—'
  npElapsed.textContent = formatTime(np.elapsed)
  npDuration.textContent = np.duration > 0 ? formatTime(np.duration) : '—'
  npState.textContent = np.playing ? 'Playing' : 'Paused'
  npState.dataset.playing = String(np.playing)
  npLiked.textContent = np.liked ? 'Yes' : 'No'
  npLiked.dataset.liked = String(np.liked)

  if (np.url) {
    npUrl.textContent = np.url
    npUrl.style.display = ''
  } else {
    npUrl.textContent = '—'
    npUrl.style.display = 'none'
  }

  if (np.artwork) {
    npArtworkWrap.innerHTML = ''
    const img = document.createElement('img')
    img.src = np.artwork
    img.alt = np.title
    img.style.width = '64px'
    img.style.height = '64px'
    img.style.borderRadius = '0.5rem'
    img.style.display = 'block'
    img.style.marginTop = '0.5rem'
    npArtworkWrap.appendChild(img)
  } else {
    npArtworkWrap.innerHTML = ''
  }

  npHint.textContent = np.playing ? 'Now playing in the SoundCloud webview.' : 'Paused in the SoundCloud webview.'
}

function formatTime(seconds: number): string {
  const total = Math.max(0, Math.floor(seconds))
  const minutes = Math.floor(total / 60)
  const secs = total % 60
  return `${minutes}:${secs.toString().padStart(2, '0')}`
}

function showMessage(text: string, kind: 'ok' | 'error'): void {
  message.textContent = text
  message.dataset.kind = kind
}

openButton.addEventListener('click', async () => {
  openButton.disabled = true
  try {
    await invoke('open_soundcloud')
  } catch (error) {
    showMessage(String(error), 'error')
  } finally {
    openButton.disabled = false
    setTimeout(() => void refreshStatus(), 250)
  }
})

closeButton.addEventListener('click', async () => {
  await invoke('close_soundcloud')
  setTimeout(() => void refreshStatus(), 250)
})

refreshButton.addEventListener('click', () => void refreshStatus())

resetUa.addEventListener('click', () => {
  userAgent.value = ''
})

form.addEventListener('submit', async (event) => {
  event.preventDefault()
  const settings = readSettingsFromForm()
  try {
    await invoke('update_settings', { settings })
    await invoke('close_soundcloud')
    showMessage('Saved. Open SoundCloud again to apply network changes.', 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  } finally {
    setTimeout(() => void refreshStatus(), 250)
  }
})

exportButton.addEventListener('click', async () => {
  try {
    const json = await invoke<string>('export_settings')
    importJson.value = json
    showTab('import-export')
    showMessage('Settings ready to copy.', 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  }
})

importButton.addEventListener('click', async () => {
  try {
    const settings = await invoke<AppSettings>('import_settings', { json: importJson.value })
    applySettingsToForm(settings)
    showMessage('Settings imported.', 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  }
})

resetButton.addEventListener('click', async () => {
  if (!confirm('Reset all settings to defaults?')) return
  try {
    const settings = await invoke<AppSettings>('reset_settings')
    applySettingsToForm(settings)
    showMessage('Settings reset.', 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  }
})

async function pressPlayback(action: 'playPause' | 'next' | 'previous'): Promise<void> {
  try {
    const result = await invoke<{ action: string; result: string }>('press_playback', { action })
    showMessage(`Playback ${result.action}: ${result.result}`, 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  }
}

async function changeVolume(action: 'up' | 'down' | 'mute'): Promise<void> {
  try {
    const result = await invoke<{ action: string; level: number | null; muted: boolean | null }>('change_volume', { action })
    showMessage(`Volume ${result.action}: done`, 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  }
}

npPrevious.addEventListener('click', () => void pressPlayback('previous'))
npPlayPause.addEventListener('click', () => void pressPlayback('playPause'))
npNext.addEventListener('click', () => void pressPlayback('next'))
npVolumeUp.addEventListener('click', () => void changeVolume('up'))
npVolumeDown.addEventListener('click', () => void changeVolume('down'))
npVolumeMute.addEventListener('click', () => void changeVolume('mute'))

// Subscribe to playback result events from the backend.
void (async () => {
  try {
    await listen<{ action: string; result: string }>('playback-result', (event) => {
      showMessage(`Playback ${event.payload.action}: ${event.payload.result}`, 'ok')
    })
  } catch {
    // Listening is only available once the Tauri bridge is up.
  }
})()

function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#039;')
}

void loadSettings()
void loadPlayerState()
void refreshStatus()

// Subscribe to now-playing updates from the SoundCloud webview bridge.
let npUnsubscribe: (() => void) | null = null
void (async () => {
  try {
    npUnsubscribe = await listen<NowPlaying>('player-state-changed', (event) => {
      renderNowPlaying(event.payload)
    })
  } catch {
    // Listening is only available once the Tauri bridge is up; state polling
    // via loadPlayerState covers the initial read.
  }
})()

setInterval(() => void refreshStatus(), 3000)
