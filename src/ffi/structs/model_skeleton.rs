#[repr(C)]
#[derive(Clone, Copy)]
/// Skeleton, animation bones hierarchy
pub struct ModelSkeleton {
  /// Number of bones
  bone_count: u32,

  /// Bones information (skeleton)
  bones: *mut super::BoneInfo,

  /// Bones base transformation (Transform[])
  bind_pose: *mut super::Transform,
}
