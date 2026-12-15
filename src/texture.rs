#[derive(Clone, Default)]
/// Texture, tex data stored in GPU memory (VRAM)
pub struct Texture {
  pub(crate) raw: crate::ffi::Texture,
}

impl Texture {
  /// Load texture from file into GPU memory (VRAM)
  pub fn load(file_name: &str) -> Texture {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    let raw = unsafe { crate::ffi::LoadTexture(file_name.as_ptr()) };

    return Texture { raw };
  }
}

impl Drop for Texture {
  /// Unload texture from GPU memory (VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadTexture(self.raw) };
  }
}

impl std::ops::Deref for Texture {
  type Target = crate::ffi::Texture;

  fn deref(&self) -> &crate::ffi::Texture {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Texture {
  fn deref_mut(&mut self) -> &mut crate::ffi::Texture {
    return &mut self.raw;
  }
}
