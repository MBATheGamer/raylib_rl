#[repr(C)]
/// ModelAnimation, contains a full animation sequence
#[derive(Clone, Copy)]
pub struct ModelAnimation {
  /// Animation name
  pub(crate) name: [i8; 32],

  /// Number of bones (per pose)
  pub(crate) bone_count: i32,

  /// Number of animation key frames
  pub(crate) keyframe_count: i32,

  /// Animation sequence keyframe poses [keyframe][pose]
  pub(crate) keyframe_poses: *mut *mut crate::ffi::Transform,
}

impl ModelAnimation {
  pub fn frame_count(&self) -> i32 {
    return self.keyframe_count;
  }

  pub fn name(&self) -> &str {
    return unsafe {
      std::ffi::CStr::from_ptr(self.name.as_ptr())
        .to_str()
        .expect("[ERROR] Expecting a valid path")
    };
  }
}
