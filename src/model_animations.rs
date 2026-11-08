// TODO: Need a re-check

use std::ffi::CString;

use crate::model_animation::ModelAnimation;

pub struct ModelAnimations {
  ptr: *mut crate::ffi::ModelAnimation,
  _len: usize,
}

impl ModelAnimations {
  pub fn load(file_name: &str) -> ModelAnimations {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut anim_count = 0;

    let ptr = unsafe { crate::ffi::LoadModelAnimations(file_name.as_ptr(), &mut anim_count) };

    ModelAnimations {
      ptr,
      _len: anim_count as usize,
    }
  }

  pub fn get(&self, index: usize) -> ModelAnimation {
    println!("{}", self.ptr.is_null());
    let raw = unsafe { *self.ptr.add(index) };

    return ModelAnimation { raw };
  }
}
