#[repr(C)]
// Automation event
#[derive(Clone, Copy)]
pub struct AutomationEvent {
  // Event frame
  pub(crate) frame: u32,

  // Event type (AutomationEventType)
  pub(crate) event_type: crate::prelude::AutomationEventType,

  // Event parameters (if required)
  pub(crate) params: [i32; 4],
}

impl AutomationEvent {
  pub fn set_base_frame(frame: i32) {
    unsafe { crate::ffi::SetAutomationEventBaseFrame(frame) }
  }

  pub fn start_recording() {
    unsafe { crate::ffi::StartAutomationEventRecording() }
  }

  pub fn stop_recording() {
    unsafe { crate::ffi::StopAutomationEventRecording() }
  }

  pub fn frame(&self) -> u32 {
    return self.frame;
  }

  pub fn event_type(&self) -> crate::prelude::AutomationEventType {
    return self.event_type;
  }

  pub fn play(&self) {
    unsafe { crate::ffi::PlayAutomationEvent(*self) }
  }
}
