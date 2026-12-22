# tauri-plugin-network-wake

Runs a Tauri app's Rust code in the background while the device is on one of
the networks the app watches, also when the app is not running. It is for
apps with a server on the local network, such as a hub to sync with: the
handler can stay connected to it, sync, and post notifications, with no
push servers in between.

| | Wakes through | Runs while on the network | Status |
|---|---|---|---|
| iOS | Local Push Connectivity extension (`NEAppPushProvider`) | yes, in an extension process | needs Apple's `app-push-provider` entitlement |
| iOS, `vpn-stand-in` feature | VPN On Demand extension that routes nothing | yes, in an extension process | passes the tests below on an iPhone XS Max, iOS 18.7; tried by hand on a 12 mini, iOS 26.6 |
| Android | network callback, then a `dataSync` foreground service | meant to, in a process of its own | never run, and not ready: see below |

## Use

```rust
use tauri_plugin_network_wake::{ForegroundNotification, NetworkWakeContext};

/// Runs on a thread of its own while the device is on a watched network.
#[tauri_plugin_network_wake::network_joined]
fn network_joined(context: NetworkWakeContext) {
  // Start a runtime, connect to the hub in `context.config`, sync.
}

/// Android only: the notification its foreground service shows.
#[tauri_plugin_network_wake::network_wake_foreground_notification]
fn foreground_notification(context: NetworkWakeContext) -> ForegroundNotification { .. }

tauri::Builder::default().plugin(tauri_plugin_network_wake::init())
```

```ts
import { watch, unwatch, status } from 'tauri-plugin-network-wake-api'

await watch({ networks: ['Home Wi-Fi'], config: { hub: '192.168.1.12:7799' } })
```

Add `network-wake:default` to the app's capabilities.

The function runs in a process of its own, without Tauri, and may block for
as long as it likes. **It is never told to stop: the process ends when the
device leaves the network**, or whenever the system needs it gone. So what it
does must be safe to cut off at any point. It runs once per process, with
[`NetworkWakeContext`](src/context.rs), which holds:

- `config`: what the networks were watched with;
- `data_dir`: a folder shared with the app (the App Group container
  `group.<bundle id>` on iOS, the app's files dir on Android);
- `network`: the SSID, on Android only.

The plugin does nothing with notifications. To show one from the function,
use a notification plugin that can show without an `AppHandle`, such as
`tauri_plugin_notification::show` in the dash-chat fork, as the
example does.

## iOS

- Needs iOS 15. The app must have a `#[network_joined]` function, because the
  extension links against it.
- The build script adds the extension target to the app's Xcode project
  (`gen/apple`), along with its Info.plist and entitlements. It also adds
  the network extension and App Group entitlements to the app. The app needs
  no setup for it, and can leave `gen/apple` out of git. When building from
  Xcode instead of the Tauri CLI, build twice the first time. In an app that already
  has an extension, the first build can stop with "Entitlements file was
  modified during the build": build again.
- **Local Push** (default) needs the
  `com.apple.developer.networking.networkextension: app-push-provider`
  entitlement, which Apple grants on request. Without it, signing fails,
  and the simulator cannot run it either: it has no Network Extension
  support.
- iOS ends the extension's process within seconds of leaving the network, and also when the app is killed, starting a new one if the
  device is still on the network.
- **`vpn-stand-in`** uses the `packet-tunnel-provider` entitlement instead,
  which any team can turn on. It is for trying the plugin out until Apple
  grants Local Push. Watching shows iOS's "Add VPN Configurations" prompt,
  and the VPN shows as connected while the device is on the networks.
  Switching between the two modes means deleting `gen/apple` and running
  `tauri ios init` again. Phones that watched networks with the stand-in
  should `unwatch` before they get a build without it, which can no longer
  remove its VPN configuration.
- iOS does not tell the function which network it joined: `network` is
  `None`.
- iOS asks the user to allow access to the local network the first time the
  function connects to something on it, which may be with the app closed. Say
  why in `NSLocalNetworkUsageDescription`, in the app's
  `src-tauri/Info.ios.plist`: without it, the prompt gives "(null)" as the
  reason. An app that connects to the hub itself when the user sets it up gets
  the prompt out of the way at a moment that makes sense to them.

## Android

**Not ready to use.** It has never run on a device, and from reading it: with
the app closed, Android 12 and later refuse the foreground service, so the
function runs for 8 seconds at a time; watching other networks or another
`config` has no effect while it runs; and it is not started again when Android
kills it.

- `watch` registers a network callback with a `PendingIntent`, so Android
  wakes the app on every Wi-Fi it joins. When the network is one of the
  watched ones, the plugin starts a foreground service in a process of its
  own (`:networkwake`), which loads the app's library and runs
  `#[network_joined]`. When the network is lost, the plugin ends that
  process, as iOS does. Android drops the callback on reboot and app
  updates, so the plugin registers it again then.
- Reading the network's SSID needs location access
  (`ACCESS_FINE_LOCATION`, and `ACCESS_BACKGROUND_LOCATION` for a closed
  app), which the app must request itself. Without it, only `networks: []`
  (every Wi-Fi network) matches.
- Android 12 and later may refuse to start a foreground service from the
  background. The plugin then runs the function for 8 seconds within the
  broadcast instead, and then ends the process. Android 15 limits `dataSync` services to 6 hours a
  day.

## Example

`examples/tauri-app` stays connected to a hub on the local network and shows
each line the hub sends as a notification, also with the app closed. It
builds with `vpn-stand-in` by default.

```sh
node examples/tauri-app/hub.mjs          # on a computer on the Wi-Fi; type lines to send
cd examples/tauri-app && pnpm install
APPLE_DEVELOPMENT_TEAM=<team> pnpm tauri ios init
pnpm tauri ios build --debug
```

In the app: Allow notifications, enter the Wi-Fi name and the hub's address,
then Watch.

## Tests

`e2e` drives the example on a real iPhone with WebdriverIO and Appium: the
simulator cannot run network extensions. It runs the hub itself, and checks
that the function runs with the app closed, delivers a notification, ends off
the network, starts again back on it, and ends for good once unwatched.

```sh
cd e2e && pnpm install
APPLE_DEVELOPMENT_TEAM=<team> pnpm ios
```

The iPhone must be plugged in, in English, without a passcode, and on the same
Wi-Fi as the computer. The test turns its Wi-Fi off and on, and uninstalls the
example at the end. `E2E_IOS_UDID` picks an iPhone when several are plugged
in, `E2E_HOST` the computer's address when it is on several networks, and
`E2E_SKIP_BUILD=1` tests the app as last built. Screenshots of failures and
Appium's log are in `e2e/.cache`.
