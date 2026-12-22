import Foundation
import NetworkExtension
import SwiftRs
import Tauri

class WatchArgs: Decodable {
  let networks: [String]
  let ethernet: Bool
  /// JSON, handed to the background handler as is.
  let config: String
  let standIn: Bool
}

class ModeArgs: Decodable {
  let standIn: Bool
}

struct Status: Encodable {
  let watching: Bool
  let networks: [String]
  let active: Bool
}

/// The targets the build script adds to the app's Xcode project.
private let pushTarget = "NetworkWakePush"
private let tunnelTarget = "NetworkWakeTunnel"

class NetworkWakePlugin: Plugin {
  @objc public func watch(_ invoke: Invoke) throws {
    guard #available(iOS 15.0, *) else {
      invoke.reject("network wake needs iOS 15")
      return
    }
    let args = try invoke.parseArgs(WatchArgs.self)
    let configuration: [String: Any] = ["config": args.config]
    if args.standIn {
      watchThroughTunnel(args, configuration: configuration, invoke: invoke)
    } else {
      watchThroughLocalPush(args, configuration: configuration, invoke: invoke)
    }
  }

  @objc public func unwatch(_ invoke: Invoke) throws {
    guard #available(iOS 15.0, *) else {
      invoke.resolve()
      return
    }
    let args = try invoke.parseArgs(ModeArgs.self)
    loadManager(standIn: args.standIn) { manager, error in
      guard let manager else {
        settle(invoke, error)
        return
      }
      manager.remove { settle(invoke, $0) }
    }
  }

  @objc public func status(_ invoke: Invoke) throws {
    guard #available(iOS 15.0, *) else {
      invoke.resolve(Status(watching: false, networks: [], active: false))
      return
    }
    let args = try invoke.parseArgs(ModeArgs.self)
    loadManager(standIn: args.standIn) { manager, error in
      if let error {
        invoke.reject(error.localizedDescription)
        return
      }
      invoke.resolve(manager?.status ?? Status(watching: false, networks: [], active: false))
    }
  }

  @available(iOS 15.0, *)
  private func watchThroughLocalPush(
    _ args: WatchArgs, configuration: [String: Any], invoke: Invoke
  ) {
    NEAppPushManager.loadAllFromPreferences { managers, error in
      if let error {
        invoke.reject(error.localizedDescription)
        return
      }
      let manager = managers?.first(where: \.isOurs) ?? NEAppPushManager()
      manager.localizedDescription = appName()
      manager.providerBundleIdentifier = extensionBundleId(pushTarget)
      manager.matchSSIDs = args.networks
      if #available(iOS 26.0, *) {
        manager.matchEthernet = args.ethernet
      }
      manager.providerConfiguration = configuration
      manager.isEnabled = true
      manager.saveToPreferences { settle(invoke, $0) }
    }
  }

  @available(iOS 15.0, *)
  private func watchThroughTunnel(
    _ args: WatchArgs, configuration: [String: Any], invoke: Invoke
  ) {
    NETunnelProviderManager.loadAllFromPreferences { managers, error in
      if let error {
        invoke.reject(error.localizedDescription)
        return
      }
      let manager = managers?.first(where: \.isOurs) ?? NETunnelProviderManager()
      let tunnel = NETunnelProviderProtocol()
      tunnel.providerBundleIdentifier = extensionBundleId(tunnelTarget)
      tunnel.serverAddress = appName()
      tunnel.providerConfiguration = configuration
      manager.protocolConfiguration = tunnel
      manager.localizedDescription = appName()
      let connect = NEOnDemandRuleConnect()
      connect.interfaceTypeMatch = .wiFi
      connect.ssidMatch = args.networks
      let disconnect = NEOnDemandRuleDisconnect()
      disconnect.interfaceTypeMatch = .any
      manager.onDemandRules = [connect, disconnect]
      manager.isOnDemandEnabled = true
      manager.isEnabled = true
      manager.saveToPreferences { settle(invoke, $0) }
    }
  }
}

/// The Local Push manager and the VPN one, as far as this plugin needs them.
private protocol WakeManager {
  var status: Status { get }
  func remove(_ removed: @escaping (Error?) -> Void)
}

@available(iOS 15.0, *)
extension NEAppPushManager: WakeManager {
  var isOurs: Bool { providerBundleIdentifier == extensionBundleId(pushTarget) }

  var status: Status {
    Status(watching: isEnabled, networks: matchSSIDs, active: isActive)
  }

  func remove(_ removed: @escaping (Error?) -> Void) {
    removeFromPreferences(completionHandler: removed)
  }
}

extension NETunnelProviderManager: WakeManager {
  /// An app can have VPN configurations of its own.
  var isOurs: Bool {
    (protocolConfiguration as? NETunnelProviderProtocol)?.providerBundleIdentifier
      == extensionBundleId(tunnelTarget)
  }

  var status: Status {
    let networks = (onDemandRules ?? []).flatMap { ($0 as? NEOnDemandRuleConnect)?.ssidMatch ?? [] }
    return Status(
      watching: isOnDemandEnabled, networks: networks,
      active: connection.status == .connected)
  }

  func remove(_ removed: @escaping (Error?) -> Void) {
    removeFromPreferences(completionHandler: removed)
  }
}

@available(iOS 15.0, *)
private func loadManager(standIn: Bool, _ loaded: @escaping (WakeManager?, Error?) -> Void) {
  if standIn {
    NETunnelProviderManager.loadAllFromPreferences { loaded($0?.first(where: \.isOurs), $1) }
  } else {
    NEAppPushManager.loadAllFromPreferences { loaded($0?.first(where: \.isOurs), $1) }
  }
}

private func settle(_ invoke: Invoke, _ error: Error?) {
  if let error {
    invoke.reject(error.localizedDescription)
  } else {
    invoke.resolve()
  }
}

private func extensionBundleId(_ target: String) -> String {
  "\(Bundle.main.bundleIdentifier ?? "").\(target)"
}

private func appName() -> String {
  Bundle.main.object(forInfoDictionaryKey: "CFBundleDisplayName") as? String
    ?? Bundle.main.object(forInfoDictionaryKey: "CFBundleName") as? String ?? "App"
}

@_cdecl("init_plugin_network_wake")
func initPlugin() -> Plugin {
  return NetworkWakePlugin()
}
