#[repr(i32)]
/// Camera projection
pub enum CameraProjection {
  /// Perspective projection
  Perspective = 0,

  /// Orthographic projection
  Orthographic,
}
