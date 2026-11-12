use std::ops::{Index, Mul, MulAssign};

#[repr(C)]
#[derive(Clone, Copy)]
/// Matrix, 4x4 components, column major, OpenGL style, right-handed
pub struct Matrix {
  /// Matrix rows (4 x 4 components)
  pub(crate) rows: [[f32; 4]; 4],
}

impl Matrix {
  pub fn multiply(self, rhs: Matrix) -> Matrix {
    return Matrix {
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
}

impl Mul for Matrix {
  type Output = Self;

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

impl MulAssign for Matrix {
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

impl Index<usize> for Matrix {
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
