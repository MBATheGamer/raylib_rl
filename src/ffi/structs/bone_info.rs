#[repr(C)]
#[derive(Clone, Copy)]
/// Bone, skeletal animation bone
pub struct BoneInfo {
  /// Bone name
  pub(crate) name: [std::ffi::c_char; 32],

  /// Bone parent
  pub(crate) parent: std::ffi::c_int,
}

impl BoneInfo {
  /// Get bone name
  pub fn name(&self) -> &str {
    return unsafe {
      std::ffi::CStr::from_ptr(self.name.as_ptr())
        .to_str()
        .expect("[ERROR] Expecting a valid path")
    };
  }

  /// Get bone parent
  pub fn parent(&self) -> i32 {
    return self.parent;
  }
}
