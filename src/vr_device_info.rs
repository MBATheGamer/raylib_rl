#[repr(C)]
#[derive(Clone, Copy)]
/// VrDeviceInfo, Head-Mounted-Display device parameters
pub struct VrDeviceInfo {
  /// Horizontal resolution in pixels
  pub h_resolution: std::ffi::c_int,

  /// Vertical resolution in pixels
  pub v_resolution: std::ffi::c_int,

  /// Horizontal size in meters
  pub h_screen_size: std::ffi::c_float,

  /// Vertical size in meters
  pub v_screen_size: std::ffi::c_float,

  /// Distance between eye and display in meters
  pub eye_to_screen_distance: std::ffi::c_float,

  /// Lens separation distance in meters
  pub lens_separation_distance: std::ffi::c_float,

  /// IPD (distance between pupils) in meters
  pub interpupillary_distance: std::ffi::c_float,

  /// Lens distortion constant parameters
  pub lens_distortion_values: [std::ffi::c_float; 4],

  /// Chromatic aberration correction parameters
  pub chroma_ab_correction: [std::ffi::c_float; 4],
}

#[allow(clippy::too_many_arguments)]
impl VrDeviceInfo {
  /// VrDeviceInfo constructor
  pub fn new(
    resolution: crate::vector2::Vector2,
    screen_size: crate::vector2::Vector2,
    eye_to_screen_distance: f32,
    lens_separation_distance: f32,
    interpupillary_distance: f32,
    lens_distortion_values: &[f32; 4],
    chroma_ab_correction: &[f32; 4],
  ) -> VrDeviceInfo {
    VrDeviceInfo {
      h_resolution: resolution.x as i32,
      v_resolution: resolution.y as i32,
      h_screen_size: screen_size.x,
      v_screen_size: screen_size.y,
      eye_to_screen_distance,
      lens_separation_distance,
      interpupillary_distance,
      lens_distortion_values: *lens_distortion_values,
      chroma_ab_correction: *chroma_ab_correction,
    }
  }
}
