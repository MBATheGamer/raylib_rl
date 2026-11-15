#[repr(C)]
#[derive(Clone, Copy)]
/// Automation event list
pub struct AutomationEventList {
  /// Events max entries
  pub(crate) capacity: u32,

  /// Events entries count
  pub(crate) count: u32,

  /// Events entries
  pub(crate) events: *mut crate::prelude::AutomationEvent,
}

impl AutomationEventList {
  pub fn count(&self) -> u32 {
    return self.count;
  }

  pub fn export(&self, file_name: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::ExportAutomationEventList(*self, file_name.as_ptr()) }
  }

  pub fn set(&mut self) {
    unsafe { crate::ffi::SetAutomationEventList(self) }
  }
}

impl std::ops::Index<usize> for AutomationEventList {
  type Output = crate::prelude::AutomationEvent;

  fn index(&self, index: usize) -> &crate::prelude::AutomationEvent {
    return unsafe { &*self.events.add(index) };
  }
}
