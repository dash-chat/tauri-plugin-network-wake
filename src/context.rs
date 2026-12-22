use std::{
  path::PathBuf,
  sync::atomic::{AtomicBool, Ordering},
};

use serde::{Deserialize, Serialize};

/// What the app's `#[network_joined]` function runs with.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkWakeContext {
  /// The SSID of the network the device joined, on Android when the app may
  /// read it. iOS does not tell.
  pub network: Option<String>,
  /// The `config` the app watched the networks with.
  pub config: serde_json::Value,
  /// A directory the app shares with the handler: the App Group container
  /// (`group.<bundle id>`) on iOS, the app's files dir on Android.
  pub data_dir: PathBuf,
}

/// What Android's foreground service shows while the handler runs, which
/// Android requires. The app's `#[network_wake_foreground_notification]`
/// returns it.
#[derive(Debug, Clone, Default, Serialize)]
pub struct ForegroundNotification {
  /// The app's name when empty.
  pub title: String,
  pub body: Option<String>,
  /// The name of a drawable resource; the app's icon when unset.
  pub icon: Option<String>,
}

#[cfg_attr(not(mobile), allow(dead_code))]
pub(crate) type JoinedHandler = fn(NetworkWakeContext);

#[cfg_attr(not(mobile), allow(dead_code))]
/// Runs `handler` on a thread of its own, once per process: the process ends
/// when the device leaves the network.
pub(crate) fn run_joined(context: &str, handler: JoinedHandler) {
  static STARTED: AtomicBool = AtomicBool::new(false);
  let context: NetworkWakeContext = match serde_json::from_str(context) {
    Ok(context) => context,
    Err(err) => {
      eprintln!("network-wake: unreadable context {context}: {err}");
      return;
    }
  };
  if STARTED.swap(true, Ordering::SeqCst) {
    return;
  }
  let spawned = std::thread::Builder::new()
    .name("network-wake".into())
    .spawn(move || handler(context));
  if let Err(err) = spawned {
    eprintln!("network-wake: could not start the handler's thread: {err}");
  }
}
