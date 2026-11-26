#[repr(C)]
#[derive(Clone, Copy, Default)]
/// Matrix, 4x4 components, column major, OpenGL style, right-handed
pub struct Matrix {
  /// Matrix rows (4 x 4 components)
  pub(crate) rows: [[f32; 4]; 4],
}

impl Matrix {
  /// Compute matrix determinant
  pub fn determinant(self) -> f32 {
    // Using Laplace expansion (https://en.wikipedia.org/wiki/Laplace_expansion),
    // previous operation can be simplified to 40 multiplications, decreasing matrix
    // size from 4x4 to 2x2 using minors

    // Cache the matrix values (speed optimization)
    let m11 = self.rows[0][0];
    let m12 = self.rows[0][1];
    let m13 = self.rows[0][2];
    let m14 = self.rows[0][3];
    let m21 = self.rows[1][0];
    let m22 = self.rows[1][1];
    let m23 = self.rows[1][2];
    let m24 = self.rows[1][3];
    let m31 = self.rows[2][0];
    let m32 = self.rows[2][1];
    let m33 = self.rows[2][2];
    let m34 = self.rows[2][3];
    let m41 = self.rows[3][0];
    let m42 = self.rows[3][1];
    let m43 = self.rows[3][2];
    let m44 = self.rows[3][3];

    return m11
      * (m22 * (m33 * m44 - m43 * m34) - m23 * (m32 * m44 - m42 * m34)
        + m24 * (m32 * m43 - m42 * m33))
      - m12
        * (m21 * (m33 * m44 - m43 * m34) - m23 * (m31 * m44 - m41 * m34)
          + m24 * (m31 * m43 - m41 * m33))
      + m13
        * (m21 * (m32 * m44 - m42 * m34) - m22 * (m31 * m44 - m41 * m34)
          + m24 * (m31 * m42 - m41 * m32))
      - m14
        * (m21 * (m32 * m43 - m42 * m33) - m22 * (m31 * m43 - m41 * m33)
          + m23 * (m31 * m42 - m41 * m32));
  }

  /// Get the trace of the matrix (sum of the values along the diagonal)
  pub fn trace(self) -> f32 {
    return self.rows[0][0] + self.rows[1][1] + self.rows[2][2] + self.rows[3][3];
  }

