#[repr(C)]
#[derive(Clone, Copy)]
/// Vector2, 2 components
pub struct Vector2 {
  /// Vector x component
  pub x: f32,

  /// Vector y component
  pub y: f32,
}

impl Vector2 {
  pub const fn new(x: f32, y: f32) -> Vector2 {
    Vector2 { x, y }
  }

  pub const fn zero() -> Vector2 {
    Vector2 { x: 0.0, y: 0.0 }
  }

  pub const fn one() -> Vector2 {
    Vector2 { x: 1.0, y: 1.0 }
  }

  pub const fn scale(self, scaler: f32) -> Vector2 {
    Vector2 {
      x: self.x * scaler,
      y: self.y * scaler,
    }
  }

  pub const fn add(self, other_vector: Vector2) -> Vector2 {
    Vector2 {
      x: self.x + other_vector.x,
      y: self.y + other_vector.y,
    }
  }

  pub const fn subtract(self, other_vector: Vector2) -> Vector2 {
    Vector2 {
      x: self.x - other_vector.x,
      y: self.y - other_vector.y,
    }
  }

  pub fn length(self) -> f32 {
    (self.x * self.x + self.y * self.y).sqrt()
  }

  pub fn angle(self, other: Vector2) -> f32 {
    let dot = self.x * other.x + self.y * other.y;
    let det = self.x * other.y - self.y * other.x;

    det.atan2(dot)
  }

  pub fn line_angle(self, end: Vector2) -> f32 {
    // TODO(10/9/2023): Currently angles move clockwise, determine if this is wanted behavior
    -(end.y - self.y).atan2(end.x - self.x)
  }

  pub fn normalize(self) -> Vector2 {
    let length = (self.x * self.x + self.y * self.y).sqrt();

    if length > 0.0 {
      let length = 1.0 / length;

      Vector2 {
        x: self.x * length,
        y: self.y * length,
      }
    } else {
      Vector2 { x: 0.0, y: 0.0 }
    }
  }

  pub fn clamp(self, min: Vector2, max: Vector2) -> Vector2 {
    Vector2 {
      x: max.x.min(min.x.max(self.x)),
      y: max.y.min(min.y.max(self.y)),
    }
  }

  pub fn distance(self, other: Vector2) -> f32 {
    ((self.x - other.x) * (self.x - other.x) + (self.y - other.y) * (self.y - other.y)).sqrt()
  }
}

impl std::ops::Add for Vector2 {
  type Output = Vector2;

  fn add(self, rhs: Vector2) -> Vector2 {
    Vector2 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
    }
  }
}

impl std::ops::AddAssign for Vector2 {
  fn add_assign(&mut self, rhs: Vector2) {
    self.x += rhs.x;
    self.y += rhs.y;
  }
}

impl std::ops::Sub for Vector2 {
  type Output = Vector2;

  fn sub(self, rhs: Vector2) -> Vector2 {
    Vector2 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
    }
  }
}

impl std::ops::SubAssign for Vector2 {
  fn sub_assign(&mut self, rhs: Vector2) {
    self.x -= rhs.x;
    self.y -= rhs.y;
  }
}

impl std::ops::Mul<f32> for Vector2 {
  type Output = Vector2;

  fn mul(self, rhs: f32) -> Vector2 {
    Vector2 {
      x: self.x * rhs,
      y: self.y * rhs,
    }
  }
}

impl std::ops::MulAssign<f32> for Vector2 {
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
  }
}
