#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
/// Vector2, 2 components
pub struct Vector2 {
  /// Vector x component
  pub x: f32,

  /// Vector y component
  pub y: f32,
}

impl Vector2 {
  /// Vector2 constructor
  pub const fn new(x: f32, y: f32) -> Vector2 {
    return Vector2 { x, y };
  }

  /// Vector with components value 0.0
  pub const fn zero() -> Vector2 {
    return Vector2 { x: 0.0, y: 0.0 };
  }

  /// Vector with components value 1.0
  pub const fn one() -> Vector2 {
    return Vector2 { x: 1.0, y: 1.0 };
  }

  /// Add two vectors (v1 + v2)
  pub const fn add(self, other_vector: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x + other_vector.x,
      y: self.y + other_vector.y,
    };
  }

  /// Add vector and float value
  pub fn add_value(self, add: f32) -> Vector2 {
    return Vector2 {
      x: self.x + add,
      y: self.y + add,
    };
  }

  /// Subtract two vectors (v1 - v2)
  pub const fn subtract(self, other_vector: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x - other_vector.x,
      y: self.y - other_vector.y,
    };
  }

  /// Subtract vector by float value
  pub fn subtract_value(self, sub: f32) -> Vector2 {
    return Vector2 {
      x: self.x - sub,
      y: self.y - sub,
    };
  }

  /// Calculate vector length
  pub fn length(self) -> f32 {
    return (self.x * self.x + self.y * self.y).sqrt();
  }

  /// Calculate vector square length
  pub fn length_sqr(self) -> f32 {
    return self.x * self.x + self.y * self.y;
  }

  /// Calculate two vectors dot product
  pub fn dot_product(self, v2: Vector2) -> f32 {
    return self.x * v2.x + self.y * v2.y;
  }

  /// Calculate two vectors cross product
  pub fn cross_product(self, v2: Vector2) -> f32 {
    return self.x * v2.y - self.y * v2.x;
  }

  /// Calculate distance between two vectors
  pub fn distance(self, other: Vector2) -> f32 {
    return ((self.x - other.x) * (self.x - other.x) + (self.y - other.y) * (self.y - other.y))
      .sqrt();
  }

  /// Calculate square distance between two vectors
  pub fn distance_sqr(self, v2: Vector2) -> f32 {
    return (self.x - v2.x) * (self.x - v2.x) + (self.y - v2.y) * (self.y - v2.y);
  }

  /// Calculate the signed angle from v1 to v2, relative to the origin (0, 0)
  /// NOTE: Coordinate system convention: positive X right, positive Y down positive angles appear clockwise, and negative angles appear counterclockwise
  pub fn angle(self, other: Vector2) -> f32 {
    let dot = self.x * other.x + self.y * other.y;
    let det = self.x * other.y - self.y * other.x;

    return det.atan2(dot);
  }

  /// Calculate angle defined by a two vectors line
  /// NOTE: Parameters need to be normalized Current implementation should be aligned with glm::angle
  pub fn line_angle(self, end: Vector2) -> f32 {
    // TODO(10/9/2023): Currently angles move clockwise, determine if this is wanted behavior
    return -(end.y - self.y).atan2(end.x - self.x);
  }

  /// Scale vector (multiply by value)
  pub const fn scale(self, scaler: f32) -> Vector2 {
    return Vector2 {
      x: self.x * scaler,
      y: self.y * scaler,
    };
  }

  /// Multiply vector by vector
  pub fn multiply(self, v2: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x * v2.x,
      y: self.y * v2.y,
    };
  }

  /// Negate vector
  pub fn negate(self) -> Vector2 {
    return Vector2 {
      x: -self.x,
      y: -self.y,
    };
  }

  /// Divide vector by vector
  pub fn divide(self, v2: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x / v2.x,
      y: self.y / v2.y,
    };
  }

  /// Normalize provided vector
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

  /// Transforms a Vector2 by a given Matrix
  pub fn transform(self, mat: crate::prelude::Matrix) -> Vector2 {
    let x = self.x;
    let y = self.y;
    let z = 0.0;

    return Vector2 {
      x: mat[0][0] * x + mat[0][1] * y + mat[0][2] * z + mat[0][3],
      y: mat[1][0] * x + mat[1][1] * y + mat[1][2] * z + mat[1][3],
    };
  }

  /// Calculate linear interpolation between two vectors
  pub fn lerp(self, v2: Vector2, amount: f32) -> Vector2 {
    return Vector2 {
      x: self.x + amount * (v2.x - self.x),
      y: self.y + amount * (v2.y - self.y),
    };
  }

  /// Calculate reflected vector to normal
  pub fn reflect(self, normal: Vector2) -> Vector2 {
    let dot_product = self.x * normal.x + self.y * normal.y; // Dot product

    return Vector2 {
      x: self.x - (2.0 * normal.x) * dot_product,
      y: self.y - (2.0 * normal.y) * dot_product,
    };
  }

  /// Get min value for each pair of components
  pub fn min(self, v2: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x.min(v2.x),
      y: self.y.min(v2.y),
    };
  }

  /// Get max value for each pair of components
  pub fn max(self, v2: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x.max(v2.x),
      y: self.y.max(v2.y),
    };
  }

  /// Rotate vector by angle
  pub fn rotate(self, angle: f32) -> Vector2 {
    let cosres = angle.cos();
    let sinres = angle.sin();

    return Vector2 {
      x: self.x * cosres - self.y * sinres,
      y: self.x * sinres + self.y * cosres,
    };
  }

  /// Move Vector towards target
  pub fn move_towards(self, target: Vector2, max_distance: f32) -> Vector2 {
    let dx = target.x - self.x;
    let dy = target.y - self.y;
    let value = (dx * dx) + (dy * dy);

    if value == 0.0 || (max_distance >= 0.0 && value <= max_distance * max_distance) {
      return target;
    }

    let dist = value.sqrt();

    return Vector2 {
      x: self.x + dx / dist * max_distance,
      y: self.y + dy / dist * max_distance,
    };
  }

  /// Invert the given vector
  pub fn invert(self) -> Vector2 {
    return Vector2 {
      x: 1.0 / self.x,
      y: 1.0 / self.y,
    };
  }

  /// Clamp the components of the vector between min and max values specified by the given vectors
  pub fn clamp(self, min: Vector2, max: Vector2) -> Vector2 {
    return Vector2 {
      x: max.x.min(min.x.max(self.x)),
      y: max.y.min(min.y.max(self.y)),
    };
  }

  /// Clamp the magnitude of the vector between two min and max values
  pub fn clamp_value(self, min: f32, max: f32) -> Vector2 {
    let mut length = (self.x * self.x) + (self.y * self.y);

    if length > 0.0 {
      length = length.sqrt();

      let scale = if length < min {
        min / length
      } else if length > max {
        max / length
      } else {
        1.0 // By default, 1 as the neutral element
      };

      return Vector2 {
        x: self.x * scale,
        y: self.y * scale,
      };
    }

    return self;
  }

  /// Compute the direction of a refracted ray
  /// self: normalized direction of the incoming ray
  /// normalized: normalized normal vector of the interface of two optical media
  /// ratio: ratio of the refractive index of the medium from where the ray comes to the refractive index of the medium on the other side of the surface
  pub fn refract(self, normalized: Vector2, ratio: f32) -> Vector2 {
    let dot = self.x * normalized.x + self.y * normalized.y;
    let mut d = 1.0 - ratio * ratio * (1.0 - dot * dot);

    if d >= 0.0 {
      d = d.sqrt();

      return Vector2 {
        x: ratio * self.x - (ratio * dot + d) * normalized.x,
        y: ratio * self.y - (ratio * dot + d) * normalized.y,
      };
    }

    return Vector2 { x: 0.0, y: 0.0 };
  }
}

