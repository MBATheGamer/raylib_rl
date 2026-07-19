#[repr(i32)]
#[derive(Clone, Copy)]
/// Camera projection
pub enum CameraProjection {
  /// Perspective projection
  Perspective = 0,

  /// Orthographic projection
  Orthographic,
}
