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
  /// Vector4 constructor
  pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Vector4 {
    Vector4 { x, y, z, w }
  }

  /// Vector with components value 0.0
  pub fn zero() -> Vector4 {
    return Vector4 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 0.0,
    };
  }

  /// Vector with components value 1.0
  pub fn one() -> Vector4 {
    return Vector4 {
      x: 1.0,
      y: 1.0,
      z: 1.0,
      w: 1.0,
    };
  }
}
