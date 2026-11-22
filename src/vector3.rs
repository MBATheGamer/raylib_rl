#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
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
  /// Vector3 constructor
  pub const fn new(x: f32, y: f32, z: f32) -> Vector3 {
    return Vector3 { x, y, z };
  }

  /// Vector with components value 0.0
  pub const fn zero() -> Vector3 {
    return Vector3 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
    };
  }

  /// Vector with components value 1.0
  pub const fn one() -> Vector3 {
    return Vector3 {
      x: 1.0,
      y: 1.0,
      z: 1.0,
    };
  }

  /// Add two vectors
  pub fn add(self, rhs: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
      z: self.z + rhs.z,
    };
  }

  /// Add vector and float value
  pub fn add_value(self, add: f32) -> Vector3 {
    return Vector3 {
      x: self.x + add,
      y: self.y + add,
      z: self.z + add,
    };
  }

  /// Subtract two vectors
  pub fn subtract(self, rhs: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
      z: self.z - rhs.z,
    };
  }

  /// Subtract vector by float value
  pub fn subtract_value(self, sub: f32) -> Vector3 {
    return Vector3 {
      x: self.x - sub,
      y: self.y - sub,
      z: self.z - sub,
    };
  }

  /// Multiply vector by scalar
  pub fn scale(self, scalar: f32) -> Vector3 {
    return Vector3 {
      x: self.x * scalar,
      y: self.y * scalar,
      z: self.z * scalar,
    };
  }

  /// Multiply vector by vector
  pub fn multiply(self, v2: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x * v2.x,
      y: self.y * v2.y,
      z: self.z * v2.z,
    };
  }

  /// Calculate two vectors cross product
  pub fn cross_product(self, other: Vector3) -> Vector3 {
    return Vector3 {
      x: self.y * other.z - self.z * other.y,
      y: self.z * other.x - self.x * other.z,
      z: self.x * other.y - self.y * other.x,
    };
  }

  /// Calculate one vector perpendicular vector
  pub fn perpendicular(self) -> Vector3 {
    let mut min = self.x.abs();
    let mut cardinal_axis = Vector3 {
      x: 1.0,
      y: 0.0,
      z: 0.0,
    };

    if self.y.abs() < min {
      min = self.y.abs();
      let tmp = Vector3 {
        x: 0.0,
        y: 1.0,
        z: 0.0,
      };
      cardinal_axis = tmp;
    }

    if self.z.abs() < min {
      let tmp = Vector3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
      };
      cardinal_axis = tmp;
    }

    // Cross product between vectors
    return Vector3 {
      x: self.y * cardinal_axis.z - self.z * cardinal_axis.y,
      y: self.z * cardinal_axis.x - self.x * cardinal_axis.z,
      z: self.x * cardinal_axis.y - self.y * cardinal_axis.x,
    };
  }

  /// Calculate vector length
  pub fn length(self) -> f32 {
    return (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();
  }

  /// Calculate vector square length
  pub fn length_sqr(self) -> f32 {
    return self.x * self.x + self.y * self.y + self.z * self.z;
  }

  /// Calculate two vectors dot product
  pub fn dot_product(self, other: Vector3) -> f32 {
    return self.x * other.x + self.y * other.y + self.z * other.z;
  }

  /// Calculate distance between two vectors
  pub fn distance(self, other: Vector3) -> f32 {
    let dx = other.x - self.x;
    let dy = other.y - self.y;
    let dz = other.z - self.z;

    return (dx * dx + dy * dy + dz * dz).sqrt();
  }

  /// Calculate square distance between two vectors
  pub fn distance_sqr(self, v2: Vector3) -> f32 {
    let dx = v2.x - self.x;
    let dy = v2.y - self.y;
    let dz = v2.z - self.z;

    return dx * dx + dy * dy + dz * dz;
  }

  /// Calculate angle between two vectors
  pub fn angle(self, other: Vector3) -> f32 {
    let cross = Vector3 {
      x: self.y * other.z - self.z * other.y,
      y: self.z * other.x - self.x * other.z,
      z: self.x * other.y - self.y * other.x,
    };
    let len = (cross.x * cross.x + cross.y * cross.y + cross.z * cross.z).sqrt();
    let dot = self.x * other.x + self.y * other.y + self.z * other.z;

    return len.atan2(dot);
  }

  /// Negate provided vector (invert direction)
  pub fn negate(self) -> Vector3 {
    return Vector3 {
      x: -self.x,
      y: -self.y,
      z: -self.z,
    };
  }

  /// Divide vector by vector
  pub fn divide(self, v2: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x / v2.x,
      y: self.y / v2.y,
      z: self.z / v2.z,
    };
  }

  /// Normalize provided vector
  pub fn normalize(self) -> Vector3 {
    let length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();

    if length != 0.0 {
      let length = 1.0 / length;

      return Vector3 {
        x: self.x * length,
        y: self.y * length,
        z: self.z * length,
      };
    }

    return self;
  }

  /// Calculate the projection of the vector v1 on to v2
  pub fn project(self, v2: Vector3) -> Vector3 {
    let v1dv2 = self.x * v2.x + self.y * v2.y + self.z * v2.z;
    let v2dv2 = v2.x * v2.x + v2.y * v2.y + v2.z * v2.z;

    let mag = v1dv2 / v2dv2;

    return Vector3 {
      x: v2.x * mag,
      y: v2.y * mag,
      z: v2.z * mag,
    };
  }

  /// Calculate the rejection of the vector v1 on to v2
  pub fn reject(self, v2: Vector3) -> Vector3 {
    let v1dv2 = self.x * v2.x + self.y * v2.y + self.z * v2.z;
    let v2dv2 = v2.x * v2.x + v2.y * v2.y + v2.z * v2.z;

    let mag = v1dv2 / v2dv2;

    return Vector3 {
      x: self.x - (v2.x * mag),
      y: self.y - (v2.y * mag),
      z: self.z - (v2.z * mag),
    };
  }

  /// Orthonormalize provided vectors
  /// Makes vectors normalized and orthogonal to each other
  /// Gram-Schmidt function implementation
  pub fn ortho_normalize(&mut self, v2: &mut Vector3) {
    // Vector3Normalize(*v1);
    let v = *self;
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };
    self.x *= ilength;
    self.y *= ilength;
    self.z *= ilength;

    // Vector3CrossProduct(*v1, *v2)
    let mut vn1 = Vector3 {
      x: self.y * v2.z - self.z * v2.y,
      y: self.z * v2.x - self.x * v2.z,
      z: self.x * v2.y - self.y * v2.x,
    };

    // Vector3Normalize(vn1);
    let v = vn1;
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };
    vn1.x *= ilength;
    vn1.y *= ilength;
    vn1.z *= ilength;

    // Vector3CrossProduct(vn1, *v1)
    let vn2 = Vector3 {
      x: vn1.y * self.z - vn1.z * self.y,
      y: vn1.z * self.x - vn1.x * self.z,
      z: vn1.x * self.y - vn1.y * self.x,
    };

    *v2 = vn2;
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

  /// Transform a vector by quaternion rotation
  pub fn rotate_by_quaternion(self, q: crate::quaternion::Quaternion) -> Vector3 {
    return Vector3 {
      x: self.x * (q.x * q.x + q.w * q.w - q.y * q.y - q.z * q.z)
        + self.y * (2.0 * q.x * q.y - 2.0 * q.w * q.z)
        + self.z * (2.0 * q.x * q.z + 2.0 * q.w * q.y),
      y: self.x * (2.0 * q.w * q.z + 2.0 * q.x * q.y)
        + self.y * (q.w * q.w - q.x * q.x + q.y * q.y - q.z * q.z)
        + self.z * (-2.0 * q.w * q.x + 2.0 * q.y * q.z),
      z: self.x * (-2.0 * q.w * q.y + 2.0 * q.x * q.z)
        + self.y * (2.0 * q.w * q.x + 2.0 * q.y * q.z)
        + self.z * (q.w * q.w - q.x * q.x - q.y * q.y + q.z * q.z),
    };
  }

  /// Rotates a vector around an axis
  pub fn rotate_by_axis_angle(self, mut axis: Vector3, mut angle: f32) -> Vector3 {
    // Using Euler-Rodrigues Formula
    // Ref.: https://en.wikipedia.org/w/index.php?title=Euler%E2%80%93Rodrigues_formula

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

    return Vector3 {
      x: self.x + w_v.x + w_wv.x,
      y: self.y + w_v.y + w_wv.y,
      z: self.z + w_v.z + w_wv.z,
    };
  }

  /// Move Vector towards target
  pub fn move_towards(self, target: Vector3, max_distance: f32) -> Vector3 {
    let dx = target.x - self.x;
    let dy = target.y - self.y;
    let dz = target.z - self.z;
    let value = (dx * dx) + (dy * dy) + (dz * dz);

    if value == 0.0 || max_distance >= 0.0 && value <= max_distance * max_distance {
      return target;
    }

    let dist = value.sqrt();

    return Vector3 {
      x: self.x + dx / dist * max_distance,
      y: self.y + dy / dist * max_distance,
      z: self.z + dz / dist * max_distance,
    };
  }

  /// Calculate linear interpolation between two vectors
  pub fn lerp(self, other: Vector3, amount: f32) -> Vector3 {
    return Vector3 {
      x: self.x + amount * (other.x - self.x),
      y: self.y + amount * (other.y - self.y),
      z: self.z + amount * (other.z - self.z),
    };
  }

  /// Calculate cubic hermite interpolation between two vectors and their tangents as described in the GLTF 2.0 specification: https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html#interpolation-cubic
  pub fn cubic_hermite(
    self,
    tangent1: Vector3,
    v2: Vector3,
    tangent2: Vector3,
    amount: f32,
  ) -> Vector3 {
    let amount_pow2 = amount * amount;
    let amount_pow3 = amount * amount * amount;

    return Vector3 {
      x: (2.0 * amount_pow3 - 3.0 * amount_pow2 + 1.0) * self.x
        + (amount_pow3 - 2.0 * amount_pow2 + amount) * tangent1.x
        + (-2.0 * amount_pow3 + 3.0 * amount_pow2) * v2.x
        + (amount_pow3 - amount_pow2) * tangent2.x,
      y: (2.0 * amount_pow3 - 3.0 * amount_pow2 + 1.0) * self.y
        + (amount_pow3 - 2.0 * amount_pow2 + amount) * tangent1.y
        + (-2.0 * amount_pow3 + 3.0 * amount_pow2) * v2.y
        + (amount_pow3 - amount_pow2) * tangent2.y,
      z: (2.0 * amount_pow3 - 3.0 * amount_pow2 + 1.0) * self.z
        + (amount_pow3 - 2.0 * amount_pow2 + amount) * tangent1.z
        + (-2.0 * amount_pow3 + 3.0 * amount_pow2) * v2.z
        + (amount_pow3 - amount_pow2) * tangent2.z,
    };
  }

  /// Calculate reflected vector to normal
  pub fn reflect(self, normal: Vector3) -> Vector3 {
    // I is the original vector
    // N is the normal of the incident plane
    // R = I - (2*N*(DotProduct[I, N]))

    let dot_product = self.x * normal.x + self.y * normal.y + self.z * normal.z;

    return Vector3 {
      x: self.x - (2.0 * normal.x) * dot_product,
      y: self.y - (2.0 * normal.y) * dot_product,
      z: self.z - (2.0 * normal.z) * dot_product,
    };
  }

  /// Get min value for each pair of components
  pub fn min(self, v2: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x.min(v2.x),
      y: self.y.min(v2.y),
      z: self.z.min(v2.z),
    };
  }

  /// Get max value for each pair of components
  pub fn max(self, v2: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x.max(v2.x),
      y: self.y.max(v2.y),
      z: self.z.max(v2.z),
    };
  }

  /// Compute barycenter coordinates (u, v, w) for point p with respect to triangle (a, b, c)
  /// NOTE: Assumes P is on the plane of the triangle
  pub fn barycenter(self, a: Vector3, b: Vector3, c: Vector3) -> Vector3 {
    let v0 = Vector3 {
      x: b.x - a.x,
      y: b.y - a.y,
      z: b.z - a.z,
    }; // Vector3Subtract(b, a)
    let v1 = Vector3 {
      x: c.x - a.x,
      y: c.y - a.y,
      z: c.z - a.z,
    }; // Vector3Subtract(c, a)
    let v2 = Vector3 {
      x: self.x - a.x,
      y: self.y - a.y,
      z: self.z - a.z,
    }; // Vector3Subtract(p, a)
    let d00 = v0.x * v0.x + v0.y * v0.y + v0.z * v0.z; // Vector3DotProduct(v0, v0)
    let d01 = v0.x * v1.x + v0.y * v1.y + v0.z * v1.z; // Vector3DotProduct(v0, v1)
    let d11 = v1.x * v1.x + v1.y * v1.y + v1.z * v1.z; // Vector3DotProduct(v1, v1)
    let d20 = v2.x * v0.x + v2.y * v0.y + v2.z * v0.z; // Vector3DotProduct(v2, v0)
    let d21 = v2.x * v1.x + v2.y * v1.y + v2.z * v1.z; // Vector3DotProduct(v2, v1)

    let denom = d00 * d11 - d01 * d01;

    return Vector3 {
      x: 1.0 - ((d00 * d21 - d01 * d20) / denom + (d11 * d20 - d01 * d21) / denom),
      y: (d11 * d20 - d01 * d21) / denom,
      z: (d00 * d21 - d01 * d20) / denom,
    };
  }

  /// Projects a Vector3 from screen space into object space
  /// NOTE: Self-contained function, no other raymath functions are called
  pub fn unproject(
    self,
    projection: crate::matrix::Matrix,
    view: crate::matrix::Matrix,
  ) -> Vector3 {
    // Calculate unprojected matrix (multiply view matrix by projection matrix) and invert it
    let mat_view_proj = crate::matrix::Matrix {
      // MatrixMultiply(view, projection);
      rows: [
        [
          view[0][0] * projection[0][0]
            + view[1][0] * projection[0][1]
            + view[2][0] * projection[0][2]
            + view[3][0] * projection[0][3],
          view[0][0] * projection[1][0]
            + view[1][0] * projection[1][1]
            + view[2][0] * projection[1][2]
            + view[3][0] * projection[1][3],
          view[0][0] * projection[2][0]
            + view[1][0] * projection[2][1]
            + view[2][0] * projection[2][2]
            + view[3][0] * projection[2][3],
          view[0][0] * projection[3][0]
            + view[1][0] * projection[3][1]
            + view[2][0] * projection[3][2]
            + view[3][0] * projection[3][3],
        ],
        [
          view[0][1] * projection[0][0]
            + view[1][1] * projection[0][1]
            + view[2][1] * projection[0][2]
            + view[3][1] * projection[0][3],
          view[0][1] * projection[1][0]
            + view[1][1] * projection[1][1]
            + view[2][1] * projection[1][2]
            + view[3][1] * projection[1][3],
          view[0][1] * projection[2][0]
            + view[1][1] * projection[2][1]
            + view[2][1] * projection[2][2]
            + view[3][1] * projection[2][3],
          view[0][1] * projection[3][0]
            + view[1][1] * projection[3][1]
            + view[2][1] * projection[3][2]
            + view[3][1] * projection[3][3],
        ],
        [
          view[0][2] * projection[0][0]
            + view[1][2] * projection[0][1]
            + view[2][2] * projection[0][2]
            + view[3][2] * projection[0][3],
          view[0][2] * projection[1][0]
            + view[1][2] * projection[1][1]
            + view[2][2] * projection[1][2]
            + view[3][2] * projection[1][3],
          view[0][2] * projection[2][0]
            + view[1][2] * projection[2][1]
            + view[2][2] * projection[2][2]
            + view[3][2] * projection[2][3],
          view[0][2] * projection[3][0]
            + view[1][2] * projection[3][1]
            + view[2][2] * projection[3][2]
            + view[3][2] * projection[3][3],
        ],
        [
          view[0][3] * projection[0][0]
            + view[1][3] * projection[0][1]
            + view[2][3] * projection[0][2]
            + view[3][3] * projection[0][3],
          view[0][3] * projection[1][0]
            + view[1][3] * projection[1][1]
            + view[2][3] * projection[1][2]
            + view[3][3] * projection[1][3],
          view[0][3] * projection[2][0]
            + view[1][3] * projection[2][1]
            + view[2][3] * projection[2][2]
            + view[3][3] * projection[2][3],
          view[0][3] * projection[3][0]
            + view[1][3] * projection[3][1]
            + view[2][3] * projection[3][2]
            + view[3][3] * projection[3][3],
        ],
      ],
    };

    // Calculate inverted matrix -> MatrixInvert(matViewProj);
    // Cache the matrix values (speed optimization)
    let a00 = mat_view_proj[0][0];
    let a01 = mat_view_proj[1][0];
    let a02 = mat_view_proj[2][0];
    let a03 = mat_view_proj[3][0];
    let a10 = mat_view_proj[0][1];
    let a11 = mat_view_proj[1][1];
    let a12 = mat_view_proj[2][1];
    let a13 = mat_view_proj[3][1];
    let a20 = mat_view_proj[0][2];
    let a21 = mat_view_proj[1][2];
    let a22 = mat_view_proj[2][2];
    let a23 = mat_view_proj[3][2];
    let a30 = mat_view_proj[0][3];
    let a31 = mat_view_proj[1][3];
    let a32 = mat_view_proj[2][3];
    let a33 = mat_view_proj[3][3];

    let b00 = a00 * a11 - a01 * a10;
    let b01 = a00 * a12 - a02 * a10;
    let b02 = a00 * a13 - a03 * a10;
    let b03 = a01 * a12 - a02 * a11;
    let b04 = a01 * a13 - a03 * a11;
    let b05 = a02 * a13 - a03 * a12;
    let b06 = a20 * a31 - a21 * a30;
    let b07 = a20 * a32 - a22 * a30;
    let b08 = a20 * a33 - a23 * a30;
    let b09 = a21 * a32 - a22 * a31;
    let b10 = a21 * a33 - a23 * a31;
    let b11 = a22 * a33 - a23 * a32;

    // Calculate the invert determinant (inlined to avoid double-caching)
    let inv_det = 1.0 / (b00 * b11 - b01 * b10 + b02 * b09 + b03 * b08 - b04 * b07 + b05 * b06);

    let mat_view_proj_inv = crate::matrix::Matrix {
      rows: [
        [
          (a11 * b11 - a12 * b10 + a13 * b09) * inv_det,
          (-a01 * b11 + a02 * b10 - a03 * b09) * inv_det,
          (a31 * b05 - a32 * b04 + a33 * b03) * inv_det,
          (-a21 * b05 + a22 * b04 - a23 * b03) * inv_det,
        ],
        [
          (-a10 * b11 + a12 * b08 - a13 * b07) * inv_det,
          (a00 * b11 - a02 * b08 + a03 * b07) * inv_det,
          (-a30 * b05 + a32 * b02 - a33 * b01) * inv_det,
          (a20 * b05 - a22 * b02 + a23 * b01) * inv_det,
        ],
        [
          (a10 * b10 - a11 * b08 + a13 * b06) * inv_det,
          (-a00 * b10 + a01 * b08 - a03 * b06) * inv_det,
          (a30 * b04 - a31 * b02 + a33 * b00) * inv_det,
          (-a20 * b04 + a21 * b02 - a23 * b00) * inv_det,
        ],
        [
          (-a10 * b09 + a11 * b07 - a12 * b06) * inv_det,
          (a00 * b09 - a01 * b07 + a02 * b06) * inv_det,
          (-a30 * b03 + a31 * b01 - a32 * b00) * inv_det,
          (a20 * b03 - a21 * b01 + a22 * b00) * inv_det,
        ],
      ],
    };

    // Create quaternion from source point
    let quat = crate::quaternion::Quaternion {
      x: self.x,
      y: self.y,
      z: self.z,
      w: 1.0,
    };

    // Multiply quat point by unprojected matrix
    let qtransformed = crate::quaternion::Quaternion {
      // QuaternionTransform(quat, matViewProjInv)
      x: mat_view_proj_inv[0][0] * quat.x
        + mat_view_proj_inv[0][1] * quat.y
        + mat_view_proj_inv[0][2] * quat.z
        + mat_view_proj_inv[0][3] * quat.w,
      y: mat_view_proj_inv[1][0] * quat.x
        + mat_view_proj_inv[1][1] * quat.y
        + mat_view_proj_inv[1][2] * quat.z
        + mat_view_proj_inv[1][3] * quat.w,
      z: mat_view_proj_inv[2][0] * quat.x
        + mat_view_proj_inv[2][1] * quat.y
        + mat_view_proj_inv[2][2] * quat.z
        + mat_view_proj_inv[2][3] * quat.w,
      w: mat_view_proj_inv[3][0] * quat.x
        + mat_view_proj_inv[3][1] * quat.y
        + mat_view_proj_inv[3][2] * quat.z
        + mat_view_proj_inv[3][3] * quat.w,
    };

    // Normalized world points in vectors
    return Vector3 {
      x: qtransformed.x / qtransformed.w,
      y: qtransformed.y / qtransformed.w,
      z: qtransformed.z / qtransformed.w,
    };
  }

  /// Get Vector3 as float array
  pub fn to_array(self) -> [f32; 3] {
    return [self.x, self.y, self.z];
  }

  /// Invert the given vector
  pub fn invert(self) -> Vector3 {
    return Vector3 {
      x: 1.0 / self.x,
      y: 1.0 / self.y,
      z: 1.0 / self.z,
    };
  }

  /// Clamp the components of the vector between min and max values specified by the given vectors
  pub fn clamp(self, min: Vector3, max: Vector3) -> Vector3 {
    return Vector3 {
      x: max.x.min(min.x.max(self.x)),
      y: max.y.min(min.y.max(self.y)),
      z: max.z.min(min.z.max(self.z)),
    };
  }

  /// Clamp the magnitude of the vector between two values
  pub fn clamp_value(self, min: f32, max: f32) -> Vector3 {
    let mut length = (self.x * self.x) + (self.y * self.y) + (self.z * self.z);

    if length > 0.0 {
      length = length.sqrt();

      let scale = if length < min {
        min / length
      } else if length > max {
        max / length
      } else {
        1.0 // By default, 1 as the neutral element
      };

      return Vector3 {
        x: self.x * scale,
        y: self.y * scale,
        z: self.z * scale,
      };
    }

    return self;
  }

  /// Compute the direction of a refracted ray
  /// self: normalized direction of the incoming ray
  /// normal: normalized normal vector of the interface of two optical media
  /// ratio: ratio of the refractive index of the medium from where the ray comes to the refractive index of the medium on the other side of the surface
  pub fn refract(v: Vector3, normal: Vector3, ratio: f32) -> Vector3 {
    let dot = v.x * normal.x + v.y * normal.y + v.z * normal.z;
    let mut d = 1.0 - ratio * ratio * (1.0 - dot * dot);

    if d >= 0.0 {
      d = d.sqrt();

      return Vector3 {
        x: ratio * v.x - (ratio * dot + d) * normal.x,
        y: ratio * v.y - (ratio * dot + d) * normal.y,
        z: ratio * v.z - (ratio * dot + d) * normal.z,
      };
    }

    return Vector3 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
    };
  }

  /// Get rotation quaternion for an angle and axis
  /// NOTE: Angle must be provided in radians
  pub fn to_quaternion(mut self, mut angle: f32) -> crate::quaternion::Quaternion {
    let mut length = (self.x * self.x + self.y * self.y + self.z * self.z).sqrt();

    if length != 0.0 {
      angle *= 0.5;

      // Vector3Normalize(axis)
      let ilength = 1.0 / length;
      self.x *= ilength;
      self.y *= ilength;
      self.z *= ilength;

      let sinres = angle.sin();
      let cosres = angle.cos();

      let q = crate::quaternion::Quaternion {
        x: self.x * sinres,
        y: self.y * sinres,
        z: self.z * sinres,
        w: cosres,
      };

      // QuaternionNormalize(q);
      length = (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt();
      let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };

      return crate::quaternion::Quaternion {
        x: q.x * ilength,
        y: q.y * ilength,
        z: q.z * ilength,
        w: q.w * ilength,
      };
    }

    return crate::quaternion::Quaternion {
      x: 0.0,
      y: 0.0,
      z: 0.0,
      w: 1.0,
    };
  }
}

