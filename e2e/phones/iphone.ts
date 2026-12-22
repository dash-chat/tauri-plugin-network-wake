import { execFileSync } from 'node:child_process'
import { mkdtempSync, readFileSync, rmSync } from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import type { Phone } from './phone.ts'

const SETTINGS = 'com.apple.Preferences'
const SPRINGBOARD = 'com.apple.springboard'
const NOT_RUNNING = 1
/** Of the vpn-stand-in extension and of the Local Push one. */
const EXTENSIONS = /NetworkWake(Tunnel|Push)\.appex\//

const chain = (query: string) => `-ios class chain:${query}`
const predicate = (query: string) => `-ios predicate string:${query}`

/** A real iPhone, in English and without a passcode. */
export class Iphone implements Phone {
  constructor(
    private readonly b: WebdriverIO.Browser,
    private readonly udid: string,
    private readonly appId: string
  ) {}

  async ssid(): Promise<string> {
    return this.inSettings(async () => {
      const label = (await this.b.$('~com.apple.settings.wifi').getAttribute('label')) ?? ''
      const ssid = label.replace(/^[^,]*, /, '')
      if (['Off', 'Not Connected'].includes(ssid)) throw new Error('The iPhone is on no Wi-Fi network')
      return ssid
    })
  }

  async setWifi(on: boolean): Promise<void> {
    await this.inSettings(async () => {
      await this.b.$('~com.apple.settings.wifi').click()
      // Its hyphen differs between iOS versions.
      const toggle = this.b.$(chain('**/XCUIElementTypeSwitch[`label BEGINSWITH "Wi"`]'))
      await toggle.waitForExist()
      const wanted = on ? '1' : '0'
      if ((await toggle.getAttribute('value')) !== wanted) await toggle.click()
      await this.b.waitUntil(async () => (await toggle.getAttribute('value')) === wanted, {
        timeoutMsg: `Wi-Fi did not turn ${on ? 'on' : 'off'}`
      })
    })
  }

  async openApp(): Promise<void> {
    await this.b.activateApp(this.appId)
    await this.b.waitUntil(
      async () => {
        const contexts = (await this.b.getContexts()).map(String)
        const webview = contexts.find((context) => context.startsWith('WEBVIEW'))
        if (webview) await this.b.switchContext(webview)
        return webview !== undefined
      },
      { timeoutMsg: 'The app showed no webview' }
    )
  }

  async closeApp(): Promise<void> {
    await this.b.switchContext('NATIVE_APP')
    await this.b.terminateApp(this.appId)
    await this.b.waitUntil(async () => Number(await this.b.queryAppState(this.appId)) === NOT_RUNNING, {
      timeoutMsg: 'The app did not close'
    })
  }

  async allowPrompt(): Promise<void> {
    await this.b.switchContext('NATIVE_APP')
    await this.b.waitUntil(() => this.tapAllow(), { timeoutMsg: 'No prompt to allow showed up' })
    await this.openApp()
  }

  async allowAnyPrompt(): Promise<void> {
    await this.b.switchContext('NATIVE_APP')
    await this.tapAllow()
  }

  private tapAllow(): Promise<boolean> {
    return this.b.execute('mobile: alert', { action: 'accept', buttonLabel: 'Allow' }).then(
      () => true,
      () => false
    )
  }

  async handlerIsRunning(): Promise<boolean> {
    return this.processes().some((executable) => EXTENSIONS.test(executable))
  }

  async hasNotification(text: string): Promise<boolean> {
    await this.b.switchContext('NATIVE_APP')
    await this.b.updateSettings({ defaultActiveApplication: SPRINGBOARD })
    try {
      await this.openNotificationCenter()
      // A stack only shows its newest, which is the one just sent.
      return await this.b.$(predicate(`name == "ListCell" AND label CONTAINS "${text}"`)).isExisting()
    } finally {
      await this.b.execute('mobile: pressButton', { name: 'home' })
      await this.b.updateSettings({ defaultActiveApplication: 'auto' })
    }
  }

  /** Notification Center is the lock screen, and the phone says so. */
  private async openNotificationCenter(): Promise<void> {
    const { width, height } = await this.b.getWindowSize()
    // A banner takes the pull for itself, until it leaves.
    await this.b.waitUntil(
      async () => {
        if (await this.b.isLocked()) return true
        await this.b.execute('mobile: dragFromToForDuration', {
          duration: 0.1,
          fromX: width / 2,
          fromY: 1,
          toX: width / 2,
          toY: height * 0.7
        })
        await this.b.pause(1_000)
        return this.b.isLocked()
      },
      { timeoutMsg: 'Notification Center did not open' }
    )
  }

  private async inSettings<T>(body: () => Promise<T>): Promise<T> {
    await this.allowAnyPrompt()
    await this.b.terminateApp(SETTINGS)
    await this.b.activateApp(SETTINGS)
    try {
      await this.backToSettingsRoot()
      return await body()
    } finally {
      await this.b.terminateApp(SETTINGS)
    }
  }

  /** Settings now and then opens on the page it was last on. */
  private async backToSettingsRoot(): Promise<void> {
    const back = this.b.$(chain('**/XCUIElementTypeNavigationBar/XCUIElementTypeButton[1]'))
    await this.b.waitUntil(
      async () => {
        if (await this.b.$('~com.apple.settings.wifi').isExisting()) return true
        if (await back.isExisting()) await back.click()
        return false
      },
      { interval: 1_000, timeoutMsg: 'Settings never showed its Wi-Fi row' }
    )
  }

  /** The executables running on the phone, asked over USB: it may be off
   *  every network. */
  private processes(): string[] {
    const dir = mkdtempSync(path.join(os.tmpdir(), 'network-wake-e2e-'))
    const output = path.join(dir, 'processes.json')
    try {
      execFileSync(
        'xcrun',
        ['devicectl', 'device', 'info', 'processes', '--device', this.udid, '--json-output', output],
        { stdio: 'ignore' }
      )
      const { result } = JSON.parse(readFileSync(output, 'utf8')) as {
        result: { runningProcesses: { executable?: string }[] }
      }
      return result.runningProcesses.map(({ executable }) => executable ?? '')
    } finally {
      rmSync(dir, { recursive: true, force: true })
    }
  }
}
