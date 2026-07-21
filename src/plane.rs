use crate::{color::Color, vector2::Vector2, vector3::Vector3};

pub struct Plane {
  center_pos: Vector3,
  size: Vector2,
}

impl Plane {
  pub const fn new(center_pos: Vector3, size: Vector2) -> Self {
    return Self { center_pos, size };
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawPlane(self.center_pos, self.size, color) };
  }
}