impl std::ops::Add for Vector3 {
  type Output = Vector3;

  /// Add two vectors
  fn add(self, rhs: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x + rhs.x,
      y: self.y + rhs.y,
      z: self.z + rhs.z,
    };
  }
}

impl std::ops::Add<f32> for Vector3 {
  type Output = Vector3;

  /// Add vector and float value
  fn add(self, rhs: f32) -> Vector3 {
    return Vector3 {
      x: self.x + rhs,
      y: self.y + rhs,
      z: self.z + rhs,
    };
  }
}

impl std::ops::AddAssign for Vector3 {
  /// Add two vectors
  fn add_assign(&mut self, rhs: Vector3) {
    self.x += rhs.x;
    self.y += rhs.y;
    self.z += rhs.z;
  }
}

impl std::ops::AddAssign<f32> for Vector3 {
  /// Add vector and float value
  fn add_assign(&mut self, rhs: f32) {
    self.x += rhs;
    self.y += rhs;
    self.z += rhs;
  }
}

impl std::ops::Sub for Vector3 {
  type Output = Vector3;

  /// Subtract two vectors
  fn sub(self, rhs: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x - rhs.x,
      y: self.y - rhs.y,
      z: self.z - rhs.z,
    };
  }
}

impl std::ops::Sub<f32> for Vector3 {
  type Output = Vector3;

