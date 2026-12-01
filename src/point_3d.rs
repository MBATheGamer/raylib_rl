/// Vector3 struct
#[derive(Clone, Copy)]
pub struct Point3D {
  pub(crate) position: crate::vector3::Vector3,
}

impl Point3D {
  /// Draw a point in 3D space, actually a small line
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawPoint3D(self.position, color) };
  }
}
