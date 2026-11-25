#[repr(i32)]
/// Trace log level
/// NOTE: Organized by priority level
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum TraceLogLevel {
  /// Display all logs
  All = 0,

  /// Trace logging, intended for internal use only
  Trace,

  /// Debug logging, used for internal debugging, it should be disabled on release builds
  Debug,

  /// Info logging, used for program execution info
  Info,

  /// Warning logging, used on recoverable failures
  Warning,

  /// Error logging, used on unrecoverable failures
  Error,

  /// Fatal logging, used to abort program: exit(EXIT_FAILURE)
  Fatal,

  /// Disable logging
  None,
}

impl TraceLogLevel {
  /// Set the current threshold (minimum) log level
  pub fn set(&self) {
    unsafe { crate::ffi::SetTraceLogLevel(*self) };
  }

  // Show trace log messages
  pub fn show_message(&self, text: &str) {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid text");

    unsafe { crate::ffi::TraceLog(*self, text.as_ptr()) };
  }
}