  /// Subtract vector by float value
  fn sub(self, rhs: f32) -> Vector3 {
    return Vector3 {
      x: self.x - rhs,
      y: self.y - rhs,
      z: self.z - rhs,
    };
  }
}

impl std::ops::SubAssign for Vector3 {
  /// Subtract two vectors
  fn sub_assign(&mut self, rhs: Vector3) {
    self.x -= rhs.x;
    self.y -= rhs.y;
    self.z -= rhs.z;
  }
}

impl std::ops::SubAssign<f32> for Vector3 {
  /// Subtract vector by float value
  fn sub_assign(&mut self, rhs: f32) {
    self.x -= rhs;
    self.y -= rhs;
    self.z -= rhs;
  }
}

impl std::ops::Mul for Vector3 {
  type Output = Vector3;

  /// Multiply vector by vector
  fn mul(self, rhs: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x * rhs.x,
      y: self.y * rhs.y,
      z: self.z * rhs.z,
    };
  }
}

impl std::ops::Mul<f32> for Vector3 {
  type Output = Vector3;

  /// Multiply vector by scalar
  fn mul(self, rhs: f32) -> Vector3 {
    return Vector3 {
      x: self.x * rhs,
      y: self.y * rhs,
      z: self.z * rhs,
    };
  }
}

