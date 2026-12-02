/// Plane struct
#[derive(Clone, Copy)]
pub struct Plane {
  pub(crate) center_pos: crate::vector3::Vector3,
  pub(crate) size: crate::vector2::Vector2,
}

impl Plane {
  /// Plane constructor
  pub const fn new(center_pos: crate::vector3::Vector3, size: crate::vector2::Vector2) -> Plane {
    return Plane { center_pos, size };
  }

  /// Draw a plane XZ
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawPlane(self.center_pos, self.size, color) };
  }
}
