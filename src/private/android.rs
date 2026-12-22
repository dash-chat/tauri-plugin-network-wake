pub use jni::{
  objects::{JClass, JString},
  JNIEnv,
};

use crate::{
  context::{run_joined, JoinedHandler},
  ForegroundNotification, NetworkWakeContext,
};

pub fn joined(mut env: JNIEnv, _class: JClass, context: JString, handler: JoinedHandler) {
  let context: Option<String> = env.get_string(&context).ok().map(Into::into);
  if let Some(context) = context {
    run_joined(&context, handler);
  }
}

pub fn foreground_notification<'local>(
  mut env: JNIEnv<'local>,
  _class: JClass<'local>,
  context: JString<'local>,
  handler: fn(NetworkWakeContext) -> ForegroundNotification,
) -> JString<'local> {
  let json = env
    .get_string(&context)
    .ok()
    .map(String::from)
    .and_then(|context| serde_json::from_str(&context).ok())
    .and_then(|context| serde_json::to_string(&handler(context)).ok())
    .unwrap_or_default();
  env.new_string(json).unwrap_or_default()
}
