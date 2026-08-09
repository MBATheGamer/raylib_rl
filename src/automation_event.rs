#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutomationEvent {
  pub frame: u32,
  pub event_type: u32,
  pub params: [i32; 4],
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

  pub fn play(&self) {
    unsafe { crate::ffi::PlayAutomationEvent(*self) }
  }
}
