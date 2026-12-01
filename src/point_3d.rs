/// Vector3 struct
#[derive(Clone, Copy)]
pub struct Point3D {
  pub(crate) position: crate::vector3::Vector3,
}

impl Point3D {
  /// Point3D constructor
  pub const fn new(x: f32, y: f32, z: f32) -> Point3D {
    return Point3D {
      position: crate::vector3::Vector3 { x, y, z },
    };
  }

  /// Draw a point in 3D space, actually a small line
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawPoint3D(self.position, color) };
  }
}

impl std::ops::Deref for Point3D {
  type Target = crate::vector3::Vector3;

  fn deref(&self) -> &crate::vector3::Vector3 {
    return &self.position;
  }
}

impl std::ops::DerefMut for Point3D {
  fn deref_mut(&mut self) -> &mut crate::vector3::Vector3 {
    return &mut self.position;
  }
}
