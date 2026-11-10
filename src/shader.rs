use std::{
  ffi::CString,
  ops::{Deref, DerefMut},
};

pub struct Shader {
  pub(crate) raw: crate::ffi::Shader,
}

impl Shader {
  pub fn load(vs_file_name: &str, fs_file_name: &str) -> Shader {
    let vs_file_name = CString::new(vs_file_name).expect("[ERROR] Expecting a valid string");
    let fs_file_name = CString::new(fs_file_name).expect("[ERROR] Expecting a valid string");

    let vs_file_name = if vs_file_name.is_empty() {
      std::ptr::null()
    } else {
      vs_file_name.as_ptr()
    };

    let fs_file_name = if fs_file_name.is_empty() {
      std::ptr::null()
    } else {
      fs_file_name.as_ptr()
    };

    let raw = unsafe { crate::ffi::LoadShader(vs_file_name, fs_file_name) };

    return Shader { raw };
  }
}

impl Drop for Shader {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadShader(self.raw) };
  }
}

impl Deref for Shader {
  type Target = crate::ffi::Shader;

  fn deref(&self) -> &crate::ffi::Shader {
    return &self.raw;
  }
}

impl DerefMut for Shader {
  fn deref_mut(&mut self) -> &mut crate::ffi::Shader {
    return &mut self.raw;
  }
}
