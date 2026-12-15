#[repr(C)]
/// Quaternion, 4 components
#[derive(Clone, Copy, PartialEq)]
pub struct Quaternion {
  /// Quaternion x component
  pub x: std::ffi::c_float,

  /// Quaternion y component
  pub y: std::ffi::c_float,

  /// Quaternion z component
  pub z: std::ffi::c_float,

  /// Quaternion w component
  pub w: std::ffi::c_float,
}

impl Quaternion {
  /// Quaternion constructor
  pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Quaternion {
    return Quaternion { x, y, z, w };
  }

  /// Quaternion with components value 0.0
  pub const fn zero() -> Quaternion {
    return Quaternion {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 0.0,
    };
  }

  /// Quaternion with components value 1.0
  pub const fn one() -> Quaternion {
    return Quaternion {
      x: 1.0,
      y: 1.0,
      z: 1.0,
      w: 1.0,
    };
  }

  /// Add two quaternions
  pub fn add(self, q2: Quaternion) -> Quaternion {
    return Quaternion {
      x: self.x + q2.x,
      y: self.y + q2.y,
      z: self.z + q2.z,
      w: self.w + q2.w,
    };
  }

  /// Add quaternion and float value
  pub fn add_value(self, add: f32) -> Quaternion {
    return Quaternion {
      x: self.x + add,
      y: self.y + add,
      z: self.z + add,
      w: self.w + add,
    };
  }

  /// Subtract two quaternions
  pub fn subtract(self, q2: Quaternion) -> Quaternion {
    return Quaternion {
      x: self.x - q2.x,
      y: self.y - q2.y,
      z: self.z - q2.z,
      w: self.w - q2.w,
    };
  }

  /// Subtract quaternion and float value
  pub fn subtract_value(self, sub: f32) -> Quaternion {
    return Quaternion {
      x: self.x - sub,
      y: self.y - sub,
      z: self.z - sub,
      w: self.w - sub,
    };
  }

  /// Get identity quaternion
  pub fn identity() -> Quaternion {
    return Quaternion {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 1.0,
    };
  }

  /// Computes the length of a quaternion
  pub fn length(self) -> f32 {
    return (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
  }

  /// Normalize provided quaternion
  pub fn normalize(self) -> Quaternion {
    let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();

    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };

    return Quaternion {
      x: self.x * ilength,
      y: self.y * ilength,
      z: self.z * ilength,
      w: self.w * ilength,
    };
  }

  /// Invert provided quaternion
  pub fn invert(self) -> Quaternion {
    let length_sq = self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w;

    if length_sq != 0.0 {
      let ilength = 1.0 / length_sq;

      return Quaternion {
        x: self.x * -ilength,
        y: self.y * -ilength,
        z: self.z * -ilength,
        w: self.w * ilength,
      };
    }

    return self;
  }

  /// Calculate two quaternion multiplication
  pub fn multiply(self, q2: Quaternion) -> Quaternion {
    let qax = self.x;
    let qay = self.y;
    let qaz = self.z;
    let qaw = self.w;
    let qbx = q2.x;
    let qby = q2.y;
    let qbz = q2.z;
    let qbw = q2.w;

    return Quaternion {
      x: qax * qbw + qaw * qbx + qay * qbz - qaz * qby,
      y: qay * qbw + qaw * qby + qaz * qbx - qax * qbz,
      z: qaz * qbw + qaw * qbz + qax * qby - qay * qbx,
      w: qaw * qbw - qax * qbx - qay * qby - qaz * qbz,
    };
  }

  /// Scale quaternion by float value
  pub fn scale(self, mul: f32) -> Quaternion {
    return Quaternion {
      x: self.x * mul,
      y: self.y * mul,
      z: self.z * mul,
      w: self.w * mul,
    };
  }

  /// Divide two quaternions
  pub fn divide(self, q2: Quaternion) -> Quaternion {
    return Quaternion {
      x: self.x / q2.x,
      y: self.y / q2.y,
      z: self.z / q2.z,
      w: self.w / q2.w,
    };
  }

  /// Calculate linear interpolation between two quaternions
  pub fn lerp(self, q2: Quaternion, amount: f32) -> Quaternion {
    return Quaternion {
      x: self.x + amount * (q2.x - self.x),
      y: self.y + amount * (q2.y - self.y),
      z: self.z + amount * (q2.z - self.z),
      w: self.w + amount * (q2.w - self.w),
    };
  }

