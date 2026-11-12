#[repr(C)]
#[derive(Clone, Copy)]
/// Quaternion, 4 components
pub struct Quaternion {
  /// Quaternion x component
  pub x: f32,

  /// Quaternion y component
  pub y: f32,

  /// Quaternion z component
  pub z: f32,

  /// Quaternion w component
  pub w: f32,
}
