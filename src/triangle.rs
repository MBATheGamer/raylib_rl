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
}
