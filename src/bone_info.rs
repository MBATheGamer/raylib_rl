#[repr(C)]
/// Bone, skeletal animation bone
pub struct BoneInfo {
  /// Bone name
  name: [i8; 32],

  /// Bone parent
  parent: i32,
}
