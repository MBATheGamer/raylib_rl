#[repr(C)]
#[derive(Clone, Copy)]
/// Vector3, 3 components
pub struct Vector3 {
  /// Vector x component
  pub x: f32,

  /// Vector y component
  pub y: f32,

  /// Vector z component
  pub z: f32,
}

impl Vector3 {
  pub const fn new(x: f32, y: f32, z: f32) -> Vector3 {
    Vector3 { x, y, z }
  }

  pub const fn zero() -> Vector3 {
    Vector3 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
    }
  }

  pub const fn one() -> Vector3 {
    Vector3 {
      x: 1.0,
      y: 1.0,
      z: 1.0,
    }
  }

  pub fn lerp(self, other: Vector3, amount: f32) -> Vector3 {
    Vector3 {
      x: self.x + amount * (other.x - self.x),
      y: self.y + amount * (other.y - self.y),
      z: self.z + amount * (other.z - self.z),
    }
  }

  pub fn length(self) -> f32 {
    (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
  }

  pub fn dot_product(self, other: Vector3) -> f32 {
    self.x * other.x + self.y * other.y + self.z * other.z
  }

  pub fn distance(self, other: Vector3) -> f32 {
    let dx = other.x - self.x;
    let dy = other.y - self.y;
    let dz = other.z - self.z;

    return (dx * dx + dy * dy + dz * dz).sqrt();
  }

  /// Transforms a Vector3 by a given Matrix
  pub fn transform(&self, matrix: crate::prelude::Matrix) -> Vector3 {
    let x = self.x;
    let y = self.y;
    let z = self.z;

    return Vector3 {
      x: matrix[0][0] * x + matrix[0][1] * y + matrix[0][2] * z + matrix[0][3],
      y: matrix[1][0] * x + matrix[1][1] * y + matrix[1][2] * z + matrix[1][3],
      z: matrix[2][0] * x + matrix[2][1] * y + matrix[2][2] * z + matrix[2][3],
    };
  }

  pub fn rotate_by_axis_angle(self, mut axis: Vector3, mut angle: f32) -> Vector3 {
    // Using Euler-Rodrigues Formula
    // Ref.: https://en.wikipedia.org/w/index.php?title=Euler%E2%80%93Rodrigues_formula
    let mut result = self;

    // axis.normalize();
    let mut length = (axis.x * axis.x + axis.y * axis.y + axis.z * axis.z).sqrt();
    if length == 0.0 {
      length = 1.0;
    }

    let length = 1.0 / length;
    axis.x *= length;
    axis.y *= length;
    axis.z *= length;

    angle /= 2.0;
    let mut a = angle.sin();
    let b = axis.x * a;
    let c = axis.y * a;
    let d = axis.z * a;
    a = angle.cos();

    let w = Vector3 { x: b, y: c, z: d };

    // w.cross_product(v)
    let mut w_v = Vector3 {
      x: w.y * self.z - w.z * self.y,
      y: w.z * self.x - w.x * self.z,
      z: w.x * self.y - w.y * self.x,
    };

    // w.cross_product(w_v)
    let mut w_wv = Vector3 {
      x: w.y * w_v.z - w.z * w_v.y,
      y: w.z * w_v.x - w.x * w_v.z,
      z: w.x * w_v.y - w.y * w_v.x,
    };

    // w_v.scale(2 * a)
    a *= 2.0;
    w_v.x *= a;
    w_v.y *= a;
    w_v.z *= a;

    // w_wv.scale(2)
    w_wv.x *= 2.0;
    w_wv.y *= 2.0;
    w_wv.z *= 2.0;

    result.x += w_v.x;
    result.y += w_v.y;
    result.z += w_v.z;

    result.x += w_wv.x;
    result.y += w_wv.y;
    result.z += w_wv.z;

    result
  }

  pub fn angle(self, other: Vector3) -> f32 {
    let cross = Vector3 {
      x: self.y * other.z - self.z * other.y,
      y: self.z * other.x - self.x * other.z,
      z: self.x * other.y - self.y * other.x,
    };
    let len = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt();
    let dot = self.x * other.x + self.y * other.y + self.z * other.z;

    len.atan2(dot)
  }

  pub fn cross_product(self, other: Vector3) -> Vector3 {
    Vector3 {
      x: self.y * other.z - self.z * other.y,
      y: self.z * other.x - self.x * other.z,
      z: self.x * other.y - self.y * other.x,
    }
  }

  pub fn normalize(self) -> Vector3 {
    let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();

    if length != 0.0 {
      let length = 1.0 / length;

      Vector3 {
        x: self.x * length,
        y: self.y * length,
        z: self.z * length,
      }
    } else {
      self
    }
  }

  pub fn scale(self, scalar: f32) -> Vector3 {
    Vector3 {
      x: self.x * scalar,
      y: self.y * scalar,
      z: self.z * scalar,
    }
  }
}

impl std::ops::Neg for Vector3 {
  type Output = Vector3;

  fn neg(self) -> Vector3 {
    Vector3 {
      x: -self.x,
      y: -self.y,
      z: -self.z,
    }
  }
}

impl std::ops::Add for Vector3 {
  type Output = Vector3;

  fn add(self, rhs: Vector3) -> Vector3 {
    Vector3 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
      z: self.z + rhs.z,
    }
  }
}

impl std::ops::AddAssign for Vector3 {
  fn add_assign(&mut self, rhs: Vector3) {
    self.x += rhs.x;
    self.y += rhs.y;
    self.z += rhs.z;
  }
}

impl std::ops::Sub for Vector3 {
  type Output = Vector3;

  fn sub(self, rhs: Vector3) -> Vector3 {
    Vector3 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
      z: self.z - rhs.z,
    }
  }
}

impl std::ops::SubAssign for Vector3 {
  fn sub_assign(&mut self, rhs: Vector3) {
    self.x -= rhs.x;
    self.y -= rhs.y;
    self.z -= rhs.z;
  }
}

impl std::ops::Mul<f32> for Vector3 {
  type Output = Vector3;

  fn mul(self, rhs: f32) -> Vector3 {
    Vector3 {
      x: self.x * rhs,
      y: self.y * rhs,
      z: self.z * rhs,
    }
  }
}

impl std::ops::MulAssign<f32> for Vector3 {
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
    self.z *= rhs;
  }
}
