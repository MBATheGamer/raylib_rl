use std::{
  ffi::CString,
  ops::{Deref, DerefMut},
};

#[derive(Clone)]
pub struct Music {
  pub(crate) raw: crate::ffi::Music,
}

impl Music {
  pub fn load(file_name: &str) -> Music {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadMusicStream(file_name.as_ptr()) };

    return Music { raw };
  }
}

impl Drop for Music {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMusicStream(self.raw) };
  }
}

impl Deref for Music {
  type Target = crate::ffi::Music;

  fn deref(&self) -> &crate::ffi::Music {
    return &self.raw;
  }
}

impl DerefMut for Music {
  fn deref_mut(&mut self) -> &mut crate::ffi::Music {
    return &mut self.raw;
  }
}
