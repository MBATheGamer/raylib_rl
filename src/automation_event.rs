#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutomationEvent {
  pub frame: u32,
  pub event_type: u32,
  pub params: [i32; 4],
}

impl AutomationEvent {
  pub fn play(&self) {
    unsafe { crate::ffi::PlayAutomationEvent(*self) }
  }
}
