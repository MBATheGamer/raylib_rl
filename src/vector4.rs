#[repr(C)]
#[derive(Clone, Copy)]
/// Vector4, 4 components
pub struct Vector4 {
  /// Vector x component
  pub x: f32,

  /// Vector y component
  pub y: f32,

  /// Vector z component
  pub z: f32,

  /// Vector w component
  pub w: f32,
}

impl Vector4 {
  pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Vector4 {
    Vector4 { x, y, z, w }
  }
}
