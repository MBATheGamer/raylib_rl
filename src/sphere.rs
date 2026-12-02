/// Sphere struct
#[derive(Clone, Copy)]
pub struct Sphere {
  pub(crate) center_pos: crate::vector3::Vector3,
  pub(crate) radius: f32,
}

impl Sphere {
  /// Sphere constructor
  pub const fn new(center_pos: crate::vector3::Vector3, radius: f32) -> Sphere {
    return Sphere { center_pos, radius };
  }

  /// Draw sphere
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawSphere(self.center_pos, self.radius, color) };
  }
}
