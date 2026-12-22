import { $, browser, expect } from '@wdio/globals'
import { Hub } from './hub.ts'
import { Iphone } from './phones/iphone.ts'
import type { Phone } from './phones/phone.ts'

const byTestId = (id: string) => $(`[data-testid="${id}"]`)

/** What a phone gets to join a Wi-Fi network and start the handler. */
const WAKE_TIMEOUT = 90_000
/** What the system gets to end the handler. */
const STOP_TIMEOUT = 30_000

/**
 * The example app's handler stays connected to a hub on this computer and
 * shows every line it sends as a notification. The tests run in order, each
 * from where the one before left the phone.
 */
describe('network-wake', () => {
  let phone: Phone
  let hub: Hub

  const handlerRuns = (running: boolean) =>
    browser.waitUntil(async () => (await phone.handlerIsRunning()) === running, {
      timeout: running ? WAKE_TIMEOUT : STOP_TIMEOUT,
      interval: 1_000,
      timeoutMsg: `The handler ${running ? 'never started' : 'kept running'}`
    })

  const phoneConnects = () =>
    browser.waitUntil(
      async () => {
        // The one for the local network, which the handler needs to connect.
        await phone.allowAnyPrompt()
        return hub.connected
      },
      { timeout: WAKE_TIMEOUT, interval: 1_000, timeoutMsg: 'The phone never connected to the hub' }
    )

  before(async () => {
    phone = new Iphone(browser, process.env.E2E_IOS_UDID!, process.env.E2E_APP_ID!)
    hub = await Hub.start()
  })

  after(async () => {
    await phone.setWifi(true)
    // iOS starts no extension of an app that was uninstalled, as ending the
    // session does, and installed again with the old one still running.
    await phone.openApp()
    await byTestId('unwatch').click()
    await handlerRuns(false)
    await hub.stop()
  })

  it('refuses to watch no network in particular', async () => {
    await phone.openApp()
    await byTestId('watch').click()
    await expect(byTestId('output')).toHaveText(expect.stringContaining('no networks to watch'))
  })

  it('runs the handler on a watched network', async () => {
    const ssid = await phone.ssid()
    await phone.openApp()
    await byTestId('allow').click()
    await phone.allowPrompt()

    await byTestId('ssid').setValue(ssid)
    await byTestId('hub').setValue(hub.address)
    await byTestId('watch').click()
    await phone.allowPrompt()

    await phoneConnects()
  })

  it('keeps running it with the app closed', async () => {
    await phone.closeApp()
    // Only a handler still running, or started again, connects after this.
    hub.drop()
    await phoneConnects()

    const line = `hello ${Date.now()}`
    hub.send(line)
    await browser.waitUntil(() => phone.hasNotification(line), {
      timeoutMsg: `"${line}" was never shown as a notification`
    })
  })

  it('stops it off the network, and runs it again back on it', async () => {
    await phone.setWifi(false)
    await handlerRuns(false)
    hub.drop()

    await phone.setWifi(true)
    await phoneConnects()
  })

  it('stops it for good once unwatched', async () => {
    await phone.openApp()
    await byTestId('unwatch').click()
    await handlerRuns(false)
    hub.drop()

    await browser.pause(15_000)
    expect(hub.connected).toBe(false)
    expect(await phone.handlerIsRunning()).toBe(false)
  })
})
