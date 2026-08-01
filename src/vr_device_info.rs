#[repr(C)]
#[derive(Clone, Copy)]
pub struct VrDeviceInfo {
  pub h_resolution: i32,
  pub v_resolution: i32,
  pub h_screen_size: f32,
  pub v_screen_size: f32,
  pub eye_to_screen_distance: f32,
  pub lens_separation_distance: f32,
  pub interpupillary_distance: f32,
  pub lens_distortion_values: [f32; 4],
  pub chroma_ab_correction: [f32; 4],
}

impl VrDeviceInfo {
  pub fn new(
    h_resolution: i32,
    v_resolution: i32,
    h_screen_size: f32,
    v_screen_size: f32,
    eye_to_screen_distance: f32,
    lens_separation_distance: f32,
    interpupillary_distance: f32,
    lens_distortion_values: [f32; 4],
    chroma_ab_correction: [f32; 4],
  ) -> Self {
    return Self {
      h_resolution,
      v_resolution,
      h_screen_size,
      v_screen_size,
      eye_to_screen_distance,
      lens_separation_distance,
      interpupillary_distance,
      lens_distortion_values,
      chroma_ab_correction,
    };
  }
}
