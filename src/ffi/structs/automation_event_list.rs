#[repr(C)]
#[derive(Clone, Copy)]
/// Automation event list
pub struct AutomationEventList {
  /// Events max entries
  pub(crate) capacity: std::ffi::c_uint,

  /// Events entries count
  pub(crate) count: std::ffi::c_uint,

  /// Events entries
  pub(crate) events: *mut crate::prelude::AutomationEvent,
}

impl AutomationEventList {
  pub fn count(&self) -> u32 {
    return self.count;
  }

  /// Export automation events list as text file
  pub fn export(&self, file_name: &str) -> bool {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::ExportAutomationEventList(*self, file_name.as_ptr()) };
  }

  /// Set automation event list to record to
  pub fn set(&mut self) {
    unsafe { crate::ffi::SetAutomationEventList(self) };
  }
}

impl std::ops::Index<usize> for AutomationEventList {
  type Output = crate::prelude::AutomationEvent;

  fn index(&self, index: usize) -> &crate::prelude::AutomationEvent {
    return unsafe { &*self.events.add(index) };
  }
}
