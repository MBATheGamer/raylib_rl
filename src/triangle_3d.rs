#[derive(Clone)]
/// Triangle3D struct
pub struct Triangle3D {
  pub(crate) points: Vec<crate::vector3::Vector3>,
}

impl Triangle3D {
  /// Triangle3D constructor
  pub fn new(
    a: crate::vector3::Vector3,
    b: crate::vector3::Vector3,
    c: crate::vector3::Vector3,
  ) -> Triangle3D {
    return Triangle3D {
      points: vec![a, b, c],
    };
  }

  /// Add point to Triangle3D
  pub fn push(&mut self, point: crate::vector3::Vector3) {
    self.points.push(point);
  }

  /// Remove point from Triangle3D
  pub fn pop(&mut self) -> Option<crate::vector3::Vector3> {
    if self.points.len() > 3 {
      return self.points.pop();
    }

    return None;
  }

  /// Draw a color-filled triangle, counter-clockwise vertex order
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawTriangle3D(self.points[0], self.points[1], self.points[2], color) };
  }

  /// Draw a triangle strip defined by points
  pub fn draw_strip(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawTriangleStrip3D(self.points.as_ptr(), self.points.len() as i32, color)
    };
  }
}