  /// Transposes provided matrix
  pub fn transpose(self) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0],
          self.rows[1][0],
          self.rows[2][0],
          self.rows[3][0],
        ],
        [
          self.rows[0][1],
          self.rows[1][1],
          self.rows[2][1],
          self.rows[3][1],
        ],
        [
          self.rows[0][2],
          self.rows[1][2],
          self.rows[2][2],
          self.rows[3][2],
        ],
        [
          self.rows[0][3],
          self.rows[1][3],
          self.rows[2][3],
          self.rows[3][3],
        ],
      ],
    };
  }

  /// Invert provided matrix
  pub fn invert(self) -> Matrix {
    // Cache the matrix values (speed optimization)
    let (a00, a01, a02, a03) = (
      self.rows[0][0],
      self.rows[1][0],
      self.rows[2][0],
      self.rows[3][0],
    );
    let (a10, a11, a12, a13) = (
      self.rows[0][1],
      self.rows[1][1],
      self.rows[2][1],
      self.rows[3][1],
    );
    let (a20, a21, a22, a23) = (
      self.rows[0][2],
      self.rows[1][2],
      self.rows[2][2],
      self.rows[3][2],
    );
    let (a30, a31, a32, a33) = (
      self.rows[0][3],
      self.rows[1][3],
      self.rows[2][3],
      self.rows[3][3],
    );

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

    return Matrix {
      rows: [
        [
          (a11 * b11 - a12 * b10 + a13 * b09) * inv_det,
          (-a10 * b11 + a12 * b08 - a13 * b07) * inv_det,
          (a10 * b10 - a11 * b08 + a13 * b06) * inv_det,
          (-a10 * b09 + a11 * b07 - a12 * b06) * inv_det,
        ],
        [
          (-a01 * b11 + a02 * b10 - a03 * b09) * inv_det,
          (a00 * b11 - a02 * b08 + a03 * b07) * inv_det,
          (-a00 * b10 + a01 * b08 - a03 * b06) * inv_det,
          (a00 * b09 - a01 * b07 + a02 * b06) * inv_det,
        ],
        [
          (a31 * b05 - a32 * b04 + a33 * b03) * inv_det,
          (-a30 * b05 + a32 * b02 - a33 * b01) * inv_det,
          (a30 * b04 - a31 * b02 + a33 * b00) * inv_det,
          (-a30 * b03 + a31 * b01 - a32 * b00) * inv_det,
        ],
        [
          (-a21 * b05 + a22 * b04 - a23 * b03) * inv_det,
          (a20 * b05 - a22 * b02 + a23 * b01) * inv_det,
          (-a20 * b04 + a21 * b02 - a23 * b00) * inv_det,
          (a20 * b03 - a21 * b01 + a22 * b00) * inv_det,
        ],
      ],
    };
  }

  /// Get identity matrix
  pub fn identity() -> Matrix {
    return Matrix {
      rows: [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Add two matrices
  pub fn add(self, right: Matrix) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] + right[0][0],
          self.rows[0][1] + right[0][1],
          self.rows[0][2] + right[0][2],
          self.rows[0][3] + right[0][3],
        ],
        [
          self.rows[1][0] + right[1][0],
          self.rows[1][1] + right[1][1],
          self.rows[1][2] + right[1][2],
          self.rows[1][3] + right[1][3],
        ],
        [
          self.rows[2][0] + right[2][0],
          self.rows[2][1] + right[2][1],
          self.rows[2][2] + right[2][2],
          self.rows[2][3] + right[2][3],
        ],
        [
          self.rows[3][0] + right[3][0],
          self.rows[3][1] + right[3][1],
          self.rows[3][2] + right[3][2],
          self.rows[3][3] + right[3][3],
        ],
      ],
    };
  }

  /// Subtract two matrices (left - right)
  pub fn subtract(self, right: Matrix) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] - right[0][0],
          self.rows[0][1] - right[0][1],
          self.rows[0][2] - right[0][2],
          self.rows[0][3] - right[0][3],
        ],
        [
          self.rows[1][0] - right[1][0],
          self.rows[1][1] - right[1][1],
          self.rows[1][2] - right[1][2],
          self.rows[1][3] - right[1][3],
        ],
        [
          self.rows[2][0] - right[2][0],
          self.rows[2][1] - right[2][1],
          self.rows[2][2] - right[2][2],
          self.rows[2][3] - right[2][3],
        ],
        [
          self.rows[3][0] - right[3][0],
          self.rows[3][1] - right[3][1],
          self.rows[3][2] - right[3][2],
          self.rows[3][3] - right[3][3],
        ],
      ],
    };
  }

  /// Get two matrix multiplication
  /// NOTE: When multiplying matrices... the order matters!
  pub fn multiply(self, right: Matrix) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] * right.rows[0][0]
            + self.rows[1][0] * right.rows[0][1]
            + self.rows[2][0] * right.rows[0][2]
            + self.rows[3][0] * right.rows[0][3],
          self.rows[0][1] * right.rows[0][0]
            + self.rows[1][1] * right.rows[0][1]
            + self.rows[2][1] * right.rows[0][2]
            + self.rows[3][1] * right.rows[0][3],
          self.rows[0][2] * right.rows[0][0]
            + self.rows[1][2] * right.rows[0][1]
            + self.rows[2][2] * right.rows[0][2]
            + self.rows[3][2] * right.rows[0][3],
          self.rows[0][3] * right.rows[0][0]
            + self.rows[1][3] * right.rows[0][1]
            + self.rows[2][3] * right.rows[0][2]
            + self.rows[3][3] * right.rows[0][3],
        ],
        [
          self.rows[0][0] * right.rows[1][0]
            + self.rows[1][0] * right.rows[1][1]
            + self.rows[2][0] * right.rows[1][2]
            + self.rows[3][0] * right.rows[1][3],
          self.rows[0][1] * right.rows[1][0]
            + self.rows[1][1] * right.rows[1][1]
            + self.rows[2][1] * right.rows[1][2]
            + self.rows[3][1] * right.rows[1][3],
          self.rows[0][2] * right.rows[1][0]
            + self.rows[1][2] * right.rows[1][1]
            + self.rows[2][2] * right.rows[1][2]
            + self.rows[3][2] * right.rows[1][3],
          self.rows[0][3] * right.rows[1][0]
            + self.rows[1][3] * right.rows[1][1]
            + self.rows[2][3] * right.rows[1][2]
            + self.rows[3][3] * right.rows[1][3],
        ],
        [
          self.rows[0][0] * right.rows[2][0]
            + self.rows[1][0] * right.rows[2][1]
            + self.rows[2][0] * right.rows[2][2]
            + self.rows[3][0] * right.rows[2][3],
          self.rows[0][1] * right.rows[2][0]
            + self.rows[1][1] * right.rows[2][1]
            + self.rows[2][1] * right.rows[2][2]
            + self.rows[3][1] * right.rows[2][3],
          self.rows[0][2] * right.rows[2][0]
            + self.rows[1][2] * right.rows[2][1]
            + self.rows[2][2] * right.rows[2][2]
            + self.rows[3][2] * right.rows[2][3],
          self.rows[0][3] * right.rows[2][0]
            + self.rows[1][3] * right.rows[2][1]
            + self.rows[2][3] * right.rows[2][2]
            + self.rows[3][3] * right.rows[2][3],
        ],
        [
          self.rows[0][0] * right.rows[3][0]
            + self.rows[1][0] * right.rows[3][1]
            + self.rows[2][0] * right.rows[3][2]
            + self.rows[3][0] * right.rows[3][3],
          self.rows[0][1] * right.rows[3][0]
            + self.rows[1][1] * right.rows[3][1]
            + self.rows[2][1] * right.rows[3][2]
            + self.rows[3][1] * right.rows[3][3],
          self.rows[0][2] * right.rows[3][0]
            + self.rows[1][2] * right.rows[3][1]
            + self.rows[2][2] * right.rows[3][2]
            + self.rows[3][2] * right.rows[3][3],
          self.rows[0][3] * right.rows[3][0]
            + self.rows[1][3] * right.rows[3][1]
            + self.rows[2][3] * right.rows[3][2]
            + self.rows[3][3] * right.rows[3][3],
        ],
      ],
    };
  }

  /// Multiply matrix components by value
  pub fn multiply_value(self, value: f32) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] * value,
          self.rows[0][1] * value,
          self.rows[0][2] * value,
          self.rows[0][3] * value,
        ],
        [
          self.rows[1][0] * value,
          self.rows[1][1] * value,
          self.rows[1][2] * value,
          self.rows[1][3] * value,
        ],
        [
          self.rows[2][0] * value,
          self.rows[2][1] * value,
          self.rows[2][2] * value,
          self.rows[2][3] * value,
        ],
        [
          self.rows[3][0] * value,
          self.rows[3][1] * value,
          self.rows[3][2] * value,
          self.rows[3][3] * value,
        ],
      ],
    };
  }

  /// Get translation matrix
  pub fn translate(x: f32, y: f32, z: f32) -> Matrix {
    return Matrix {
      rows: [
        [1.0, 0.0, 0.0, x],
        [0.0, 1.0, 0.0, y],
        [0.0, 0.0, 1.0, z],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Create rotation matrix from axis and angle
  /// NOTE: Angle should be provided in radians
  pub fn rotate(axis: crate::prelude::Vector3, angle: f32) -> Matrix {
    let mut x = axis.x;
    let mut y = axis.y;
    let mut z = axis.z;

    let length_squared = x * x + y * y + z * z;

    if length_squared != 1.0 && length_squared != 0.0 {
      let ilength = 1.0 / length_squared.sqrt();
      x *= ilength;
      y *= ilength;
      z *= ilength;
    }

    let sinres = angle.sin();
    let cosres = angle.cos();
    let t = 1.0 - cosres;

    return Matrix {
      rows: [
        [
          x * x * t + cosres,
          x * y * t - z * sinres,
          x * z * t + y * sinres,
          0.0,
        ],
        [
          y * x * t + z * sinres,
          y * y * t + cosres,
          y * z * t - x * sinres,
          0.0,
        ],
        [
          z * x * t - y * sinres,
          z * y * t + x * sinres,
          z * z * t + cosres,
          0.0,
        ],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get x-rotation matrix
  /// NOTE: Angle must be provided in radians
  pub fn rotate_x(angle: f32) -> Matrix {
    let cosres = angle.cos();
    let sinres = angle.sin();

    return Matrix {
      rows: [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, cosres, -sinres, 0.0],
        [0.0, sinres, cosres, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get y-rotation matrix
  /// NOTE: Angle must be provided in radians
  pub fn rotate_y(angle: f32) -> Matrix {
    let cosres = angle.cos();
    let sinres = angle.sin();

    return Matrix {
      rows: [
        [cosres, 0.0, sinres, 0.0],
        [0.0, 1.0, 0.0, 0.0],
        [-sinres, 0.0, cosres, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get z-rotation matrix
  /// NOTE: Angle must be provided in radians
  pub fn rotate_z(angle: f32) -> Matrix {
    let cosres = angle.cos();
    let sinres = angle.sin();

    return Matrix {
      rows: [
        [cosres, -sinres, 0.0, 0.0],
        [sinres, cosres, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get xyz-rotation matrix
  /// NOTE: Angle must be provided in radians
  pub fn rotate_xyz(angle: crate::vector3::Vector3) -> Matrix {
    let cosz = (-angle.z).cos();
    let sinz = (-angle.z).sin();
    let cosy = (-angle.y).cos();
    let siny = (-angle.y).sin();
    let cosx = (-angle.x).cos();
    let sinx = (-angle.x).sin();

    return Matrix {
      rows: [
        [cosz * cosy, sinz * cosy, -siny, 0.0],
        [
          (cosz * siny * sinx) - (sinz * cosx),
          (sinz * siny * sinx) + (cosz * cosx),
          cosy * sinx,
          0.0,
        ],
        [
          (cosz * siny * cosx) + (sinz * sinx),
          (sinz * siny * cosx) - (cosz * sinx),
          cosy * cosx,
          0.0,
        ],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get zyx-rotation matrix
  /// NOTE: Angle must be provided in radians
  pub fn rotate_zyx(angle: crate::vector3::Vector3) -> Matrix {
    let cosz = angle.z.cos();
    let sinz = angle.z.sin();
    let cosy = angle.y.cos();
    let siny = angle.y.sin();
    let cosx = angle.x.cos();
    let sinx = angle.x.sin();

    return Matrix {
      rows: [
        [
          cosz * cosy,
          cosz * siny * sinx - cosx * sinz,
          sinz * sinx + cosz * cosx * siny,
          0.0,
        ],
        [
          cosy * sinz,
          cosz * cosx + sinz * siny * sinx,
          cosx * sinz * siny - cosz * sinx,
          0.0,
        ],
        [-siny, cosy * sinx, cosy * cosx, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get scaling matrix
  pub fn scale(x: f32, y: f32, z: f32) -> Matrix {
    return Matrix {
      rows: [
        [x, 0.0, 0.0, 0.0],
        [0.0, y, 0.0, 0.0],
        [0.0, 0.0, z, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get perspective projection matrix
  pub fn frustum(
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
    near_plane: f64,
    far_plane: f64,
  ) -> Matrix {
    let right_left = (right - left) as f32;
    let top_bottom = (top - bottom) as f32;
    let far_near = (far_plane - near_plane) as f32;

    return Matrix {
      rows: [
        [
          (near_plane as f32 * 2.0) / right_left,
          0.0,
          (right as f32 + left as f32) / right_left,
          0.0,
        ],
        [
          0.0,
          (near_plane as f32 * 2.0) / top_bottom,
          (top as f32 + bottom as f32) / top_bottom,
          0.0,
        ],
        [
          0.0,
          0.0,
          -(far_plane as f32 + near_plane as f32) / far_near,
          -(far_plane as f32 * near_plane as f32 * 2.0) / far_near,
        ],
        [0.0, 0.0, -1.0, 0.0],
      ],
    };
  }

  /// Get perspective projection matrix
  /// NOTE: Fovy angle must be provided in radians
  pub fn perspective(fov_y: f64, aspect: f64, near_plane: f64, far_plane: f64) -> Matrix {
    let top = near_plane * (fov_y * 0.5).tan();
    let bottom = -top;
    let right = top * aspect;
    let left = -right;

    // MatrixFrustum(-right, right, -top, top, near, far);
    let rl = (right - left) as f32;
    let tb = (top - bottom) as f32;
    let fnp = (far_plane - near_plane) as f32;

    return Matrix {
      rows: [
        [
          (near_plane * 2.0) as f32 / rl,
          0.0,
          (right + left) as f32 / rl,
          0.0,
        ],
        [
          0.0,
          (near_plane * 2.0) as f32 / tb,
          (top + bottom) as f32 / tb,
          0.0,
        ],
        [
          0.0,
          0.0,
          -(far_plane + near_plane) as f32 / fnp,
          -(far_plane * near_plane * 2.0) as f32 / fnp,
        ],
        [0.0, 0.0, -1.0, 0.0],
      ],
    };
  }

  /// Get orthographic projection matrix
  pub fn orthographic(
    left: f64,
    right: f64,
    bottom: f64,
    top: f64,
    near_plane: f64,
    far_plane: f64,
  ) -> Matrix {
    let right_left = (right - left) as f32;
    let top_bottom = (top - bottom) as f32;
    let far_near = (far_plane - near_plane) as f32;

    return Matrix {
      rows: [
        [
          2.0 / right_left,
          0.0,
          0.0,
          -(left as f32 + right as f32) / right_left,
        ],
        [
          0.0,
          2.0 / top_bottom,
          0.0,
          -(top as f32 + bottom as f32) / top_bottom,
        ],
        [
          0.0,
          0.0,
          -2.0 / far_near,
          -(far_plane as f32 + near_plane as f32) / far_near,
        ],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get camera look-at matrix (view matrix)
  pub fn look_at(
    eye: crate::prelude::Vector3,
    target: crate::prelude::Vector3,
    up: crate::prelude::Vector3,
  ) -> Matrix {
    // Vector3Subtract(eye, target)
    let mut vz = crate::prelude::Vector3::new(eye.x - target.x, eye.y - target.y, eye.z - target.z);

    // Vector3Normalize(vz)
    let v = vz;
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };
    vz *= ilength;

    // Vector3CrossProduct(up, vz)
    let mut vx = crate::prelude::Vector3::new(
      up.y * vz.z - up.z * vz.y,
      up.z * vz.x - up.x * vz.z,
      up.x * vz.y - up.y * vz.x,
    );

    // Vector3Normalize(x)
    let v = vx;
    let length = (v.x * v.x + v.y * v.y + v.z * v.z).sqrt();
    let ilength = if length == 0.0 { 1.0 } else { 1.0 / length };
    vx *= ilength;

    // Vector3CrossProduct(vz, vx)
    let vy = crate::prelude::Vector3::new(
      vz.y * vx.z - vz.z * vx.y,
      vz.z * vx.x - vz.x * vx.z,
      vz.x * vx.y - vz.y * vx.x,
    );

    return Matrix {
      rows: [
        [
          vx.x,
          vx.y,
          vx.z,
          -(vx.x * eye.x + vx.y * eye.y + vx.z * eye.z),
        ], // Vector3DotProduct(vx, eye)
        [
          vy.x,
          vy.y,
          vy.z,
          -(vy.x * eye.x + vy.y * eye.y + vy.z * eye.z),
        ], // Vector3DotProduct(vy, eye)
        [
          vz.x,
          vz.y,
          vz.z,
          -(vz.x * eye.x + vz.y * eye.y + vz.z * eye.z),
        ], // Vector3DotProduct(vz, eye)
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Get float array of matrix data
  pub fn to_array(self) -> [f32; 16] {
    return [
      self.rows[0][0],
      self.rows[1][0],
      self.rows[2][0],
      self.rows[3][0],
      self.rows[0][1],
      self.rows[1][1],
      self.rows[2][1],
      self.rows[3][1],
      self.rows[0][2],
      self.rows[1][2],
      self.rows[2][2],
      self.rows[3][2],
      self.rows[0][3],
      self.rows[1][3],
      self.rows[2][3],
      self.rows[3][3],
    ];
  }

  /// Get a quaternion for a given rotation matrix
  pub fn to_quaternion(self) -> crate::quaternion::Quaternion {
    let four_wsquared_minus1 = self.rows[0][0] + self.rows[1][1] + self.rows[2][2];
    let four_xsquared_minus1 = self.rows[0][0] - self.rows[1][1] - self.rows[2][2];
    let four_ysquared_minus1 = self.rows[1][1] - self.rows[0][0] - self.rows[2][2];
    let four_zsquared_minus1 = self.rows[2][2] - self.rows[0][0] - self.rows[1][1];

    let mut biggest_index = 0;
    let mut four_biggest_squared_minus1 = four_wsquared_minus1;

    if four_xsquared_minus1 > four_biggest_squared_minus1 {
      four_biggest_squared_minus1 = four_xsquared_minus1;
      biggest_index = 1;
    }

    if four_ysquared_minus1 > four_biggest_squared_minus1 {
      four_biggest_squared_minus1 = four_ysquared_minus1;
      biggest_index = 2;
    }

    if four_zsquared_minus1 > four_biggest_squared_minus1 {
      four_biggest_squared_minus1 = four_zsquared_minus1;
      biggest_index = 3;
    }

    let biggest_val = (four_biggest_squared_minus1 + 1.0).sqrt() * 0.5;
    let mult = 0.25 / biggest_val;

    return match biggest_index {
      0 => crate::quaternion::Quaternion {
        w: biggest_val,
        x: (self.rows[2][1] - self.rows[1][2]) * mult,
        y: (self.rows[0][2] - self.rows[2][0]) * mult,
        z: (self.rows[1][0] - self.rows[0][1]) * mult,
      },
      1 => crate::quaternion::Quaternion {
        x: biggest_val,
        w: (self.rows[2][1] - self.rows[1][2]) * mult,
        y: (self.rows[1][0] + self.rows[0][1]) * mult,
        z: (self.rows[0][2] + self.rows[2][0]) * mult,
      },
      2 => crate::quaternion::Quaternion {
        y: biggest_val,
        w: (self.rows[0][2] - self.rows[2][0]) * mult,
        x: (self.rows[1][0] + self.rows[0][1]) * mult,
        z: (self.rows[2][1] + self.rows[1][2]) * mult,
      },
      3 => crate::quaternion::Quaternion {
        z: biggest_val,
        w: (self.rows[1][0] - self.rows[0][1]) * mult,
        x: (self.rows[0][2] + self.rows[2][0]) * mult,
        y: (self.rows[2][1] + self.rows[1][2]) * mult,
      },
      _ => crate::quaternion::Quaternion {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 0.0,
      },
    };
  }

  /// Compose a transformation matrix from rotational, translational and scaling components
  pub fn compose(
    translation: crate::vector3::Vector3,
    rotation: crate::quaternion::Quaternion,
    scale: crate::vector3::Vector3,
  ) -> Matrix {
    // Initialize vectors
    let mut right = crate::vector3::Vector3 {
      x: 1.0,
      y: 0.0,
      z: 0.0,
    };
    let mut up = crate::vector3::Vector3 {
      x: 0.0,
      y: 1.0,
      z: 0.0,
    };
    let mut forward = crate::vector3::Vector3 {
      x: 0.0,
      y: 0.0,
      z: 1.0,
    };

    // Scale vectors
    right.x *= scale.x;
    right.y *= scale.x;
    right.z *= scale.x;

    up.x *= scale.y;
    up.y *= scale.y;
    up.z *= scale.y;

    forward.x *= scale.z;
    forward.y *= scale.z;
    forward.z *= scale.z;

    // Rotate vectors
    // NOTE: A copy of each vector is required, every rotated component depends on all original components
    let temp = right;
    // right = Vector3RotateByQuaternion(right, rotation);
    right.x = temp.x
      * (rotation.x * rotation.x + rotation.w * rotation.w
        - rotation.y * rotation.y
        - rotation.z * rotation.z)
      + temp.y * (2.0 * rotation.x * rotation.y - 2.0 * rotation.w * rotation.z)
      + temp.z * (2.0 * rotation.x * rotation.z + 2.0 * rotation.w * rotation.y);
    right.y = temp.x * (2.0 * rotation.w * rotation.z + 2.0 * rotation.x * rotation.y)
      + temp.y
        * (rotation.w * rotation.w - rotation.x * rotation.x + rotation.y * rotation.y
          - rotation.z * rotation.z)
      + temp.z * (-2.0 * rotation.w * rotation.x + 2.0 * rotation.y * rotation.z);
    right.z = temp.x * (-2.0 * rotation.w * rotation.y + 2.0 * rotation.x * rotation.z)
      + temp.y * (2.0 * rotation.w * rotation.x + 2.0 * rotation.y * rotation.z)
      + temp.z
        * (rotation.w * rotation.w - rotation.x * rotation.x - rotation.y * rotation.y
          + rotation.z * rotation.z);

    let temp = up;
    // up = Vector3RotateByQuaternion(up, rotation);
    up.x = temp.x
      * (rotation.x * rotation.x + rotation.w * rotation.w
        - rotation.y * rotation.y
        - rotation.z * rotation.z)
      + temp.y * (2.0 * rotation.x * rotation.y - 2.0 * rotation.w * rotation.z)
      + temp.z * (2.0 * rotation.x * rotation.z + 2.0 * rotation.w * rotation.y);
    up.y = temp.x * (2.0 * rotation.w * rotation.z + 2.0 * rotation.x * rotation.y)
      + temp.y
        * (rotation.w * rotation.w - rotation.x * rotation.x + rotation.y * rotation.y
          - rotation.z * rotation.z)
      + temp.z * (-2.0 * rotation.w * rotation.x + 2.0 * rotation.y * rotation.z);
    up.z = temp.x * (-2.0 * rotation.w * rotation.y + 2.0 * rotation.x * rotation.z)
      + temp.y * (2.0 * rotation.w * rotation.x + 2.0 * rotation.y * rotation.z)
      + temp.z
        * (rotation.w * rotation.w - rotation.x * rotation.x - rotation.y * rotation.y
          + rotation.z * rotation.z);

    let temp = forward;
    // forward = Vector3RotateByQuaternion(forward, rotation);
    forward.x = temp.x
      * (rotation.x * rotation.x + rotation.w * rotation.w
        - rotation.y * rotation.y
        - rotation.z * rotation.z)
      + temp.y * (2.0 * rotation.x * rotation.y - 2.0 * rotation.w * rotation.z)
      + temp.z * (2.0 * rotation.x * rotation.z + 2.0 * rotation.w * rotation.y);
    forward.y = temp.x * (2.0 * rotation.w * rotation.z + 2.0 * rotation.x * rotation.y)
      + temp.y
        * (rotation.w * rotation.w - rotation.x * rotation.x + rotation.y * rotation.y
          - rotation.z * rotation.z)
      + temp.z * (-2.0 * rotation.w * rotation.x + 2.0 * rotation.y * rotation.z);
    forward.z = temp.x * (-2.0 * rotation.w * rotation.y + 2.0 * rotation.x * rotation.z)
      + temp.y * (2.0 * rotation.w * rotation.x + 2.0 * rotation.y * rotation.z)
      + temp.z
        * (rotation.w * rotation.w - rotation.x * rotation.x - rotation.y * rotation.y
          + rotation.z * rotation.z);

    // Set result matrix output
    return Matrix {
      rows: [
        [right.x, up.x, forward.x, translation.x],
        [right.y, up.y, forward.y, translation.y],
        [right.z, up.z, forward.z, translation.z],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };
  }

  /// Decompose a transformation matrix into its rotational, translational and scaling components and remove shear
  /// TODO: WARNING: Following raymath convention and make the function self-contained
  pub fn decompose(
    self,
  ) -> (
    crate::vector3::Vector3,
    crate::quaternion::Quaternion,
    crate::vector3::Vector3,
  ) {
    let eps = 1e-9 as f32;

    // Extract Translation
    let translation = crate::vector3::Vector3 {
      x: self.rows[0][3],
      y: self.rows[1][3],
      z: self.rows[2][3],
    };

    // Matrix Columns - Rotation will be extracted into here
    let mut mat_columns = [
      crate::vector3::Vector3 {
        x: self.rows[0][0],
        y: self.rows[1][0],
        z: self.rows[2][0],
      },
      crate::vector3::Vector3 {
        x: self.rows[0][1],
        y: self.rows[1][1],
        z: self.rows[2][1],
      },
      crate::vector3::Vector3 {
        x: self.rows[0][2],
        y: self.rows[1][2],
        z: self.rows[2][2],
      },
    ];

    // Shear Parameters XY, XZ, and YZ (extract and ignored)
    let mut shear = [0.0f32; 3];

    // Normalized Scale Parameters
    let mut scl = crate::vector3::Vector3 {
      x: 0.0,
      y: 0.0,
      z: 0.0,
    };

    // Max-Normalizing helps numerical stability
    let mut stabilizer = eps;
    for i in 0..3 {
      stabilizer = stabilizer.max(mat_columns[i].x.abs());
      stabilizer = stabilizer.max(mat_columns[i].y.abs());
      stabilizer = stabilizer.max(mat_columns[i].z.abs());
    }
    mat_columns[0] = mat_columns[0] * (1.0 / stabilizer);
    mat_columns[1] = mat_columns[1] * (1.0 / stabilizer);
    mat_columns[2] = mat_columns[2] * (1.0 / stabilizer);

    // X Scale
    scl.x = mat_columns[0].length();
    if scl.x > eps {
      mat_columns[0] = mat_columns[0] * (1.0 / scl.x);
    }

    // Compute XY shear and make col2 orthogonal
    shear[0] = mat_columns[0].dot_product(mat_columns[1]);
    mat_columns[1] = mat_columns[1] - (mat_columns[0] * shear[0]);

    // Y Scale
    scl.y = mat_columns[1].length();
    if scl.y > eps {
      mat_columns[1] = mat_columns[1] * (1.0 / scl.y);
      shear[0] /= scl.y; // Correct XY shear
    }

    // Compute XZ and YZ shears and make col3 orthogonal
    shear[1] = mat_columns[0].dot_product(mat_columns[2]);
    mat_columns[2] = mat_columns[2] - (mat_columns[0] * shear[1]);
    shear[2] = mat_columns[1].dot_product(mat_columns[2]);
    mat_columns[2] = mat_columns[2] - (mat_columns[1] * shear[2]);

    // Z Scale
    scl.z = mat_columns[2].length();
    if scl.z > eps {
      mat_columns[2] = mat_columns[2] * (1.0 / scl.z);
      // shear[1] /= scl.z; // Correct XZ shear
      // shear[2] /= scl.z; // Correct YZ shear
    }

    // matColumns are now orthonormal in O(3). Now ensure its in SO(3) by enforcing det = 1
    if mat_columns[0].dot_product(mat_columns[1].cross_product(mat_columns[2])) < 0.0 {
      scl = -scl;
      mat_columns[0] = -mat_columns[0];
      mat_columns[1] = -mat_columns[1];
      mat_columns[2] = -mat_columns[2];
    }

    // Set Scale
    let scale = scl * stabilizer;

    // Extract Rotation
    let rotation_matrix = Matrix {
      rows: [
        [mat_columns[0].x, mat_columns[1].x, mat_columns[2].x, 0.0],
        [mat_columns[0].y, mat_columns[1].y, mat_columns[2].y, 0.0],
        [mat_columns[0].z, mat_columns[1].z, mat_columns[2].z, 0.0],
        [0.0, 0.0, 0.0, 1.0],
      ],
    };

    let rotation = rotation_matrix.to_quaternion();

    return (translation, rotation, scale);
  }
}

impl std::ops::Add for Matrix {
  type Output = Matrix;

  /// Add two matrices
  fn add(self, rhs: Matrix) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] + rhs[0][0],
          self.rows[0][1] + rhs[0][1],
          self.rows[0][2] + rhs[0][2],
          self.rows[0][3] + rhs[0][3],
        ],
        [
          self.rows[1][0] + rhs[1][0],
          self.rows[1][1] + rhs[1][1],
          self.rows[1][2] + rhs[1][2],
          self.rows[1][3] + rhs[1][3],
        ],
        [
          self.rows[2][0] + rhs[2][0],
          self.rows[2][1] + rhs[2][1],
          self.rows[2][2] + rhs[2][2],
          self.rows[2][3] + rhs[2][3],
        ],
        [
          self.rows[3][0] + rhs[3][0],
          self.rows[3][1] + rhs[3][1],
          self.rows[3][2] + rhs[3][2],
          self.rows[3][3] + rhs[3][3],
        ],
      ],
    };
  }
}

impl std::ops::AddAssign for Matrix {
  /// Add two matrices
  fn add_assign(&mut self, rhs: Matrix) {
    self.rows[0][0] += rhs[0][0];
    self.rows[0][1] += rhs[0][1];
    self.rows[0][2] += rhs[0][2];
    self.rows[0][3] += rhs[0][3];

    self.rows[1][0] += rhs[1][0];
    self.rows[1][1] += rhs[1][1];
    self.rows[1][2] += rhs[1][2];
    self.rows[1][3] += rhs[1][3];

    self.rows[2][0] += rhs[2][0];
    self.rows[2][1] += rhs[2][1];
    self.rows[2][2] += rhs[2][2];
    self.rows[2][3] += rhs[2][3];

    self.rows[3][0] += rhs[3][0];
    self.rows[3][1] += rhs[3][1];
    self.rows[3][2] += rhs[3][2];
    self.rows[3][3] += rhs[3][3];
  }
}

impl std::ops::Sub for Matrix {
  type Output = Matrix;

  /// Subtract two matrices (left - right)
  fn sub(self, rhs: Matrix) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] - rhs[0][0],
          self.rows[0][1] - rhs[0][1],
          self.rows[0][2] - rhs[0][2],
          self.rows[0][3] - rhs[0][3],
        ],
        [
          self.rows[1][0] - rhs[1][0],
          self.rows[1][1] - rhs[1][1],
          self.rows[1][2] - rhs[1][2],
          self.rows[1][3] - rhs[1][3],
        ],
        [
          self.rows[2][0] - rhs[2][0],
          self.rows[2][1] - rhs[2][1],
          self.rows[2][2] - rhs[2][2],
          self.rows[2][3] - rhs[2][3],
        ],
        [
          self.rows[3][0] - rhs[3][0],
          self.rows[3][1] - rhs[3][1],
          self.rows[3][2] - rhs[3][2],
          self.rows[3][3] - rhs[3][3],
        ],
      ],
    };
  }
}

impl std::ops::SubAssign for Matrix {
  /// Subtract two matrices (left - right)
  fn sub_assign(&mut self, rhs: Matrix) {
    self.rows[0][0] -= rhs[0][0];
    self.rows[0][1] -= rhs[0][1];
    self.rows[0][2] -= rhs[0][2];
    self.rows[0][3] -= rhs[0][3];

    self.rows[1][0] -= rhs[1][0];
    self.rows[1][1] -= rhs[1][1];
    self.rows[1][2] -= rhs[1][2];
    self.rows[1][3] -= rhs[1][3];

    self.rows[2][0] -= rhs[2][0];
    self.rows[2][1] -= rhs[2][1];
    self.rows[2][2] -= rhs[2][2];
    self.rows[2][3] -= rhs[2][3];

    self.rows[3][0] -= rhs[3][0];
    self.rows[3][1] -= rhs[3][1];
    self.rows[3][2] -= rhs[3][2];
    self.rows[3][3] -= rhs[3][3];
  }
}

impl std::ops::Mul for Matrix {
  type Output = Self;

  /// Get two matrix multiplication
  /// NOTE: When multiplying matrices... the order matters!
  fn mul(self, rhs: Self) -> Self {
    return Self {
      rows: [
        [
          self.rows[0][0] * rhs.rows[0][0]
            + self.rows[1][0] * rhs.rows[0][1]
            + self.rows[2][0] * rhs.rows[0][2]
            + self.rows[3][0] * rhs.rows[0][3],
          self.rows[0][1] * rhs.rows[0][0]
            + self.rows[1][1] * rhs.rows[0][1]
            + self.rows[2][1] * rhs.rows[0][2]
            + self.rows[3][1] * rhs.rows[0][3],
          self.rows[0][2] * rhs.rows[0][0]
            + self.rows[1][2] * rhs.rows[0][1]
            + self.rows[2][2] * rhs.rows[0][2]
            + self.rows[3][2] * rhs.rows[0][3],
          self.rows[0][3] * rhs.rows[0][0]
            + self.rows[1][3] * rhs.rows[0][1]
            + self.rows[2][3] * rhs.rows[0][2]
            + self.rows[3][3] * rhs.rows[0][3],
        ],
        [
          self.rows[0][0] * rhs.rows[1][0]
            + self.rows[1][0] * rhs.rows[1][1]
            + self.rows[2][0] * rhs.rows[1][2]
            + self.rows[3][0] * rhs.rows[1][3],
          self.rows[0][1] * rhs.rows[1][0]
            + self.rows[1][1] * rhs.rows[1][1]
            + self.rows[2][1] * rhs.rows[1][2]
            + self.rows[3][1] * rhs.rows[1][3],
          self.rows[0][2] * rhs.rows[1][0]
            + self.rows[1][2] * rhs.rows[1][1]
            + self.rows[2][2] * rhs.rows[1][2]
            + self.rows[3][2] * rhs.rows[1][3],
          self.rows[0][3] * rhs.rows[1][0]
            + self.rows[1][3] * rhs.rows[1][1]
            + self.rows[2][3] * rhs.rows[1][2]
            + self.rows[3][3] * rhs.rows[1][3],
        ],
        [
          self.rows[0][0] * rhs.rows[2][0]
            + self.rows[1][0] * rhs.rows[2][1]
            + self.rows[2][0] * rhs.rows[2][2]
            + self.rows[3][0] * rhs.rows[2][3],
          self.rows[0][1] * rhs.rows[2][0]
            + self.rows[1][1] * rhs.rows[2][1]
            + self.rows[2][1] * rhs.rows[2][2]
            + self.rows[3][1] * rhs.rows[2][3],
          self.rows[0][2] * rhs.rows[2][0]
            + self.rows[1][2] * rhs.rows[2][1]
            + self.rows[2][2] * rhs.rows[2][2]
            + self.rows[3][2] * rhs.rows[2][3],
          self.rows[0][3] * rhs.rows[2][0]
            + self.rows[1][3] * rhs.rows[2][1]
            + self.rows[2][3] * rhs.rows[2][2]
            + self.rows[3][3] * rhs.rows[2][3],
        ],
        [
          self.rows[0][0] * rhs.rows[3][0]
            + self.rows[1][0] * rhs.rows[3][1]
            + self.rows[2][0] * rhs.rows[3][2]
            + self.rows[3][0] * rhs.rows[3][3],
          self.rows[0][1] * rhs.rows[3][0]
            + self.rows[1][1] * rhs.rows[3][1]
            + self.rows[2][1] * rhs.rows[3][2]
            + self.rows[3][1] * rhs.rows[3][3],
          self.rows[0][2] * rhs.rows[3][0]
            + self.rows[1][2] * rhs.rows[3][1]
            + self.rows[2][2] * rhs.rows[3][2]
            + self.rows[3][2] * rhs.rows[3][3],
          self.rows[0][3] * rhs.rows[3][0]
            + self.rows[1][3] * rhs.rows[3][1]
            + self.rows[2][3] * rhs.rows[3][2]
            + self.rows[3][3] * rhs.rows[3][3],
        ],
      ],
    };
  }
}

impl std::ops::Mul<f32> for Matrix {
  type Output = Matrix;

  /// Multiply matrix components by value
  fn mul(self, rhs: f32) -> Matrix {
    return Matrix {
      rows: [
        [
          self.rows[0][0] * rhs,
          self.rows[0][1] * rhs,
          self.rows[0][2] * rhs,
          self.rows[0][3] * rhs,
        ],
        [
          self.rows[1][0] * rhs,
          self.rows[1][1] * rhs,
          self.rows[1][2] * rhs,
          self.rows[1][3] * rhs,
        ],
        [
          self.rows[2][0] * rhs,
          self.rows[2][1] * rhs,
          self.rows[2][2] * rhs,
          self.rows[2][3] * rhs,
        ],
        [
          self.rows[3][0] * rhs,
          self.rows[3][1] * rhs,
          self.rows[3][2] * rhs,
          self.rows[3][3] * rhs,
        ],
      ],
    };
  }
}

impl std::ops::MulAssign for Matrix {
  /// Get two matrix multiplication
  /// NOTE: When multiplying matrices... the order matters!
  fn mul_assign(&mut self, rhs: Self) {
    self.rows[0][0] = self.rows[0][0] * rhs.rows[0][0]
      + self.rows[1][0] * rhs.rows[0][1]
      + self.rows[2][0] * rhs.rows[0][2]
      + self.rows[3][0] * rhs.rows[0][3];
    self.rows[1][0] = self.rows[0][0] * rhs.rows[1][0]
      + self.rows[1][0] * rhs.rows[1][1]
      + self.rows[2][0] * rhs.rows[1][2]
      + self.rows[3][0] * rhs.rows[1][3];
    self.rows[2][0] = self.rows[0][0] * rhs.rows[2][0]
      + self.rows[1][0] * rhs.rows[2][1]
      + self.rows[2][0] * rhs.rows[2][2]
      + self.rows[3][0] * rhs.rows[2][3];
    self.rows[3][0] = self.rows[0][0] * rhs.rows[3][0]
      + self.rows[1][0] * rhs.rows[3][1]
      + self.rows[2][0] * rhs.rows[3][2]
      + self.rows[3][0] * rhs.rows[3][3];
    self.rows[0][1] = self.rows[0][1] * rhs.rows[0][0]
      + self.rows[1][1] * rhs.rows[0][1]
      + self.rows[2][1] * rhs.rows[0][2]
      + self.rows[3][1] * rhs.rows[0][3];
    self.rows[1][1] = self.rows[0][1] * rhs.rows[1][0]
      + self.rows[1][1] * rhs.rows[1][1]
      + self.rows[2][1] * rhs.rows[1][2]
      + self.rows[3][1] * rhs.rows[1][3];
    self.rows[2][1] = self.rows[0][1] * rhs.rows[2][0]
      + self.rows[1][1] * rhs.rows[2][1]
      + self.rows[2][1] * rhs.rows[2][2]
      + self.rows[3][1] * rhs.rows[2][3];
    self.rows[3][1] = self.rows[0][1] * rhs.rows[3][0]
      + self.rows[1][1] * rhs.rows[3][1]
      + self.rows[2][1] * rhs.rows[3][2]
      + self.rows[3][1] * rhs.rows[3][3];
    self.rows[0][2] = self.rows[0][2] * rhs.rows[0][0]
      + self.rows[1][2] * rhs.rows[0][1]
      + self.rows[2][2] * rhs.rows[0][2]
      + self.rows[3][2] * rhs.rows[0][3];
    self.rows[1][2] = self.rows[0][2] * rhs.rows[1][0]
      + self.rows[1][2] * rhs.rows[1][1]
      + self.rows[2][2] * rhs.rows[1][2]
      + self.rows[3][2] * rhs.rows[1][3];
    self.rows[2][2] = self.rows[0][2] * rhs.rows[2][0]
      + self.rows[1][2] * rhs.rows[2][1]
      + self.rows[2][2] * rhs.rows[2][2]
      + self.rows[3][2] * rhs.rows[2][3];
    self.rows[3][2] = self.rows[0][2] * rhs.rows[3][0]
      + self.rows[1][2] * rhs.rows[3][1]
      + self.rows[2][2] * rhs.rows[3][2]
      + self.rows[3][2] * rhs.rows[3][3];
    self.rows[0][3] = self.rows[0][3] * rhs.rows[0][0]
      + self.rows[1][3] * rhs.rows[0][1]
      + self.rows[2][3] * rhs.rows[0][2]
      + self.rows[3][3] * rhs.rows[0][3];
    self.rows[1][3] = self.rows[0][3] * rhs.rows[1][0]
      + self.rows[1][3] * rhs.rows[1][1]
      + self.rows[2][3] * rhs.rows[1][2]
      + self.rows[3][3] * rhs.rows[1][3];
    self.rows[2][3] = self.rows[0][3] * rhs.rows[2][0]
      + self.rows[1][3] * rhs.rows[2][1]
      + self.rows[2][3] * rhs.rows[2][2]
      + self.rows[3][3] * rhs.rows[2][3];
    self.rows[3][3] = self.rows[0][3] * rhs.rows[3][0]
      + self.rows[1][3] * rhs.rows[3][1]
      + self.rows[2][3] * rhs.rows[3][2]
      + self.rows[3][3] * rhs.rows[3][3];
  }
}

impl std::ops::MulAssign<f32> for Matrix {
  /// Multiply matrix components by value
  fn mul_assign(&mut self, rhs: f32) {
    self.rows[0][0] *= rhs;
    self.rows[0][1] *= rhs;
    self.rows[0][2] *= rhs;
    self.rows[0][3] *= rhs;

    self.rows[1][0] *= rhs;
    self.rows[1][1] *= rhs;
    self.rows[1][2] *= rhs;
    self.rows[1][3] *= rhs;

    self.rows[2][0] *= rhs;
    self.rows[2][1] *= rhs;
    self.rows[2][2] *= rhs;
    self.rows[2][3] *= rhs;

    self.rows[3][0] *= rhs;
    self.rows[3][1] *= rhs;
    self.rows[3][2] *= rhs;
    self.rows[3][3] *= rhs;
  }
}

impl std::ops::Index<usize> for Matrix {
  type Output = [f32; 4];

  fn index(&self, row: usize) -> &[f32; 4] {
    return &self.rows[row];
  }
}

impl std::ops::IndexMut<usize> for Matrix {
  fn index_mut(&mut self, row: usize) -> &mut [f32; 4] {
    return &mut self.rows[row];
  }
}
