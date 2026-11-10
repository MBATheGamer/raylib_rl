#[repr(C)]
#[derive(Clone, Copy)]
/// Quaternion, 4 components
pub struct Quaternion {
  /// Quaternion x component
  x: f32,

  /// Quaternion y component
  y: f32,

  /// Quaternion z component
  z: f32,

  /// Quaternion w component
  w: f32,
}
