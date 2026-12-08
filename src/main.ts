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
      <p id="np-hint" class="hint">
        Open SoundCloud, log in and play a track. The player bar is read without touching
        SoundCloud's DOM; state arrives over the player-state-changed event.
      </p>
    </section>

    <section class="panel">
      <h2>Network</h2>
      <p class="hint">
        Proxy and User-Agent apply when the SoundCloud window is created.
        After saving, the window is closed automatically; open it again.
      </p>

      <form id="settings-form" class="settings">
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

        <div class="actions compact">
          <button type="submit">Save settings</button>
          <button id="reset-ua" type="button" class="secondary">Reset User-Agent</button>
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
const proxyEnabled = $<HTMLInputElement>('#proxy-enabled')
const proxyUrl = $<HTMLInputElement>('#proxy-url')
const userAgent = $<HTMLInputElement>('#user-agent')
const resetUa = $<HTMLButtonElement>('#reset-ua')
const message = $<HTMLParagraphElement>('#settings-message')

const npTitle = $<HTMLParagraphElement>('#np-title')
const npArtist = $<HTMLParagraphElement>('#np-artist')
const npElapsed = $<HTMLSpanElement>('#np-elapsed')
const npDuration = $<HTMLSpanElement>('#np-duration')
const npState = $<HTMLParagraphElement>('#np-state')
const npLiked = $<HTMLParagraphElement>('#np-liked')
const npUrl = $<HTMLParagraphElement>('#np-url')
const npArtworkWrap = $<HTMLElement>('#np-artwork-wrap')
const npHint = $<HTMLParagraphElement>('#np-hint')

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
  proxyEnabled.checked = settings.proxyEnabled
  proxyUrl.value = settings.proxyUrl
  userAgent.value = settings.userAgent
  userAgent.placeholder = await invoke<string>('default_user_agent')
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
  const settings: AppSettings = {
    proxyEnabled: proxyEnabled.checked,
    proxyUrl: proxyUrl.value.trim(),
    userAgent: userAgent.value.trim(),
  }
  try {
    await invoke('update_settings', { settings })
    await invoke('close_soundcloud')
    showMessage('Saved. Open SoundCloud again to apply.', 'ok')
  } catch (error) {
    showMessage(String(error), 'error')
  } finally {
    setTimeout(() => void refreshStatus(), 250)
  }
})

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
