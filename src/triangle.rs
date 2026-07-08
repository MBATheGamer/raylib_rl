use crate::{color::Color, colors::BLACK, prelude::Vector2};

pub struct Triangle {
  a: Vector2<f32>,
  b: Vector2<f32>,
  c: Vector2<f32>,
  color: Color,
}

impl Triangle {
  pub const fn new(a: Vector2<f32>, b: Vector2<f32>, c: Vector2<f32>) -> Self {
    return Self {
      a,
      b,
      c,
      color: BLACK,
    };
  }

  pub const fn with_all(a: Vector2<f32>, b: Vector2<f32>, c: Vector2<f32>, color: Color) -> Self {
    return Self { a, b, c, color };
  }

  pub fn draw(&self) {
    unsafe { crate::ffi::DrawTriangle(self.a, self.b, self.c, self.color) };
  }
}
