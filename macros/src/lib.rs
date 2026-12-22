use proc_macro::TokenStream;
use quote::quote;
use syn::{parse_macro_input, ItemFn};

/// Exports `fn(NetworkWakeContext)` as the function that runs while the
/// device is on a watched network.
#[proc_macro_attribute]
pub fn network_joined(_args: TokenStream, input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as ItemFn);
  let name = &input.sig.ident;
  quote! {
    // Only the iOS and Android exports below call it.
    #[cfg_attr(not(any(target_os = "ios", target_os = "android")), allow(dead_code))]
    #input

    #[cfg(target_os = "ios")]
    #[no_mangle]
    unsafe extern "C" fn tauri_plugin_network_wake_joined(context: *const ::std::ffi::c_char) {
      ::tauri_plugin_network_wake::__private::ios::joined(context, #name)
    }

    #[cfg(target_os = "android")]
    #[no_mangle]
    extern "system" fn Java_org_dashchat_networkwake_NetworkWakeNative_joined<'local>(
      env: ::tauri_plugin_network_wake::__private::android::JNIEnv<'local>,
      class: ::tauri_plugin_network_wake::__private::android::JClass<'local>,
      context: ::tauri_plugin_network_wake::__private::android::JString<'local>,
    ) {
      ::tauri_plugin_network_wake::__private::android::joined(env, class, context, #name)
    }
  }
  .into()
}

/// Exports `fn(NetworkWakeContext) -> ForegroundNotification` as the notification
/// Android shows while the handler runs in its foreground service.
#[proc_macro_attribute]
pub fn network_wake_foreground_notification(_args: TokenStream, input: TokenStream) -> TokenStream {
  let input = parse_macro_input!(input as ItemFn);
  let name = &input.sig.ident;
  quote! {
    // Only the Android export below calls it.
    #[cfg_attr(not(target_os = "android"), allow(dead_code))]
    #input

    #[cfg(target_os = "android")]
    #[no_mangle]
    extern "system" fn Java_org_dashchat_networkwake_NetworkWakeNative_foregroundNotification<'local>(
      env: ::tauri_plugin_network_wake::__private::android::JNIEnv<'local>,
      class: ::tauri_plugin_network_wake::__private::android::JClass<'local>,
      context: ::tauri_plugin_network_wake::__private::android::JString<'local>,
    ) -> ::tauri_plugin_network_wake::__private::android::JString<'local> {
      ::tauri_plugin_network_wake::__private::android::foreground_notification(env, class, context, #name)
    }
  }
  .into()
}
