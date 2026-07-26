use crate::{color::Color, prelude::Vector2};

pub struct Circle {
  pub center: Vector2,
  pub radius: f32,
}

impl Circle {
  pub fn new(center: Vector2, radius: f32) -> Self {
    Self { center, radius }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawCircleV(self.center, self.radius, color) };
  }
}
