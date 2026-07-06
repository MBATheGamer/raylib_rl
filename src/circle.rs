use crate::{color::Color, colors::BLACK, prelude::Vector2};

pub struct Circle {
  center: Vector2<f32>,
  radius: f32,
  color: Color,
}

impl Circle {
  pub fn new(radius: f32) -> Self {
    Self {
      center: Vector2::default(),
      radius,
      color: BLACK,
    }
  }

  pub fn with_all(center: Vector2<f32>, radius: f32, color: Color) -> Self {
    return Self {
      center,
      radius,
      color,
    };
  }

  pub fn center(&self) -> Vector2<f32> {
    return self.center;
  }

  pub fn mut_center(&mut self) -> &mut Vector2<f32> {
    return &mut self.center;
  }

  pub fn set_center(&mut self, x: f32, y: f32) {
    self.center.x = x;
    self.center.y = y;
  }

  pub fn set_center_v(&mut self, center: Vector2<f32>) {
    self.center = center;
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn draw(&self) {
    unsafe { crate::ffi::DrawCircleV(self.center, self.radius, self.color) };
  }
}
