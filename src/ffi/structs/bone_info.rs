#[repr(C)]
#[derive(Clone, Copy)]
/// Bone, skeletal animation bone
pub struct BoneInfo {
  /// Bone name
  pub(crate) name: [i8; 32],

  /// Bone parent
  pub(crate) parent: i32,
}
