use crate::{color::Color, vector2::Vector2};

pub struct Poly {
  center: Vector2,
  sides: i32,
  radius: f32,
  rotation: f32,
}

impl Poly {
  pub fn new(center: Vector2, sides: i32, radius: f32, rotation: f32) -> Self {
    Self {
      center,
      sides,
      radius,
      rotation,
    }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawPoly(self.center, self.sides, self.radius, self.rotation, color) }
  }

  pub fn draw_border(&self, color: Color) {
    unsafe { crate::ffi::DrawPolyLines(self.center, self.sides, self.radius, self.rotation, color) }
  }

  pub fn draw_border_ex(&self, line_thick: f32, color: Color) {
    unsafe {
      crate::ffi::DrawPolyLinesEx(
        self.center,
        self.sides,
        self.radius,
        self.rotation,
        line_thick,
        color,
      )
    }
  }
}
