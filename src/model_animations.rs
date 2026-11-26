// TODO: Need a re-check

use std::ffi::CString;

pub struct ModelAnimations {
  ptr: *mut crate::ffi::ModelAnimation,
  len: usize,
}

impl ModelAnimations {
  pub fn load(file_name: &str) -> ModelAnimations {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut anim_count = 0;

    let ptr = unsafe { crate::ffi::LoadModelAnimations(file_name.as_ptr(), &mut anim_count) };

    ModelAnimations {
      ptr,
      len: anim_count as usize,
    }
  }

  pub fn get(&self, index: usize) -> Option<crate::ffi::ModelAnimation> {
    if index >= self.len {
      return None;
    }

    let raw = unsafe { *self.ptr.add(index) };

    return Some(raw);
  }

  pub fn len(&self) -> usize {
    return self.len;
  }

  pub fn is_empty(&self) -> bool {
    return self.len == 0 || self.ptr.is_null();
  }
}

impl Drop for ModelAnimations {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadModelAnimations(self.ptr, self.len as i32) };
  }
}
