use crate::vector2::Vector2;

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

#[allow(clippy::too_many_arguments)]
impl VrDeviceInfo {
  pub fn new(
    resolution: Vector2,
    screen_size: Vector2,
    eye_to_screen_distance: f32,
    lens_separation_distance: f32,
    interpupillary_distance: f32,
    lens_distortion_values: [f32; 4],
    chroma_ab_correction: [f32; 4],
  ) -> VrDeviceInfo {
    VrDeviceInfo {
      h_resolution: resolution.x as i32,
      v_resolution: resolution.y as i32,
      h_screen_size: screen_size.x,
      v_screen_size: screen_size.y,
      eye_to_screen_distance,
      lens_separation_distance,
      interpupillary_distance,
      lens_distortion_values,
      chroma_ab_correction,
    }
  }
}
