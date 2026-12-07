import { invoke } from '@tauri-apps/api/core'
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
void refreshStatus()
setInterval(() => void refreshStatus(), 3000)
