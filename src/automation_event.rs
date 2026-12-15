#[repr(C)]
/// Automation event
#[derive(Clone, Copy)]
pub struct AutomationEvent {
  /// Event frame
  pub(crate) frame: std::ffi::c_uint,

  /// Event type (AutomationEventType)
  pub(crate) event_type: crate::prelude::AutomationEventType,

  /// Event parameters (if required)
  pub(crate) params: [std::ffi::c_int; 4],
}

impl AutomationEvent {
  pub fn frame(&self) -> u32 {
    return self.frame;
  }

  pub fn event_type(&self) -> crate::prelude::AutomationEventType {
    return self.event_type;
  }

  /// Set automation event internal base frame to start recording
  pub fn set_base_frame(frame: i32) {
    unsafe { crate::ffi::SetAutomationEventBaseFrame(frame) }
  }

  /// Start recording automation events (AutomationEventList must be set)
  pub fn start_recording() {
    unsafe { crate::ffi::StartAutomationEventRecording() }
  }

  /// Stop recording automation events
  pub fn stop_recording() {
    unsafe { crate::ffi::StopAutomationEventRecording() }
  }

  /// Play a recorded automation event
  pub fn play(&self) {
    unsafe { crate::ffi::PlayAutomationEvent(*self) }
  }
}