impl std::ops::Add for Vector2 {
  type Output = Vector2;

  /// Add two vectors (v1 + v2)
  fn add(self, rhs: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
    };
  }
}

impl std::ops::Add<f32> for Vector2 {
  type Output = Vector2;

  /// Add vector and float value
  fn add(self, rhs: f32) -> Vector2 {
    return Vector2 {
      x: self.x + rhs,
      y: self.y + rhs,
    };
  }
}

impl std::ops::AddAssign for Vector2 {
  /// Add two vectors (v1 + v2)
  fn add_assign(&mut self, rhs: Vector2) {
    self.x += rhs.x;
    self.y += rhs.y;
  }
}

impl std::ops::AddAssign<f32> for Vector2 {
  /// Add vector and float value
  fn add_assign(&mut self, rhs: f32) {
    self.x += rhs;
    self.y += rhs;
  }
}

impl std::ops::Sub for Vector2 {
  type Output = Vector2;

  /// Subtract two vectors (v1 - v2)
  fn sub(self, rhs: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
    };
  }
}

impl std::ops::Sub<f32> for Vector2 {
  type Output = Vector2;

  /// Subtract vector by float value
  fn sub(self, rhs: f32) -> Vector2 {
    return Vector2 {
      x: self.x - rhs,
      y: self.y - rhs,
    };
  }
}

impl std::ops::SubAssign for Vector2 {
  /// Subtract two vectors (v1 - v2)
  fn sub_assign(&mut self, rhs: Vector2) {
    self.x -= rhs.x;
    self.y -= rhs.y;
  }
}

impl std::ops::SubAssign<f32> for Vector2 {
  /// Subtract vector by float value
  fn sub_assign(&mut self, rhs: f32) {
    self.x -= rhs;
    self.y -= rhs;
  }
}

impl std::ops::Mul for Vector2 {
  type Output = Vector2;

  /// Multiply vector by vector
  fn mul(self, rhs: Vector2) -> Vector2 {
    return Vector2 {
      x: self.x * rhs.x,
      y: self.y * rhs.y,
    };
  }
}

impl std::ops::Mul<f32> for Vector2 {
  type Output = Vector2;

  /// Scale vector (multiply by value)
  fn mul(self, rhs: f32) -> Vector2 {
    return Vector2 {
      x: self.x * rhs,
      y: self.y * rhs,
    };
  }
}

impl std::ops::MulAssign for Vector2 {
  /// Multiply vector by vector
  fn mul_assign(&mut self, rhs: Vector2) {
    self.x *= rhs.x;
    self.y *= rhs.y;
  }
}

impl std::ops::MulAssign<f32> for Vector2 {
  /// Scale vector (multiply by value)
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
  }
}

impl std::ops::Div for Vector2 {
  type Output = Vector2;

  /// Divide vector by vector
  fn div(self, rhs: Self) -> Vector2 {
    return Vector2 {
      x: self.x / rhs.x,
      y: self.y / rhs.y,
    };
  }
}

impl std::ops::DivAssign for Vector2 {
  /// Divide vector by vector
  fn div_assign(&mut self, rhs: Self) {
    self.x /= rhs.x;
    self.y /= rhs.y;
  }
}

impl std::ops::Neg for Vector2 {
  type Output = Vector2;

  /// Negate vector
  fn neg(self) -> Vector2 {
    return Vector2 {
      x: -self.x,
      y: -self.y,
    };
  }
}
