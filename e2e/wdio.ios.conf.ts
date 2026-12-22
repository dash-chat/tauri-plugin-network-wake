import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readFileSync } from 'node:fs'
import path from 'node:path'
import { browser } from '@wdio/globals'
import { SevereServiceError } from 'webdriverio'

const ROOT = import.meta.dirname
const EXAMPLE = path.join(ROOT, '../examples/tauri-app')
const CACHE = path.join(ROOT, '.cache')
const IPA = path.join(EXAMPLE, 'src-tauri/gen/apple/build/arm64/Network Wake.ipa')

mkdirSync(CACHE, { recursive: true })

const team = process.env.APPLE_DEVELOPMENT_TEAM
if (!team) throw new Error('Set APPLE_DEVELOPMENT_TEAM to the team that signs the app')

// The spec's worker inherits these.
process.env.E2E_IOS_UDID ??= connectedIphone()
process.env.E2E_APP_ID = (
  JSON.parse(readFileSync(path.join(EXAMPLE, 'src-tauri/tauri.conf.json'), 'utf8')) as { identifier: string }
).identifier

function connectedIphone(): string {
  const [udid] = execFileSync('idevice_id', ['-l'], { encoding: 'utf8' }).split('\n')
  if (!udid) throw new Error('No iPhone is plugged in')
  return udid
}

export const config: WebdriverIO.Config = {
  runner: 'local',
  specs: ['./network-wake.spec.ts'],
  maxInstances: 1,
  capabilities: [
    {
      platformName: 'iOS',
      'appium:automationName': 'XCUITest',
      'appium:udid': process.env.E2E_IOS_UDID,
      'appium:app': IPA,
      // Uninstalls the app before and after: with it go its permissions and
      // its VPN configuration.
      'appium:fullReset': true,
      'appium:webviewConnectTimeout': 30_000,
      'appium:nativeWebTap': true,
      'appium:xcodeOrgId': team,
      'appium:xcodeSigningId': 'Apple Development',
      'appium:allowProvisioningDeviceRegistration': true,
      'appium:updatedWDABundleId': `${process.env.E2E_APP_ID}.WebDriverAgentRunner`,
      'appium:derivedDataPath': path.join(CACHE, 'wda'),
      'appium:wdaLaunchTimeout': 120_000,
      // To .cache/appium.log, for when it cannot be signed.
      'appium:showXcodeLog': true,
      'appium:newCommandTimeout': 0
    } as WebdriverIO.Capabilities
  ],
  services: [['appium', { args: { log: path.join(CACHE, 'appium.log') } }]],
  logLevel: 'warn',
  // It reports every time no prompt was showing; failures reach the reporter.
  logLevels: { webdriver: 'silent' },
  waitforTimeout: 30_000,
  connectionRetryTimeout: 300_000,
  framework: 'mocha',
  mochaOpts: { ui: 'bdd', timeout: 5 * 60_000, bail: true },
  reporters: ['spec'],
  onPrepare() {
    if (process.env.E2E_SKIP_BUILD && existsSync(IPA)) return
    if (!existsSync(path.join(EXAMPLE, 'src-tauri/gen/apple'))) tauri('ios', 'init', '--ci')
    tauri('ios', 'build', '--debug')
  },
  async afterTest(test, _context, { passed }) {
    if (passed) return
    const file = path.join(CACHE, `${test.title.replace(/\W+/g, '-')}.png`)
    await browser.switchContext('NATIVE_APP')
    await browser.saveScreenshot(file)
    console.log(`Failed with the phone showing ${file}`)
  }
}

function tauri(...args: string[]): void {
  try {
    execFileSync('pnpm', ['tauri', ...args], { cwd: EXAMPLE, stdio: 'inherit' })
  } catch {
    // Any other error, and the tests run with whatever was built before.
    throw new SevereServiceError(`tauri ${args.join(' ')} failed`)
  }
}
