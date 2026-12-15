#[derive(Clone)]
/// Shader struct
pub struct Shader {
  pub(crate) raw: crate::ffi::Shader,
}

impl Shader {
  /// Load shader from files and bind default locations
  pub fn load(vs_file_name: &str, fs_file_name: &str) -> Shader {
    let vs_file = std::fs::read_to_string(vs_file_name).expect("[ERROR] Expecting a valid file");
    let fs_file = std::fs::read_to_string(fs_file_name).expect("[ERROR] Expecting a valid file");

    let vs_code = std::ffi::CString::new(vs_file).expect("[ERROR] Expecting a valid string");
    let fs_code = std::ffi::CString::new(fs_file).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadShaderFromMemory(vs_code.as_ptr(), fs_code.as_ptr()) };

    return Shader { raw };
  }

  /// Load shader from code strings and bind default locations
  pub fn load_from_memory(vs_code: &str, fs_code: &str) -> Shader {
    let vs_code = std::ffi::CString::new(vs_code).expect("[ERROR] Expecting a valid string");
    let fs_code = std::ffi::CString::new(fs_code).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadShaderFromMemory(vs_code.as_ptr(), fs_code.as_ptr()) };

    return Shader { raw };
  }
}

impl Drop for Shader {
  /// Unload shader from GPU memory (VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadShader(self.raw) };
  }
}

impl std::ops::Deref for Shader {
  type Target = crate::ffi::Shader;

  fn deref(&self) -> &crate::ffi::Shader {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Shader {
  fn deref_mut(&mut self) -> &mut crate::ffi::Shader {
    return &mut self.raw;
  }
}
