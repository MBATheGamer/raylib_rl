use std::ops::{Add, AddAssign, Mul, MulAssign};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Vector2 {
  pub x: f32,
  pub y: f32,
}

impl Vector2 {
  pub const fn new(x: f32, y: f32) -> Self {
    return Self { x, y };
  }

  pub const fn zero() -> Self {
    return Self { x: 0.0, y: 0.0 };
  }

  pub const fn one() -> Self {
    return Self { x: 1.0, y: 1.0 };
  }

  pub const fn scale(self, scaler: f32) -> Self {
    return Self {
      x: self.x * scaler,
      y: self.y * scaler,
    };
  }
}

impl Mul<f32> for Vector2 {
  type Output = Self;

  fn mul(self, rhs: f32) -> Self {
    return Self {
      x: self.x * rhs,
      y: self.y * rhs,
    };
  }
}

impl MulAssign<f32> for Vector2 {
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
  }
}
