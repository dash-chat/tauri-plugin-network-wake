use std::time::Duration;

use tauri_plugin_network_wake::{ForegroundNotification, NetworkWakeContext};
use tauri_plugin_notification::NotificationData;
use tokio::{
  io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
  net::TcpStream,
};

const RECONNECT_AFTER: Duration = Duration::from_secs(5);

/// Stays connected to the hub while on its network, and shows every line the
/// hub sends as a notification.
#[tauri_plugin_network_wake::network_joined]
fn network_joined(context: NetworkWakeContext) {
  let Some(hub) = context.config["hub"].as_str().map(str::to_owned) else {
    return;
  };
  let runtime = tokio::runtime::Builder::new_current_thread()
    .enable_all()
    .build()
    .expect("could not start a runtime");
  runtime.block_on(async {
    loop {
      if let Err(err) = relay(&hub).await {
        eprintln!("hub {hub}: {err}");
      }
      tokio::time::sleep(RECONNECT_AFTER).await;
    }
  });
}

#[tauri_plugin_network_wake::network_wake_foreground_notification]
fn foreground_notification(_context: NetworkWakeContext) -> ForegroundNotification {
  ForegroundNotification {
    title: "Connected to the hub".into(),
    ..Default::default()
  }
}

async fn relay(hub: &str) -> std::io::Result<()> {
  let mut stream = TcpStream::connect(hub).await?;
  stream.write_all(b"hello from network-wake\n").await?;
  let mut lines = BufReader::new(stream).lines();
  while let Some(line) = lines.next_line().await? {
    let notification = NotificationData {
      title: Some("Hub".into()),
      body: Some(line),
      ..Default::default()
    };
    if let Err(err) = tauri_plugin_notification::show(&notification) {
      eprintln!("could not show {notification:?}: {err}");
    }
  }
  Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
  tauri::Builder::default()
    .plugin(tauri_plugin_notification::init())
    .plugin(tauri_plugin_network_wake::init())
    .run(tauri::generate_context!())
    .expect("error while running tauri application");
}
