use tauri_ios_app_extension::{Entitlement, Extension, APP_GROUPS};

const COMMANDS: &[&str] = &["watch", "unwatch", "status"];

const LOCAL_PUSH_ENTITLEMENTS: &[Entitlement] = &[Entitlement::Includes(
  "com.apple.developer.networking.networkextension",
  "app-push-provider",
)];
const LOCAL_PUSH: Extension = Extension {
  target: "NetworkWakePush",
  extension_point: "com.apple.networkextension.app-push",
  principal_class: "NetworkWakePushProvider",
  link_symbol: "tauri_network_wake_push_provider",
  app_group: true,
  entitlements: LOCAL_PUSH_ENTITLEMENTS,
};

const TUNNEL_ENTITLEMENTS: &[Entitlement] = &[Entitlement::Includes(
  "com.apple.developer.networking.networkextension",
  "packet-tunnel-provider",
)];
const TUNNEL: Extension = Extension {
  target: "NetworkWakeTunnel",
  extension_point: "com.apple.networkextension.packet-tunnel",
  principal_class: "NetworkWakeTunnelProvider",
  link_symbol: "tauri_network_wake_tunnel_provider",
  app_group: true,
  entitlements: TUNNEL_ENTITLEMENTS,
};

fn main() {
  let vpn_stand_in = std::env::var_os("CARGO_FEATURE_VPN_STAND_IN").is_some();
  let extension = if vpn_stand_in { &TUNNEL } else { &LOCAL_PUSH };
  let app_group = tauri_ios_app_extension::ensure(extension);
  #[cfg(target_os = "macos")]
  if let Some(app_group) = app_group {
    // The app needs the extension's entitlements too: it saves its configuration.
    let updated = tauri_ios_app_extension::exclusively(|| {
      tauri_plugin::mobile::update_entitlements(|entitlements| {
        for entitlement in [Entitlement::Includes(APP_GROUPS, &app_group)]
          .into_iter()
          .chain(extension.entitlements.iter().copied())
        {
          if let Err(err) = tauri_ios_app_extension::add_entitlement(entitlements, entitlement) {
            println!("cargo:warning=Could not update the app's entitlements: {err}");
          }
        }
      })
    });
    if let Err(err) = updated {
      println!("cargo:warning=Could not update the app's entitlements: {err}");
    }
  }
  tauri_plugin::Builder::new(COMMANDS)
    .android_path("android")
    .ios_path("ios")
    .build();
}
