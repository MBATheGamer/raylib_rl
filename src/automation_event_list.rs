#[derive(Clone)]
/// Automation event list
pub struct AutomationEventList {
  pub(crate) raw: crate::ffi::AutomationEventList,
}

impl AutomationEventList {
  /// Load automation events list from file
  pub fn load(file_name: &str) -> AutomationEventList {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadAutomationEventList(file_name.as_ptr()) };

    return AutomationEventList { raw };
  }
}

impl Drop for AutomationEventList {
  /// Unload automation events list from file
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadAutomationEventList(self.raw) }
  }
}

impl std::ops::Deref for AutomationEventList {
  type Target = crate::ffi::AutomationEventList;

  fn deref(&self) -> &crate::ffi::AutomationEventList {
    return &self.raw;
  }
}

impl std::ops::DerefMut for AutomationEventList {
  fn deref_mut(&mut self) -> &mut crate::ffi::AutomationEventList {
    return &mut self.raw;
  }
}