  /// Calculate slerp-optimized interpolation between two quaternions
  pub fn nlerp(self, q2: Quaternion, amount: f32) -> Quaternion {
    // QuaternionLerp(q1, q2, amount)
    let q = Quaternion {
      x: self.x + amount * (q2.x - self.x),
      y: self.y + amount * (q2.y - self.y),
      z: self.z + amount * (q2.z - self.z),
      w: self.w + amount * (q2.w - self.w),
    };

    // QuaternionNormalize(q);
    let length = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };

    return Quaternion {
      x: q.x * ilength,
      y: q.y * ilength,
      z: q.z * ilength,
      w: q.w * ilength,
    };
  }

  /// Calculates spherical linear interpolation between two quaternions
  pub fn slerp(self, mut q2: Quaternion, amount: f32) -> Quaternion {
    let mut cos_half_theta = self.x * q2.x + self.y * q2.y + self.z * q2.z + self.w * q2.w;

    if cos_half_theta < 0.0 {
      q2.x = -q2.x;
      q2.y = -q2.y;
      q2.z = -q2.z;
      q2.w = -q2.w;
      cos_half_theta = -cos_half_theta;
    }

    if cos_half_theta.abs() >= 1.0 {
      return self;
    } else if cos_half_theta > 0.95 {
      return self.nlerp(q2, amount);
    } else {
      let half_theta = cos_half_theta.acos();
      let sin_half_theta = (1.0 - cos_half_theta * cos_half_theta).sqrt();

      if sin_half_theta.abs() < f32::EPSILON {
        return Quaternion {
          x: (self.x * 0.5 + q2.x * 0.5),
          y: (self.y * 0.5 + q2.y * 0.5),
          z: (self.z * 0.5 + q2.z * 0.5),
          w: (self.w * 0.5 + q2.w * 0.5),
        };
      } else {
        let ratio_a = ((1.0 - amount) * half_theta).sin() / sin_half_theta;
        let ratio_b = (amount * half_theta).sin() / sin_half_theta;

        return Quaternion {
          x: (self.x * ratio_a + q2.x * ratio_b),
          y: (self.y * ratio_a + q2.y * ratio_b),
          z: (self.z * ratio_a + q2.z * ratio_b),
          w: (self.w * ratio_a + q2.w * ratio_b),
        };
      }
    }
  }

  /// Calculate quaternion cubic spline interpolation using Cubic Hermite Spline algorithm as described in the GLTF 2.0 specification: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#interpolation-cubic
  pub fn cubic_hermite_spline(
    self,
    out_tangent1: Quaternion,
    q2: Quaternion,
    in_tangent2: Quaternion,
    t: f32,
  ) -> Quaternion {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;

    let p0 = self * h00;
    let m0 = out_tangent1 * h10;
    let p1 = q2 * h01;
    let m1 = in_tangent2 * h11;

    return (p0 + m0 + p1 + m1).normalize();
  }

  /// Calculate quaternion based on the rotation from one vector to another
  pub fn from_vector3_to_vector3(
    from: crate::vector3::Vector3,
    to: crate::vector3::Vector3,
  ) -> Quaternion {
    let mut q = Quaternion {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 0.0,
    };

    // Vector3DotProduct(from, to)
    let cos2_theta = from.x * to.x + from.y * to.y + from.z * to.z;
    // Vector3CrossProduct(from, to)
    let cross = crate::vector3::Vector3 {
      x: from.y * to.z - from.z * to.y,
      y: from.z * to.x - from.x * to.z,
      z: from.x * to.y - from.y * to.x,
    };

    // |from|*|to|
    let lengths =
      (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z + cos2_theta * cos2_theta).sqrt();

    q.x = cross.x;
    q.y = cross.y;
    q.z = cross.z;
    q.w = lengths + cos2_theta;

    // Opposite vectors: cross product is zero, rotate 180 degrees around any axis perpendicular to 'from'
    if lengths > 0.0 && q.w <= lengths * f32::EPSILON {
      if from.x.abs() > from.z.abs() {
        q.x = -from.y;
        q.y = from.x;
        q.z = 0.0;
      } else {
        q.x = 0.0;
        q.y = -from.z;
        q.z = from.y;
      }

      q.w = 0.0;
    }

    // QuaternionNormalize(q);
    // NOTE: Normalize to essentially nlerp the original and identity to 0.5
    let length = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };

    return Quaternion {
      x: q.x * ilength,
      y: q.y * ilength,
      z: q.z * ilength,
      w: q.w * ilength,
    };
  }

  /// Get a matrix for a given quaternion
  pub fn to_matrix(self) -> crate::matrix::Matrix {
    let a2 = self.x * self.x;
    let b2 = self.y * self.y;
    let c2 = self.z * self.z;
    let ac = self.x * self.z;
    let ab = self.x * self.y;
    let bc = self.y * self.z;
    let ad = self.w * self.x;
    let bd = self.w * self.y;
    let cd = self.w * self.z;

    return crate::matrix::Matrix {
      rows: [
        [1.0 - 2.0 * (b2 + c2), 2.0 * (ab - cd), 2.0 * (ac + bd), 0.0],
        [2.0 * (ab + cd), 1.0 - 2.0 * (a2 + c2), 2.0 * (bc - ad), 0.0],
        [2.0 * (ac - bd), 2.0 * (bc + ad), 1.0 - 2.0 * (a2 + b2), 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get the rotation angle and axis for a given quaternion
  pub fn to_axis_angle(mut self) -> (crate::vector3::Vector3, f32) {
    if self.w.abs() > 1.0 {
      // QuaternionNormalize(q);
      let length = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
      let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };

      self.x *= ilength;
      self.y *= ilength;
      self.z *= ilength;
      self.w *= ilength;
    }

    let mut res_axis = crate::vector3::Vector3 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
    };
    let res_angle = 2.0 * self.w.acos();
    let den = (1.0 - self.w * self.w).sqrt();

    if den > f32::EPSILON {
      res_axis.x = self.x / den;
      res_axis.y = self.y / den;
      res_axis.z = self.z / den;
    } else {
      // This occurs when the angle is zero
      // Not a problem, set an arbitrary normalized axis
      res_axis.x = 1.0;
    }

    return (res_axis, res_angle);
  }

  /// Get the quaternion equivalent to Euler angles
  /// NOTE: Rotation order is ZYX
  pub fn from_euler(pitch: f32, yaw: f32, roll: f32) -> Quaternion {
    let x0 = (pitch * 0.5).cos();
    let x1 = (pitch * 0.5).sin();
    let y0 = (yaw * 0.5).cos();
    let y1 = (yaw * 0.5).sin();
    let z0 = (roll * 0.5).cos();
    let z1 = (roll * 0.5).sin();

    return Quaternion {
      x: x1 * y0 * z0 - x0 * y1 * z1,
      y: x0 * y1 * z0 + x1 * y0 * z1,
      z: x0 * y0 * z1 - x1 * y1 * z0,
      w: x0 * y0 * z0 + x1 * y1 * z1,
    };
  }

  /// Get the Euler angles equivalent to quaternion (roll, pitch, yaw)
  /// NOTE: Angles are returned in a Vector3 struct in radians
  pub fn to_euler(self) -> crate::vector3::Vector3 {
    // Roll (x-axis rotation)
    let x0 = 2.0 * (self.w * self.x + self.y * self.z);
    let x1 = 1.0 - 2.0 * (self.x * self.x + self.y * self.y);

    // Pitch (y-axis rotation)
    let mut y0 = 2.0 * (self.w * self.y - self.z * self.x);
    y0 = if y0 > 1.0 { 1.0 } else { y0 };
    y0 = if y0 < -1.0 { -1.0 } else { y0 };

    // Yaw (z-axis rotation)
    let z0 = 2.0 * (self.w * self.z + self.x * self.y);
    let z1 = 1.0 - 2.0 * (self.y * self.y + self.z * self.z);

    return crate::vector3::Vector3 {
      x: x0.atan2(x1),
      y: y0.asin(),
      z: z0.atan2(z1),
    };
  }

  /// Transform a quaternion given a transformation matrix
  pub fn transform(self, mat: crate::matrix::Matrix) -> Quaternion {
    return Quaternion {
      x: mat[0][0] * self.x + mat[0][1] * self.y + mat[0][2] * self.z + mat[0][3] * self.w,
      y: mat[1][0] * self.x + mat[1][1] * self.y + mat[1][2] * self.z + mat[1][3] * self.w,
      z: mat[2][0] * self.x + mat[2][1] * self.y + mat[2][2] * self.z + mat[2][3] * self.w,
      w: mat[3][0] * self.x + mat[3][1] * self.y + mat[3][2] * self.z + mat[3][3] * self.w,
    };
  }
}

impl std::ops::Add for Quaternion {
  type Output = Quaternion;

  /// Add two quaternions
  fn add(self, rhs: Self) -> Quaternion {
    return Quaternion {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
      z: self.z + rhs.z,
      w: self.w + rhs.w,
    };
  }
}

impl std::ops::Add<f32> for Quaternion {
  type Output = Quaternion;

  /// Add quaternion and float value
  fn add(self, rhs: f32) -> Quaternion {
    return Quaternion {
      x: self.x + rhs,
      y: self.y + rhs,
      z: self.z + rhs,
      w: self.w + rhs,
    };
  }
}

impl std::ops::AddAssign for Quaternion {
  /// Add two quaternions
  fn add_assign(&mut self, rhs: Self) {
    self.x += rhs.x;
    self.y += rhs.y;
    self.z += rhs.z;
    self.w += rhs.w;
  }
}

impl std::ops::AddAssign<f32> for Quaternion {
  /// Add quaternion and float value
  fn add_assign(&mut self, rhs: f32) {
    self.x += rhs;
    self.y += rhs;
    self.z += rhs;
    self.w += rhs;
  }
}

impl std::ops::Sub for Quaternion {
  type Output = Quaternion;

  /// Subtract two quaternions
  fn sub(self, rhs: Self) -> Quaternion {
    return Quaternion {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
      z: self.z - rhs.z,
      w: self.w - rhs.w,
    };
  }
}

impl std::ops::Sub<f32> for Quaternion {
  type Output = Quaternion;

  /// Subtract quaternion and float value
  fn sub(self, rhs: f32) -> Quaternion {
    return Quaternion {
      x: self.x - rhs,
      y: self.y - rhs,
      z: self.z - rhs,
      w: self.w - rhs,
    };
  }
}

impl std::ops::SubAssign for Quaternion {
  /// Subtract two quaternions
  fn sub_assign(&mut self, rhs: Self) {
    self.x -= rhs.x;
    self.y -= rhs.y;
    self.z -= rhs.z;
    self.w -= rhs.w;
  }
}

impl std::ops::SubAssign<f32> for Quaternion {
  /// Subtract quaternion and float value
  fn sub_assign(&mut self, rhs: f32) {
    self.x -= rhs;
    self.y -= rhs;
    self.z -= rhs;
    self.w -= rhs;
  }
}

impl std::ops::Mul for Quaternion {
  type Output = Quaternion;

  /// Calculate two quaternion multiplication
  fn mul(self, rhs: Self) -> Quaternion {
    let qax = self.x;
    let qay = self.y;
    let qaz = self.z;
    let qaw = self.w;
    let qbx = rhs.x;
    let qby = rhs.y;
    let qbz = rhs.z;
    let qbw = rhs.w;

    return Quaternion {
      x: qax * qbw + qaw * qbx + qay * qbz - qaz * qby,
      y: qay * qbw + qaw * qby + qaz * qbx - qax * qbz,
      z: qaz * qbw + qaw * qbz + qax * qby - qay * qbx,
      w: qaw * qbw - qax * qbx - qay * qby - qaz * qbz,
    };
  }
}

impl std::ops::Mul<f32> for Quaternion {
  type Output = Quaternion;

  /// Scale quaternion by float value
  fn mul(self, rhs: f32) -> Quaternion {
    return Quaternion {
      x: self.x * rhs,
      y: self.y * rhs,
      z: self.z * rhs,
      w: self.w * rhs,
    };
  }
}

impl std::ops::MulAssign for Quaternion {
  /// Calculate two quaternion multiplication
  fn mul_assign(&mut self, rhs: Self) {
    let qax = self.x;
    let qay = self.y;
    let qaz = self.z;
    let qaw = self.w;
    let qbx = rhs.x;
    let qby = rhs.y;
    let qbz = rhs.z;
    let qbw = rhs.w;

    self.x = qax * qbw + qaw * qbx + qay * qbz - qaz * qby;
    self.y = qay * qbw + qaw * qby + qaz * qbx - qax * qbz;
    self.z = qaz * qbw + qaw * qbz + qax * qby - qay * qbx;
    self.w = qaw * qbw - qax * qbx - qay * qby - qaz * qbz;
  }
}

impl std::ops::MulAssign<f32> for Quaternion {
  /// Scale quaternion by float value
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
    self.z *= rhs;
    self.w *= rhs;
  }
}

impl std::ops::Div for Quaternion {
  type Output = Quaternion;

  /// Divide two quaternions
  fn div(self, rhs: Self) -> Quaternion {
    return Quaternion {
      x: self.x / rhs.x,
      y: self.y / rhs.y,
      z: self.z / rhs.z,
      w: self.w / rhs.w,
    };
  }
}

impl std::ops::DivAssign for Quaternion {
  /// Divide two quaternions
  fn div_assign(&mut self, rhs: Self) {
    self.x /= rhs.x;
    self.y /= rhs.y;
    self.z /= rhs.z;
    self.w /= rhs.w;
  }
}
