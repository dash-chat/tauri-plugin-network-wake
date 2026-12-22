// swift-tools-version:5.5
import PackageDescription

let package = Package(
  name: "tauri-plugin-network-wake",
  platforms: [.iOS(.v15)],
  products: [
    .library(
      name: "tauri-plugin-network-wake",
      type: .static,
      targets: ["tauri-plugin-network-wake", "NetworkWakeExtension"])
  ],
  dependencies: [
    .package(name: "Tauri", path: "../.tauri/tauri-api")
  ],
  targets: [
    .target(
      name: "tauri-plugin-network-wake",
      dependencies: [.byName(name: "Tauri")],
      path: "Sources"),
    // The network extension's principal classes. The extension target the
    // build script adds to the app links them out of libapp.a.
    .target(
      name: "NetworkWakeExtension",
      dependencies: ["NetworkWakeFFI"],
      path: "Extension/NetworkWakeExtension"),
    .target(
      name: "NetworkWakeFFI",
      path: "Extension/NetworkWakeFFI"),
  ]
)
