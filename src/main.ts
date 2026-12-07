import { invoke } from '@tauri-apps/api/core'
import './styles.css'

type PortStatus = {
  app: string
  stage: string
  soundcloudWindow: string
  bridge: string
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
      This is the clean starter shell for the rewrite. The first job is to prove that
      SoundCloud login, playback and protected tracks work inside a Tauri webview.
    </p>

    <div class="actions">
      <button id="open-soundcloud" type="button">Open SoundCloud</button>
      <button id="refresh-status" type="button" class="secondary">Refresh status</button>
    </div>

    <dl class="status" id="status">
      <div><dt>App</dt><dd>Loading…</dd></div>
      <div><dt>Stage</dt><dd>Loading…</dd></div>
      <div><dt>SoundCloud window</dt><dd>Loading…</dd></div>
      <div><dt>Bridge</dt><dd>Loading…</dd></div>
    </dl>

    <section class="next">
      <h2>Next check</h2>
      <ol>
        <li>Open SoundCloud.</li>
        <li>Log in.</li>
        <li>Play a normal track.</li>
        <li>Restart the app and verify that the session survives.</li>
        <li>Test a protected track before porting advanced features.</li>
      </ol>
    </section>
  </section>
`

const statusEl = document.querySelector<HTMLElement>('#status')
const openButton = document.querySelector<HTMLButtonElement>('#open-soundcloud')
const refreshButton = document.querySelector<HTMLButtonElement>('#refresh-status')

function renderStatus(status: PortStatus): void {
  if (!statusEl) return
  statusEl.innerHTML = `
    <div><dt>App</dt><dd>${escapeHtml(status.app)}</dd></div>
    <div><dt>Stage</dt><dd>${escapeHtml(status.stage)}</dd></div>
    <div><dt>SoundCloud window</dt><dd>${escapeHtml(status.soundcloudWindow)}</dd></div>
    <div><dt>Bridge</dt><dd>${escapeHtml(status.bridge)}</dd></div>
  `
}

async function refreshStatus(): Promise<void> {
  const status = await invoke<PortStatus>('get_port_status')
  renderStatus(status)
}

openButton?.addEventListener('click', async () => {
  openButton.disabled = true
  try {
    await invoke('open_soundcloud')
    await refreshStatus()
  } catch (error) {
    console.error(error)
    alert(error instanceof Error ? error.message : String(error))
  } finally {
    openButton.disabled = false
  }
})

refreshButton?.addEventListener('click', () => {
  void refreshStatus()
})

function escapeHtml(value: string): string {
  return value
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#039;')
}

void refreshStatus()
