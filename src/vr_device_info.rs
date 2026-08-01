#[repr(C)]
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
