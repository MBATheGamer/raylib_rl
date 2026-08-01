use crate::{matrix::Matrix, vr_device_info::VrDeviceInfo};

#[repr(C)]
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
    return unsafe { super::ffi::LoadVrStereoConfig(device) };
  }
}
