// TODO: Need a re-check

use std::ffi::CStr;

pub struct ModelAnimation {
  pub(crate) raw: crate::ffi::ModelAnimation,
}

impl ModelAnimation {
  pub fn frame_count(&self) -> i32 {
    return self.raw.frame_count;
  }

  pub fn name(&self) -> &str {
    return unsafe {
      CStr::from_ptr(self.raw.name.as_ptr())
        .to_str()
        .expect("[ERROR] Expecting a valid path")
    };
  }
}
