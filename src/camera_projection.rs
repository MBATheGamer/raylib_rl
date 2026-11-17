#[repr(i32)]
/// Camera projection
#[derive(Clone, Copy, PartialEq)]
pub enum CameraProjection {
  /// Perspective projection
  Perspective = 0,

  /// Orthographic projection
  Orthographic,
}
