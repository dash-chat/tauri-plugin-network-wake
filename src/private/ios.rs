use std::ffi::{c_char, CStr};

use crate::context::{run_joined, JoinedHandler};

/// # Safety
/// `context` must be a valid, NUL-terminated string.
pub unsafe fn joined(context: *const c_char, handler: JoinedHandler) {
  let context = unsafe { CStr::from_ptr(context) }.to_string_lossy();
  run_joined(&context, handler);
}
