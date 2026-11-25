#[derive(Clone)]
pub struct VrStereoConfig {
  pub(crate) raw: crate::ffi::VrStereoConfig,
}

impl VrStereoConfig {
  /// Load VR stereo config for VR simulator device parameters
  pub fn load(device: crate::prelude::VrDeviceInfo) -> VrStereoConfig {
    let raw = unsafe { crate::ffi::LoadVrStereoConfig(device) };

    return VrStereoConfig { raw };
  }
}

impl Drop for VrStereoConfig {
  /// Unload VR stereo config
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadVrStereoConfig(self.raw) };
  }
}

impl std::ops::Deref for VrStereoConfig {
  type Target = crate::ffi::VrStereoConfig;

  fn deref(&self) -> &crate::ffi::VrStereoConfig {
    return &self.raw;
  }
}

impl std::ops::DerefMut for VrStereoConfig {
  fn deref_mut(&mut self) -> &mut crate::ffi::VrStereoConfig {
    return &mut self.raw;
  }
}
