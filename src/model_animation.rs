use std::ffi::CString;

#[repr(C)]
/// ModelAnimation
pub struct ModelAnimation {
  /// Number of bones
  bone_count: i32,

  /// Number of animation frames
  frame_count: i32,

  /// Bones information (skeleton)
  bones: *mut crate::bone_info::BoneInfo,

  /// Poses array by frame
  frame_poses: *mut *mut crate::transform::Transform,

  /// Animation name
  name: [i8; 32],
}

impl ModelAnimation {
  pub fn load_animations(file_name: &str) -> Vec<ModelAnimation> {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut anim_count = 0;

    let ptr = unsafe { crate::ffi::LoadModelAnimations(file_name.as_ptr(), &mut anim_count) };

    return unsafe { Vec::from_raw_parts(ptr, anim_count as usize, anim_count as usize) };
  }

  pub fn frame_count(&self) -> i32 {
    return self.frame_count;
  }
}
