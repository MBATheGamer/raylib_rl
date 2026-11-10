// TODO: Need a re-check

use std::{
  ffi::CString,
  ops::{Deref, DerefMut},
};

pub struct Model {
  pub(crate) raw: crate::ffi::Model,
}

impl Model {
  pub fn load(file_name: &str) -> Model {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return Model {
      raw: unsafe { crate::ffi::LoadModel(file_name.as_ptr()) },
    };
  }
}

impl Drop for Model {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadModel(self.raw) }
  }
}

impl Deref for Model {
  type Target = crate::ffi::Model;

  fn deref(&self) -> &crate::ffi::Model {
    return &self.raw;
  }
}

impl DerefMut for Model {
  fn deref_mut(&mut self) -> &mut crate::ffi::Model {
    return &mut self.raw;
  }
}
