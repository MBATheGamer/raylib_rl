use crate::automation_event::AutomationEvent;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AutomationEventList {
  pub capacity: u32,
  pub count: u32,
  events: *mut AutomationEvent,
}
