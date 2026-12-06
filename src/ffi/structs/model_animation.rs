#[repr(C)]
#[derive(Clone, Copy)]
/// ModelAnimation, contains a full animation sequence
pub struct ModelAnimation {
  /// Animation name
  pub(crate) name: [std::ffi::c_char; 32],

  /// Number of bones (per pose)
  pub(crate) bone_count: std::ffi::c_uint,

  /// Number of animation key frames
  pub(crate) keyframe_count: std::ffi::c_int,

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
