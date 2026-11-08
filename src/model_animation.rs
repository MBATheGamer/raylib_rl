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
