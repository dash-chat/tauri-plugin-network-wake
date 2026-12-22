//! Runs a Tauri app's Rust code in the background while the device is on
//! one of the networks the app watches, also when the app is not running.
//!
//! The app picks the networks, and a configuration for them, with [`watch`]
//! (or `watch()` from JS), and marks the function that runs on them with
//! [`network_joined`]:
//!
//! ```ignore
//! #[tauri_plugin_network_wake::network_joined]
//! fn network_joined(context: NetworkWakeContext) {
//!   // Connect to the hub in `context.config`, sync.
//! }
//! ```
//!
//! It runs on a thread of its own, in a process without Tauri, and may block
//! for as long as it likes. It is never told to stop: the process ends when
//! the device leaves the network, so what it does must be safe to cut off at
//! any point.
//!
//! - iOS: a Local Push Connectivity extension (`NEAppPushProvider`), which
//!   the plugin adds to the app's Xcode project. It needs the
//!   `app-push-provider` entitlement, which only Apple grants. Until then,
//!   the `vpn-stand-in` feature runs it from a VPN On Demand extension that
//!   routes nothing.
//! - Android: a network callback wakes the app when it joins a Wi-Fi, and a
//!   foreground service in a process of its own runs the function while it
//!   stays on a watched one. [`network_wake_foreground_notification`] names
//!   the notification that service shows.
//!
//! [`watch`]: NetworkWake::watch
use serde::{Deserialize, Serialize};
use tauri::{
  plugin::{Builder, TauriPlugin},
  AppHandle, Manager, Runtime,
};

#[doc(hidden)]
#[path = "private/mod.rs"]
pub mod __private;
mod context;
mod error;
#[cfg(mobile)]
#[path = "mobile.rs"]
mod imp;
#[cfg(not(mobile))]
#[path = "unsupported.rs"]
mod imp;

pub use context::{ForegroundNotification, NetworkWakeContext};
pub use error::{Error, Result};
pub use imp::NetworkWake;
pub use tauri_plugin_network_wake_macros::{network_joined, network_wake_foreground_notification};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WatchOptions {
  /// The SSIDs of the Wi-Fi networks to run on, at most 10 on iOS. On
  /// Android, an empty list means every Wi-Fi network.
  pub networks: Vec<String>,
  /// Also run on wired Ethernet networks: iOS 26 and later only.
  #[serde(default)]
  pub ethernet: bool,
  /// Handed to the background handler as is: how to reach the hub, say.
  #[serde(default)]
  pub config: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
  /// Whether some networks are watched.
  pub watching: bool,
  pub networks: Vec<String>,
  /// Whether the background handler runs now, the device being on one of
  /// the networks.
  pub active: bool,
}

pub trait NetworkWakeExt<R: Runtime> {
  fn network_wake(&self) -> &NetworkWake<R>;
}

impl<R: Runtime, T: Manager<R>> NetworkWakeExt<R> for T {
  fn network_wake(&self) -> &NetworkWake<R> {
    self.state::<NetworkWake<R>>().inner()
  }
}

/// Run the app's background handler on these networks from now on, in
/// place of the ones watched so far.
#[tauri::command]
async fn watch<R: Runtime>(app: AppHandle<R>, options: WatchOptions) -> Result<()> {
  app.network_wake().watch(options).await
}

/// Stop watching networks, stopping the handler if it runs.
#[tauri::command]
async fn unwatch<R: Runtime>(app: AppHandle<R>) -> Result<()> {
  app.network_wake().unwatch().await
}

#[tauri::command]
async fn status<R: Runtime>(app: AppHandle<R>) -> Result<Status> {
  app.network_wake().status().await
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
  Builder::new("network-wake")
    .invoke_handler(tauri::generate_handler![watch, unwatch, status])
    .setup(|app, api| {
      app.manage(imp::init(app, api)?);
      Ok(())
    })
    .build()
}
