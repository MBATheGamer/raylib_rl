use crate::{color::Color, prelude::Vector2};

pub struct Triangle {
  a: Vector2,
  b: Vector2,
  c: Vector2,
}

impl Triangle {
  pub const fn new(a: Vector2, b: Vector2, c: Vector2) -> Triangle {
    Triangle { a, b, c }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawTriangleGradient(self.a, self.b, self.c, color, color, color) };
  }

  pub fn draw_border(&self, color: Color) {
    unsafe { crate::ffi::DrawTriangleLines(self.a, self.b, self.c, color) };
  }
}
