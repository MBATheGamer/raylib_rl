#[derive(Clone)]
/// Music, audio stream, anything longer than ~10 seconds should be streamed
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

  /// Load music stream from data
  pub fn load_from_memory(file_type: &str, data: &[u8]) -> Music {
    let file_type = std::ffi::CString::new(file_type).expect("[ERROR] Expecting a valid path");

    let raw = unsafe {
      crate::ffi::LoadMusicStreamFromMemory(file_type.as_ptr(), data.as_ptr(), data.len() as i32)
    };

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
