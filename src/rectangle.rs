use crate::{color::Color, prelude::Vector2};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rectangle {
  pub x: f32,
  pub y: f32,
  pub width: f32,
  pub height: f32,
}

impl Rectangle {
  pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
    return Self {
      x,
      y,
      width,
      height,
    };
  }

  pub fn contains(&self, point: Vector2<f32>) -> bool {
    return unsafe { crate::ffi::CheckCollisionPointRec(point, *self) };
  }

  pub fn draw(&self, color: Color) {
    unsafe {
      crate::ffi::DrawRectangle(
        self.x as i32,
        self.y as i32,
        self.width as i32,
        self.height as i32,
        color,
      );
    };
  }
}
