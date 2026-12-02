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
    unsafe { crate::ffi::DrawSphereEx(self.center_pos, self.radius, 16, 16, color) };
  }

  /// Draw sphere with defined rings and slices
  pub fn draw_ex(&self, rings: i32, slices: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawSphereEx(self.center_pos, self.radius, rings, slices, color) };
  }

  /// Draw sphere wires
  pub fn draw_wires(&self, rings: i32, slices: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawSphereWires(self.center_pos, self.radius, rings, slices, color) };
  }
}
