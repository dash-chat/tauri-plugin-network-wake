import { requestPermission } from '@tauri-apps/plugin-notification'
import { status, unwatch, watch } from 'tauri-plugin-network-wake-api'

const output = document.querySelector<HTMLPreElement>('#output')!
const ssid = document.querySelector<HTMLInputElement>('#ssid')!
const hub = document.querySelector<HTMLInputElement>('#hub')!

async function show(action: () => Promise<unknown>) {
  try {
    const result = await action()
    output.textContent = JSON.stringify(result ?? 'ok', null, 2)
  } catch (error) {
    output.textContent = `error: ${error}`
  }
}

document.querySelector('#allow')!.addEventListener('click', () => show(requestPermission))
document.querySelector('#watch')!.addEventListener('submit', (event) => {
  event.preventDefault()
  const networks = [ssid.value.trim()].filter((network) => network !== '')
  show(() => watch({ networks, config: { hub: hub.value.trim() } }))
})
document.querySelector('#unwatch')!.addEventListener('click', () => show(unwatch))
document.querySelector('#status')!.addEventListener('click', () => show(status))
show(status)
