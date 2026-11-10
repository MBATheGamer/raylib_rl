use std::{
  ffi::CString,
  ops::{Deref, DerefMut},
};

pub struct Wave {
  pub(crate) raw: crate::ffi::Wave,
}

impl Wave {
  pub fn load(file_name: &str) -> Wave {
    let file_name = CString::new(file_name).expect("[ERROR] `Wave::load`: Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadWave(file_name.as_ptr()) };

    return Wave { raw };
  }
}

impl Drop for Wave {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadWave(self.raw) };
  }
}

impl Deref for Wave {
  type Target = crate::ffi::Wave;

  fn deref(&self) -> &crate::ffi::Wave {
    return &self.raw;
  }
}

impl DerefMut for Wave {
  fn deref_mut(&mut self) -> &mut crate::ffi::Wave {
    return &mut self.raw;
  }
}
