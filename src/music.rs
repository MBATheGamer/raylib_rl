/// Music struct
#[derive(Clone)]
pub struct Music {
  pub(crate) raw: crate::ffi::Music,
}

impl Music {
  /// Load music stream from file
  pub fn load(file_name: &str) -> Music {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadMusicStream(file_name.as_ptr()) };

    return Music { raw };
  }
}

impl Drop for Music {
  /// Unload music stream
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMusicStream(self.raw) };
  }
}

impl std::ops::Deref for Music {
  type Target = crate::ffi::Music;

  fn deref(&self) -> &crate::ffi::Music {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Music {
  fn deref_mut(&mut self) -> &mut crate::ffi::Music {
    return &mut self.raw;
  }
}