impl std::ops::MulAssign for Vector3 {
  /// Multiply vector by vector
  fn mul_assign(&mut self, rhs: Vector3) {
    self.x *= rhs.x;
    self.y *= rhs.y;
    self.z *= rhs.z;
  }
}

impl std::ops::MulAssign<f32> for Vector3 {
  /// Multiply vector by scalar
  fn mul_assign(&mut self, rhs: f32) {
    self.x *= rhs;
    self.y *= rhs;
    self.z *= rhs;
  }
}

impl std::ops::Div for Vector3 {
  type Output = Vector3;

  /// Divide vector by vector
  fn div(self, rhs: Vector3) -> Vector3 {
    return Vector3 {
      x: self.x / rhs.x,
      y: self.y / rhs.y,
      z: self.z / rhs.z,
    };
  }
}

impl std::ops::DivAssign for Vector3 {
  /// Divide vector by vector
  fn div_assign(&mut self, rhs: Vector3) {
    self.x /= rhs.x;
    self.y /= rhs.y;
    self.z /= rhs.z;
  }
}

impl std::ops::Neg for Vector3 {
  type Output = Vector3;

  /// Negate provided vector (invert direction)
  fn neg(self) -> Vector3 {
    return Vector3 {
      x: -self.x,
      y: -self.y,
      z: -self.z,
    };
  }
}
