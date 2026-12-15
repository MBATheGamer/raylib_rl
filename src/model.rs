#[derive(Clone)]
/// Model, meshes, materials and animation data
pub struct Model {
  pub(crate) raw: crate::ffi::Model,
}

impl Model {
  /// Load model from files (meshes and materials)
  pub fn load(file_name: &str) -> Model {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadModel(file_name.as_ptr()) };

    return Model { raw };
  }
}

impl Drop for Model {
  /// Unload model (including meshes) from memory (RAM and/or VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadModel(self.raw) };
  }
}

impl std::ops::Deref for Model {
  type Target = crate::ffi::Model;

  fn deref(&self) -> &crate::ffi::Model {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Model {
  fn deref_mut(&mut self) -> &mut crate::ffi::Model {
    return &mut self.raw;
  }
}
