use std::{
  ffi::CString,
  ops::{Deref, DerefMut},
};

#[derive(Clone, Default)]
pub struct Texture {
  pub(crate) raw: crate::ffi::Texture,
}

impl Texture {
  pub fn load(file_name: &str) -> Texture {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadTexture(file_name.as_ptr()) };

    return Texture { raw };
  }
}

impl Drop for Texture {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadTexture(self.raw) };
  }
}

impl Deref for Texture {
  type Target = crate::ffi::Texture;

  fn deref(&self) -> &crate::ffi::Texture {
    return &self.raw;
  }
}

impl DerefMut for Texture {
  fn deref_mut(&mut self) -> &mut crate::ffi::Texture {
    return &mut self.raw;
  }
}
