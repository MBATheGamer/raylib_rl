use crate::{color::Color, colors::BLACK, prelude::Vector2};

pub struct Circle<T> {
  pos: Vector2<T>,
  radius: f32,
  color: Color,
}

impl Circle<f32> {
  pub fn new(radius: f32) -> Self {
    Self {
      pos: Vector2::default(),
      radius,
      color: BLACK,
    }
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn pos(&self) -> Vector2<f32> {
    return self.pos;
  }

  pub fn mut_pos(&mut self) -> &mut Vector2<f32> {
    return &mut self.pos;
  }

  pub fn set_position(&mut self, x: f32, y: f32) {
    self.pos.x = x;
    self.pos.y = y;
  }
}

impl Circle<i32> {
  pub fn new(radius: f32) -> Self {
    Self {
      pos: Vector2::default(),
      radius,
      color: BLACK,
    }
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn pos(&self) -> Vector2<i32> {
    return self.pos;
  }

  pub fn mut_pos(&mut self) -> &mut Vector2<i32> {
    return &mut self.pos;
  }

  pub fn set_position(&mut self, x: i32, y: i32) {
    self.pos.x = x;
    self.pos.y = y;
  }
}
