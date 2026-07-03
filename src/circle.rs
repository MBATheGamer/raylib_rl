use crate::{color::Color, colors::BLACK};

pub struct Circle<T> {
  x: T,
  y: T,
  radius: f32,
  color: Color,
}

impl Circle<f32> {
  pub fn new(radius: f32) -> Self {
    Self {
      x: 0.0,
      y: 0.0,
      radius,
      color: BLACK,
    }
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn set_position(&mut self, x: f32, y: f32) {
    self.x = x;
    self.y = y;
  }
}

impl Circle<i32> {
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

  pub fn set_position(&mut self, x: i32, y: i32) {
    self.x = x;
    self.y = y;
  }
}
