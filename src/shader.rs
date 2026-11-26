pub struct Shader {
  pub(crate) raw: crate::ffi::Shader,
}

impl Shader {
  /// Load shader from files and bind default locations
  pub fn load(vs_file_name: &str, fs_file_name: &str) -> Shader {
    let vs_file_name =
      std::ffi::CString::new(vs_file_name).expect("[ERROR] Expecting a valid string");
    let fs_file_name =
      std::ffi::CString::new(fs_file_name).expect("[ERROR] Expecting a valid string");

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

  /// Load shader from code strings and bind default locations
  pub fn load_from_memory(vs_code: &str, fs_code: &str) -> Shader {
    let vs_code = std::ffi::CString::new(vs_code).expect("[ERROR] Expecting a valid string");
    let fs_code = std::ffi::CString::new(fs_code).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadShaderFromMemory(vs_code.as_ptr(), fs_code.as_ptr()) };

    return Shader { raw };
  }

  /// Check if shader is valid (loaded on GPU)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsShaderValid(self.raw) };
  }

  /// Get shader attribute location
  pub fn location_attrib(&self, attrib_name: &str) -> i32 {
    let attrib_name =
      std::ffi::CString::new(attrib_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::GetShaderLocationAttrib(self.raw, attrib_name.as_ptr()) };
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
