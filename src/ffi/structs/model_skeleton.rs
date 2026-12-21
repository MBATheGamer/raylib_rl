#[repr(C)]
#[derive(Clone, Copy)]
/// Skeleton, animation bones hierarchy
pub struct ModelSkeleton {
  /// Number of bones
  pub(crate) bone_count: std::ffi::c_uint,

  /// Bones information (skeleton)
  pub(crate) bones: *mut super::BoneInfo,

  /// Bones base transformation (Transform[])
  pub(crate) bind_pose: super::ModelAnimPose,
}

impl ModelSkeleton {
  /// Get number of bones
  pub fn bone_count(&self) -> usize {
    return self.bone_count as usize;
  }

  /// Get bone information
  pub fn bone(&self, index: usize) -> &super::BoneInfo {
    return unsafe { &*self.bones.add(index) };
  }

  /// Get bones base transformation
  pub fn bind_pose(&self) -> super::ModelAnimPose {
    return self.bind_pose;
  }
}
