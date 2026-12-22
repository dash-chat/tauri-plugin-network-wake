use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::{Status, WatchOptions};

pub fn init<R: Runtime, C: DeserializeOwned>(
  app: &AppHandle<R>,
  _api: PluginApi<R, C>,
) -> crate::Result<NetworkWake<R>> {
  Ok(NetworkWake(app.clone()))
}

pub struct NetworkWake<R: Runtime>(#[allow(dead_code)] AppHandle<R>);

impl<R: Runtime> NetworkWake<R> {
  pub async fn watch(&self, _options: WatchOptions) -> crate::Result<()> {
    Err(crate::Error::Unsupported)
  }

  pub async fn unwatch(&self) -> crate::Result<()> {
    Err(crate::Error::Unsupported)
  }

  pub async fn status(&self) -> crate::Result<Status> {
    Err(crate::Error::Unsupported)
  }
}
