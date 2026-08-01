use crate::{matrix::Matrix, vr_device_info::VrDeviceInfo};

#[repr(C)]
#[derive(Clone)]
pub struct VrStereoConfig {
  pub projection: [Matrix; 2],
  pub view_offset: [Matrix; 2],
  pub left_lens_center: [f32; 2],
  pub right_lens_center: [f32; 2],
  pub left_screen_center: [f32; 2],
  pub right_screen_center: [f32; 2],
  pub scale: [f32; 2],
  pub scale_in: [f32; 2],
}

impl VrStereoConfig {
  pub fn load(device: VrDeviceInfo) -> VrStereoConfig {
    return unsafe { crate::ffi::LoadVrStereoConfig(device) };
  }

  pub fn vr_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginVrStereoMode(self.clone()) };
    fun();
    unsafe { crate::ffi::EndVrStereoMode() };
  }
}

impl Drop for VrStereoConfig {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadVrStereoConfig(self.clone()) };
  }
}
