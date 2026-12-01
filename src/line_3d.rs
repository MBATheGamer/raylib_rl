/// Line3D struct
#[derive(Clone, Copy)]
pub struct Line3D {
  start: crate::vector3::Vector3,
  end: crate::vector3::Vector3,
}

impl Line3D {
  /// Line3D constructor
  pub const fn new(start: crate::vector3::Vector3, end: crate::vector3::Vector3) -> Self {
    return Self { start, end };
  }

  /// Draw a line in 3D world space
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawLine3D(self.start, self.end, color) };
  }
}
