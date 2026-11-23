#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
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

  /// Add two vectors
  pub fn add(self, rhs: Vector4) -> Vector4 {
    return Vector4 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
      z: self.z + rhs.z,
      w: self.w + rhs.w,
    };
  }

  /// Add value to vector components
  pub fn add_value(self, rhs: f32) -> Vector4 {
    return Vector4 {
      x: self.x + rhs,
      y: self.y + rhs,
      z: self.z + rhs,
      w: self.w + rhs,
    };
  }

  /// Substract vectors
  pub fn subtract(self, rhs: Vector4) -> Vector4 {
    return Vector4 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
      z: self.z - rhs.z,
      w: self.w - rhs.w,
    };
  }

  /// Substract value from vector components
  pub fn subtract_value(self, rhs: f32) -> Vector4 {
    return Vector4 {
      x: self.x - rhs,
      y: self.y - rhs,
      z: self.z - rhs,
      w: self.w - rhs,
    };
  }

  /// Vector length
  pub fn length(v: Vector4) -> f32 {
    return (v.x * v.x + v.y * v.y + v.z * v.z + v.w * v.w).sqrt();
  }

  /// Vector square length
  pub fn length_sqr(v: Vector4) -> f32 {
    return v.x * v.x + v.y * v.y + v.z * v.z + v.w * v.w;
  }

  /// Vectors dot product
  pub fn dot_product(self, v2: Vector4) -> f32 {
    return self.x * v2.x + self.y * v2.y + self.z * v2.z + self.w * v2.w;
  }

  /// Calculate distance between two vectors
  pub fn distance(self, v2: Vector4) -> f32 {
    return ((self.x - v2.x) * (self.x - v2.x)
      + (self.y - v2.y) * (self.y - v2.y)
      + (self.z - v2.z) * (self.z - v2.z)
      + (self.w - v2.w) * (self.w - v2.w))
      .sqrt();
  }

  /// Calculate square distance between two vectors
  pub fn distance_sqr(self, v2: Vector4) -> f32 {
    return (self.x - v2.x) * (self.x - v2.x)
      + (self.y - v2.y) * (self.y - v2.y)
      + (self.z - v2.z) * (self.z - v2.z)
      + (self.w - v2.w) * (self.w - v2.w);
  }

  /// Scale vector components by value (multiply)
  pub fn scale(self, scale: f32) -> Vector4 {
    return Vector4 {
      x: self.x * scale,
      y: self.y * scale,
      z: self.z * scale,
      w: self.w * scale,
    };
  }

  /// Multiply vector by vector
  pub fn multiply(v1: Vector4, v2: Vector4) -> Vector4 {
    return Vector4 {
      x: v1.x * v2.x,
      y: v1.y * v2.y,
      z: v1.z * v2.z,
      w: v1.w * v2.w,
    };
  }

  /// Negate vector
  pub fn negate(self) -> Vector4 {
    return Vector4 {
      x: -self.x,
      y: -self.y,
      z: -self.z,
      w: -self.w,
    };
  }

  /// Divide vector by vector
  pub fn divide(self, rhs: Vector4) -> Vector4 {
    return Vector4 {
      x: self.x / rhs.x,
      y: self.y / rhs.y,
      z: self.z / rhs.z,
      w: self.w / rhs.w,
    };
  }

  /// Normalize provided vector
  pub fn normalize(self) -> Vector4 {
    let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();

    if length > 0.0 {
      let ilength = 1.0 / length;

      return Vector4 {
        x: self.x * ilength,
        y: self.y * ilength,
        z: self.z * ilength,
        w: self.w * ilength,
      };
    }

    return Vector4 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 0.0,
    };
  }

  /// Get min value for each pair of components
  pub fn min(self, v2: Vector4) -> Vector4 {
    return Vector4 {
      x: self.x.min(v2.x),
      y: self.y.min(v2.y),
      z: self.z.min(v2.z),
      w: self.w.min(v2.w),
    };
  }

  /// Get max value for each pair of components
  pub fn max(self, v2: Vector4) -> Vector4 {
    return Vector4 {
      x: self.x.max(v2.x),
      y: self.y.max(v2.y),
      z: self.z.max(v2.z),
      w: self.w.max(v2.w),
    };
  }

  /// Calculate linear interpolation between two vectors
  pub fn lerp(self, v2: Vector4, amount: f32) -> Vector4 {
    return Vector4 {
      x: self.x + amount * (v2.x - self.x),
      y: self.y + amount * (v2.y - self.y),
      z: self.z + amount * (v2.z - self.z),
      w: self.w + amount * (v2.w - self.w),
    };
  }

  /// Move Vector towards target
  pub fn move_towards(self, target: Vector4, max_distance: f32) -> Vector4 {
    let dx = target.x - self.x;
    let dy = target.y - self.y;
    let dz = target.z - self.z;
    let dw = target.w - self.w;
    let value = (dx * dx) + (dy * dy) + (dz * dz) + (dw * dw);

    if value == 0.0 || (max_distance >= 0.0 && value <= max_distance * max_distance) {
      return target;
    }

    let dist = value.sqrt();

    return Vector4 {
      x: self.x + dx / dist * max_distance,
      y: self.y + dy / dist * max_distance,
      z: self.z + dz / dist * max_distance,
      w: self.w + dw / dist * max_distance,
    };
  }

  /// Invert the given vector
  pub fn invert(self) -> Vector4 {
    return Vector4 {
      x: 1.0 / self.x,
      y: 1.0 / self.y,
      z: 1.0 / self.z,
      w: 1.0 / self.w,
    };
  }
}

