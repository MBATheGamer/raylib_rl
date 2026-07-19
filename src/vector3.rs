#[repr(C)]
#[derive(Clone, Copy)]
pub struct Vector3 {
  pub x: f32,
  pub y: f32,
  pub z: f32,
}

impl Vector3 {
  pub const fn new(x: f32, y: f32, z: f32) -> Self {
    return Self { x, y, z };
  }

  pub const fn zero() -> Self {
    return Self {
      x: 0.0,
      y: 0.0,
      z: 0.0,
    };
  }

  pub const fn one() -> Self {
    return Self {
      x: 1.0,
      y: 1.0,
      z: 1.0,
    };
  }
}
