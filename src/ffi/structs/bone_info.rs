#[repr(C)]
#[derive(Clone, Copy)]
/// Bone, skeletal animation bone
pub struct BoneInfo {
  /// Bone name
  pub(crate) name: [std::ffi::c_char; 32],

  /// Bone parent
  pub(crate) parent: std::ffi::c_int,
}
