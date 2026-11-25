#[repr(C)]
#[derive(Clone, Copy)]
/// VrStereoConfig, VR stereo rendering configuration for simulator
pub struct VrStereoConfig {
  /// VR projection matrices (per eye)
  pub(crate) projection: [crate::prelude::Matrix; 2],

  /// VR view offset matrices (per eye)
  pub(crate) view_offset: [crate::prelude::Matrix; 2],

  /// VR left lens center
  pub(crate) left_lens_center: [f32; 2],

  /// VR right lens center
  pub(crate) right_lens_center: [f32; 2],

  /// VR left screen center
  pub(crate) left_screen_center: [f32; 2],

  /// VR right screen center
  pub(crate) right_screen_center: [f32; 2],

  /// VR distortion scale
  pub(crate) scale: [f32; 2],

  /// VR distortion scale in
  pub(crate) scale_in: [f32; 2],
}

impl VrStereoConfig {
  pub fn projection(&self) -> &[crate::prelude::Matrix; 2] {
    return &self.projection;
  }

  pub fn projection_mut(&mut self) -> &mut [crate::prelude::Matrix; 2] {
    return &mut self.projection;
  }

  pub fn view_offset(&self) -> &[crate::prelude::Matrix; 2] {
    return &self.view_offset;
  }

  pub fn view_offset_mut(&mut self) -> &mut [crate::prelude::Matrix; 2] {
    return &mut self.view_offset;
  }

  pub fn left_lens_center(&self) -> &[f32; 2] {
    return &self.left_lens_center;
  }

  pub fn left_lens_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.left_lens_center;
  }

  pub fn right_lens_center(&self) -> &[f32; 2] {
    return &self.right_lens_center;
  }

  pub fn right_lens_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.right_lens_center;
  }

  pub fn left_screen_center(&self) -> &[f32; 2] {
    return &self.left_screen_center;
  }

  pub fn left_screen_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.left_screen_center;
  }

  pub fn right_screen_center(&self) -> &[f32; 2] {
    return &self.right_screen_center;
  }

  pub fn right_screen_center_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.right_screen_center;
  }

  pub fn scale(&self) -> &[f32; 2] {
    return &self.scale;
  }

  pub fn scale_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.scale;
  }

  pub fn scale_in(&self) -> &[f32; 2] {
    return &self.scale_in;
  }

  pub fn scale_in_mut(&mut self) -> &mut [f32; 2] {
    return &mut self.scale_in;
  }

  /// Stereo rendering (requires VR simulator)
  pub fn vr_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginVrStereoMode(*self) };
    fun();
    unsafe { crate::ffi::EndVrStereoMode() };
  }
}
