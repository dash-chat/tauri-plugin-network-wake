//! What the `#[network_joined]` and `#[network_wake_foreground_notification]`
//! expansions call. Not part of the API.

#[cfg(target_os = "android")]
pub mod android;
#[cfg(target_os = "ios")]
pub mod ios;
