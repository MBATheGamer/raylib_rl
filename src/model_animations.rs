#[derive(Clone)]
/// ModelAnimations, container of full animation sequences
pub struct ModelAnimations {
  ptr: *mut crate::ffi::ModelAnimation,
  len: usize,
}

impl ModelAnimations {
  /// Load model animations from file
  pub fn load(file_name: &str) -> ModelAnimations {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut anim_count = 0;

    let ptr = unsafe { crate::ffi::LoadModelAnimations(file_name.as_ptr(), &mut anim_count) };

    return ModelAnimations {
      ptr,
      len: anim_count as usize,
    };
  }

  /// Get animations length
  pub fn len(&self) -> usize {
    return self.len;
  }

  /// Check if collection have animations
  pub fn is_empty(&self) -> bool {
    return self.len == 0 || self.ptr.is_null();
  }
}

impl Drop for ModelAnimations {
  /// Unload animation array data
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadModelAnimations(self.ptr, self.len as i32) };
  }
}

impl std::ops::Index<usize> for ModelAnimations {
  type Output = crate::ffi::ModelAnimation;

  /// Get animation by index
  fn index(&self, index: usize) -> &crate::ffi::ModelAnimation {
    return unsafe { &*self.ptr.add(index) };
  }
}
