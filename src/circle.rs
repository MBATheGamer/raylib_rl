use crate::{color::Color, colors::BLACK};

pub struct Circle {
  x: i32,
  y: i32,
  radius: f32,
  color: Color,
}

impl Circle {
  pub fn new(radius: f32) -> Self {
    Self {
      x: 0,
      y: 0,
      radius,
      color: BLACK,
    }
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }
}
