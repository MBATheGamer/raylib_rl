#[repr(C)]
/// ModelAnimation
#[derive(Clone, Copy)]
pub struct ModelAnimation {
  /// Number of bones
  pub(crate) bone_count: i32,

  /// Number of animation frames
  pub(crate) frame_count: i32,

  /// Bones information (skeleton)
  pub(crate) bones: *mut crate::ffi::BoneInfo,

  /// Poses array by frame
  pub(crate) frame_poses: *mut *mut crate::ffi::Transform,

  /// Animation name
  pub(crate) name: [i8; 32],
}
