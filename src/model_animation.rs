use std::ffi::CStr;

pub struct ModelAnimation {
  pub(crate) raw: crate::ffi::ModelAnimation,
}

impl ModelAnimation {
  // pub fn load_animations(file_name: &str) -> Vec<ModelAnimation> {
  //   let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");
  //   let mut anim_count = 0;

  //   let ptr = unsafe { crate::ffi::LoadModelAnimations(file_name.as_ptr(), &mut anim_count) };

  //   return unsafe { Vec::from_raw_parts(ptr, anim_count as usize, anim_count as usize) };
  // }

  pub fn frame_count(&self) -> i32 {
    return self.raw.frame_count;
  }

  pub fn name(&self) -> &str {
    return unsafe {
      CStr::from_ptr(self.raw.name.as_ptr())
        .to_str()
        .expect("[ERROR] Expecting a valid path")
    };
  }
}
