pub struct Wave {
  pub(crate) raw: crate::ffi::Wave,
}

impl Wave {
  /// Load wave data from file
  pub fn load(file_name: &str) -> Wave {
    let file_name =
      std::ffi::CString::new(file_name).expect("[ERROR] `Wave::load`: Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadWave(file_name.as_ptr()) };

    return Wave { raw };
  }
}

impl Drop for Wave {
  /// Unload wave data
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadWave(self.raw) };
  }
}

impl std::ops::Deref for Wave {
  type Target = crate::ffi::Wave;

  fn deref(&self) -> &crate::ffi::Wave {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Wave {
  fn deref_mut(&mut self) -> &mut crate::ffi::Wave {
    return &mut self.raw;
  }
}
