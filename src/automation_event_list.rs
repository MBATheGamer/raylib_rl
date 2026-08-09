use std::{ffi::CString, ops::Index};

use crate::automation_event::AutomationEvent;

#[repr(C)]
#[derive(Clone, Copy)]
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
}
