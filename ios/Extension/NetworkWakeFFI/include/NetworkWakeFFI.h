#pragma once

// Exported by the app crate's `#[network_joined]` function: starts it on a
// thread of its own and returns.
void tauri_plugin_network_wake_joined(const char *context);
