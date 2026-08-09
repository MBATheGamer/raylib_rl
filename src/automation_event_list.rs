use std::{ffi::CString, ops::Index};

use crate::automation_event::AutomationEvent;

#[repr(C)]
#[derive(Clone)]
pub struct AutomationEventList {
  pub capacity: u32,
  pub count: u32,
  events: *mut AutomationEvent,
}

impl AutomationEventList {
  pub fn load(file_name: &str) -> AutomationEventList {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::LoadAutomationEventList(file_name.as_ptr()) }
  }

  pub fn export(&self, file_name: &str) -> bool {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::ExportAutomationEventList(self.clone(), file_name.as_ptr()) }
  }

  pub fn set(&mut self) {
    unsafe { crate::ffi::SetAutomationEventList(self) }
  }
}

impl Index<usize> for AutomationEventList {
  type Output = AutomationEvent;

  fn index(&self, index: usize) -> &AutomationEvent {
    unsafe { &*self.events.add(index) }
  }
}

impl Drop for AutomationEventList {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadAutomationEventList(self.clone()) }
  }
}
