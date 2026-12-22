use serde::{de::DeserializeOwned, Serialize};
use tauri::{
  plugin::{PluginApi, PluginHandle},
  AppHandle, Runtime,
};

use crate::{Status, WatchOptions};

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_network_wake);

pub fn init<R: Runtime, C: DeserializeOwned>(
  _app: &AppHandle<R>,
  api: PluginApi<R, C>,
) -> crate::Result<NetworkWake<R>> {
  #[cfg(target_os = "ios")]
  let handle = api.register_ios_plugin(init_plugin_network_wake)?;
  #[cfg(target_os = "android")]
  let handle = api.register_android_plugin("org.dashchat.networkwake", "NetworkWakePlugin")?;
  Ok(NetworkWake(handle))
}

/// What the native side keeps for the background handler.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WatchArgs {
  networks: Vec<String>,
  ethernet: bool,
  /// JSON: the native side stores it as a string.
  config: String,
  /// iOS: wake through the VPN stand-in.
  stand_in: bool,
  /// Android: the library that exports the handler, which a background
  /// process loads without Tauri.
  library: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ModeArgs {
  stand_in: bool,
}

impl ModeArgs {
  fn new() -> Self {
    Self {
      stand_in: cfg!(feature = "vpn-stand-in"),
    }
  }
}

pub struct NetworkWake<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> NetworkWake<R> {
  pub async fn watch(&self, options: WatchOptions) -> crate::Result<()> {
    // Local Push would never run, and the stand-in on every Wi-Fi.
    #[cfg(target_os = "ios")]
    if options.networks.is_empty() && (!options.ethernet || cfg!(feature = "vpn-stand-in")) {
      return Err(crate::Error::NoNetworks);
    }
    let args = WatchArgs {
      networks: options.networks,
      ethernet: options.ethernet,
      config: serde_json::to_string(&options.config)?,
      stand_in: cfg!(feature = "vpn-stand-in"),
      library: library_name(),
    };
    self
      .0
      .run_mobile_plugin_async("watch", args)
      .await
      .map_err(Into::into)
  }

  pub async fn unwatch(&self) -> crate::Result<()> {
    self
      .0
      .run_mobile_plugin_async("unwatch", ModeArgs::new())
      .await
      .map_err(Into::into)
  }

  pub async fn status(&self) -> crate::Result<Status> {
    self
      .0
      .run_mobile_plugin_async("status", ModeArgs::new())
      .await
      .map_err(Into::into)
  }
}

/// The name `System.loadLibrary` takes for the shared library this code is
/// in, which is the app's.
#[cfg(target_os = "android")]
fn library_name() -> Option<String> {
  let mut info: libc::Dl_info = unsafe { std::mem::zeroed() };
  let found = unsafe { libc::dladdr(library_name as *const libc::c_void, &mut info) };
  if found == 0 || info.dli_fname.is_null() {
    return None;
  }
  let path = unsafe { std::ffi::CStr::from_ptr(info.dli_fname) }.to_string_lossy();
  let file = path.rsplit('/').next()?;
  Some(file.strip_prefix("lib")?.strip_suffix(".so")?.to_string())
}

#[cfg(not(target_os = "android"))]
fn library_name() -> Option<String> {
  None
}
