pub trait ModelAnimPoseExtension {
  fn get(&self, index: usize) -> &crate::ffi::Transform;
}

impl ModelAnimPoseExtension for crate::ffi::ModelAnimPose {
  fn get(&self, index: usize) -> &crate::ffi::Transform {
    return unsafe { &*self.add(index) };
  }
}
