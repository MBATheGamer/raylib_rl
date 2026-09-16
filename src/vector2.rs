use std::ops::{Add, AddAssign, Mul, MulAssign, Sub, SubAssign};

#[repr(C)]
#[derive(Clone, Copy)]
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

  pub const fn add(self, other_vector: Vector2) -> Self {
    return Self {
      x: self.x + other_vector.x,
      y: self.y + other_vector.y,
    };
  }

  pub const fn subtract(self, other_vector: Vector2) -> Self {
    return Self {
      x: self.x - other_vector.x,
      y: self.y - other_vector.y,
    };
  }

  pub fn length(self) -> f32 {
    return (self.x * self.x + self.y * self.y).sqrt();
  }

  pub fn angle(self, other: Vector2) -> f32 {
    let dot = self.x * other.x + self.y * other.y;
    let det = self.x * other.y - self.y * other.x;

    return det.atan2(dot);
  }
  pub fn line_angle(self, end: Vector2) -> f32 {
    // TODO(10/9/2023): Currently angles move clockwise, determine if this is wanted behavior
    return -(end.y - self.y).atan2(end.x - self.x);
  }

  pub fn normalize(self) -> Vector2 {
    let length = (self.x * self.x + self.y * self.y).sqrt();

    if length > 0.0 {
      let length = 1.0 / length;
      return Vector2 {
        x: self.x * length,
        y: self.y * length,
      };
    }

    return Vector2 { x: 0.0, y: 0.0 };
  }

  pub fn clamp(self, min: Vector2, max: Vector2) -> Vector2 {
    return Vector2 {
      x: max.x.min(min.x.max(self.x)),
      y: max.y.min(min.y.max(self.y)),
    };
  }

  pub fn distance(self, other: Vector2) -> f32 {
    return ((self.x - other.x) * (self.x - other.x) + (self.y - other.y) * (self.y - other.y))
      .sqrt();
  }
}

impl Add for Vector2 {
  type Output = Self;

  fn add(self, rhs: Self) -> Self {
    return Self {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
    };
  }
}

impl AddAssign for Vector2 {
  fn add_assign(&mut self, rhs: Self) {
    self.x += rhs.x;
    self.y += rhs.y;
  }
}

impl Sub for Vector2 {
  type Output = Self;

  fn sub(self, rhs: Self) -> Self {
    return Self {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
    };
  }
}

impl SubAssign for Vector2 {
  fn sub_assign(&mut self, rhs: Self) {
    self.x -= rhs.x;
    self.y -= rhs.y;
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