impl std::ops::Add for Vector4 {
  type Output = Vector4;

  /// Add two vectors
  fn add(self, rhs: Self) -> Vector4 {
    return Vector4 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
      z: self.z + rhs.z,
      w: self.w + rhs.w,
    };
  }
}

impl std::ops::Add<f32> for Vector4 {
  type Output = Vector4;

  /// Add value to vector components
  fn add(self, rhs: f32) -> Vector4 {
    return Vector4 {
      x: self.x + rhs,
      y: self.y + rhs,
      z: self.z + rhs,
      w: self.w + rhs,
    };
  }
}

impl std::ops::AddAssign for Vector4 {
  /// Add two vectors
  fn add_assign(&mut self, rhs: Self) {
    self.x += rhs.x;
    self.y += rhs.y;
    self.z += rhs.z;
    self.w += rhs.w;
  }
}

impl std::ops::AddAssign<f32> for Vector4 {
  /// Add value to vector components
  fn add_assign(&mut self, rhs: f32) {
    self.x += rhs;
    self.y += rhs;
    self.z += rhs;
    self.w += rhs;
  }
}

impl std::ops::Sub for Vector4 {
  type Output = Vector4;

  /// Substract vectors
  fn sub(self, rhs: Self) -> Vector4 {
    return Vector4 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
      z: self.z - rhs.z,
      w: self.w - rhs.w,
    };
  }
}

impl std::ops::Sub<f32> for Vector4 {
  type Output = Vector4;

  /// Substract value from vector components
  fn sub(self, rhs: f32) -> Vector4 {
    return Vector4 {
      x: self.x - rhs,
      y: self.y - rhs,
      z: self.z - rhs,
      w: self.w - rhs,
    };
  }
}

impl std::ops::SubAssign for Vector4 {
  /// Substract vectors
  fn sub_assign(&mut self, rhs: Self) {
    self.x -= rhs.x;
    self.y -= rhs.y;
    self.z -= rhs.z;
    self.w -= rhs.w;
  }
}

impl std::ops::SubAssign<f32> for Vector4 {
  /// Substract value from vector components
  fn sub_assign(&mut self, rhs: f32) {
    self.x -= rhs;
    self.y -= rhs;
    self.z -= rhs;
    self.w -= rhs;
  }
}

impl std::ops::Mul for Vector4 {
  type Output = Vector4;

  /// Multiply vector by vector
  fn mul(self, rhs: Self) -> Vector4 {
    return Vector4 {
      x: self.x * rhs.x,
      y: self.y * rhs.y,
      z: self.z * rhs.z,
      w: self.w * rhs.w,
    };
  }
}

impl std::ops::Mul<f32> for Vector4 {
  type Output = Vector4;

  /// Scale vector components by value (multiply)
  fn mul(self, rhs: f32) -> Vector4 {
    return Vector4 {
      x: self.x * rhs,
      y: self.y * rhs,
      z: self.z * rhs,
      w: self.w * rhs,
    };
  }
}

impl std::ops::MulAssign for Vector4 {
  /// Multiply vector by vector
  fn mul_assign(&mut self, rhs: Self) {
    self.x *= rhs.x;
    self.y *= rhs.y;
    self.z *= rhs.z;
    self.w *= rhs.w;
  }
}

impl std::ops::MulAssign<f32> for Vector4 {
  /// Scale vector components by value (multiply)
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
    self.z *= rhs;
    self.w *= rhs;
  }
}

impl std::ops::Div for Vector4 {
  type Output = Vector4;

  /// Divide vector by vector
  fn div(self, rhs: Self) -> Vector4 {
    return Vector4 {
      x: self.x / rhs.x,
      y: self.y / rhs.y,
      z: self.z / rhs.z,
      w: self.w / rhs.w,
    };
  }
}

impl std::ops::DivAssign for Vector4 {
  /// Divide vector by vector
  fn div_assign(&mut self, rhs: Self) {
    self.x /= rhs.x;
    self.y /= rhs.y;
    self.z /= rhs.z;
    self.w /= rhs.w;
  }
}

impl std::ops::Neg for Vector4 {
  type Output = Vector4;

  /// Negate vector
  fn neg(self) -> Vector4 {
    return Vector4 {
      x: -self.x,
      y: -self.y,
      z: -self.z,
      w: -self.w,
    };
  }
}
