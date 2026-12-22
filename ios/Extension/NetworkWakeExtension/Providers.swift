import Foundation
import Network
import NetworkExtension
import NetworkWakeFFI
import os

@available(iOS 15.0, *)
private let log = Logger(
  subsystem: Bundle.main.bundleIdentifier ?? "tauri-plugin-network-wake",
  category: "extension"
)

/// The principal class of the Local Push extension: iOS runs it while the
/// device is on one of the watched networks, and ends its process once the
/// device leaves.
@available(iOS 15.0, *)
@objc(NetworkWakePushProvider)
open class NetworkWakePushProvider: NEAppPushProvider {
  open override func start() {
    startJoined(providerConfiguration)
  }

  open override func stop(
    with reason: NEProviderStopReason, completionHandler: @escaping () -> Void
  ) {
    log.info("stopped: \(reason.rawValue, privacy: .public)")
    completionHandler()
  }
}

/// The principal class of the VPN stand-in: VPN On Demand starts it on the
/// watched networks and stops it off them. It routes nothing.
@available(iOS 15.0, *)
@objc(NetworkWakeTunnelProvider)
open class NetworkWakeTunnelProvider: NEPacketTunnelProvider {
  private let wifi = NWPathMonitor(requiredInterfaceType: .wifi)

  open override func startTunnel(
    options: [String: NSObject]?, completionHandler: @escaping (Error?) -> Void
  ) {
    let settings = NEPacketTunnelNetworkSettings(tunnelRemoteAddress: "127.0.0.1")
    let ipv4 = NEIPv4Settings(addresses: ["10.111.0.2"], subnetMasks: ["255.255.255.255"])
    ipv4.includedRoutes = []
    settings.ipv4Settings = ipv4
    setTunnelNetworkSettings(settings) { error in
      completionHandler(error)
      guard error == nil else {
        log.error("tunnel settings failed: \(String(describing: error), privacy: .public)")
        return
      }
      self.stopWithoutWifi()
      startJoined((self.protocolConfiguration as? NETunnelProviderProtocol)?.providerConfiguration)
    }
  }

  /// VPN On Demand only stops the tunnel once the device is on another
  /// network: left with none, it keeps it for when the Wi-Fi is back.
  private func stopWithoutWifi() {
    wifi.pathUpdateHandler = { [weak self] path in
      guard path.status != .satisfied else { return }
      log.info("Wi-Fi is gone")
      self?.cancelTunnelWithError(nil)
    }
    wifi.start(queue: .main)
  }

  open override func stopTunnel(
    with reason: NEProviderStopReason, completionHandler: @escaping () -> Void
  ) {
    log.info("stopped: \(reason.rawValue, privacy: .public)")
    completionHandler()
  }
}

@available(iOS 15.0, *)
private func startJoined(_ providerConfiguration: [String: Any]?) {
  let config = providerConfiguration?["config"] as? String ?? "null"
  let configValue =
    (try? JSONSerialization.jsonObject(with: Data(config.utf8), options: .fragmentsAllowed))
    ?? NSNull()
  guard let dataDir = appGroupContainer()?.path else {
    log.error("no App Group container: is the App Group in both targets' entitlements?")
    return
  }
  let context: [String: Any] = ["network": NSNull(), "config": configValue, "dataDir": dataDir]
  guard let json = try? JSONSerialization.data(withJSONObject: context),
    let jsonString = String(data: json, encoding: .utf8)
  else {
    return
  }
  tauri_plugin_network_wake_joined(jsonString)
}

/// The App Group the build script gave the app and its extension:
/// `group.<app bundle id>`.
func appGroupContainer() -> URL? {
  guard let bundleId = Bundle.main.bundleIdentifier else { return nil }
  let appBundleId = bundleId.split(separator: ".").dropLast().joined(separator: ".")
  return FileManager.default.containerURL(
    forSecurityApplicationGroupIdentifier: "group.\(appBundleId)")
}

/// Linked by name from the extension target, so the linker keeps the principal
/// classes.
@_cdecl("tauri_network_wake_push_provider")
public func linkPushProvider() {}

@_cdecl("tauri_network_wake_tunnel_provider")
public func linkTunnelProvider() {}
