use std::ops::{Deref, DerefMut};

use crate::{color::Color, colors::BLACK, prelude::Vector2, rectangle_raw::RectangleRaw};

pub struct Rectangle {
  rectangle: RectangleRaw,
  pub color: Color,
}

impl Deref for Rectangle {
  type Target = RectangleRaw;

  fn deref(&self) -> &RectangleRaw {
    return &self.rectangle;
  }
}

impl DerefMut for Rectangle {
  fn deref_mut(&mut self) -> &mut RectangleRaw {
    return &mut self.rectangle;
  }
}

impl Rectangle {
  pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
    return Self {
      rectangle: RectangleRaw::new(x, y, width, height),
      color: BLACK,
    };
  }

  pub const fn with_all(x: f32, y: f32, width: f32, height: f32, color: Color) -> Self {
    return Self {
      rectangle: RectangleRaw::new(x, y, width, height),
      color,
    };
  }

  pub fn contains(&self, point: Vector2<f32>) -> bool {
    return unsafe { crate::ffi::CheckCollisionPointRec(point, self.rectangle) };
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn draw(&self) {
    unsafe {
      crate::ffi::DrawRectangle(
        self.rectangle.x as i32,
        self.rectangle.y as i32,
        self.rectangle.width as i32,
        self.rectangle.height as i32,
        self.color,
      );
    };
  }

  pub fn draw_lines(&self) {
    unsafe {
      crate::ffi::DrawRectangleLines(
        self.rectangle.x as i32,
        self.rectangle.y as i32,
        self.rectangle.width as i32,
        self.rectangle.height as i32,
        self.color,
      );
    };
  }
}
