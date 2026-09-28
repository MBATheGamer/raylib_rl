use crate::{color::Color, prelude::Vector2, rectangle::Rectangle};

#[derive(Clone, Copy)]
pub struct Circle {
  pub center: Vector2,
  pub radius: f32,
}

impl Circle {
  pub fn new(center: Vector2, radius: f32) -> Circle {
    Circle { center, radius }
  }

  pub fn contains(&self, point: Vector2) -> bool {
    unsafe { crate::ffi::CheckCollisionPointCircle(point, self.center, self.radius) }
  }

  pub fn intersects(&self, other: Circle) -> bool {
    unsafe {
      crate::ffi::CheckCollisionCircles(self.center, self.radius, other.center, other.radius)
    }
  }

  pub fn intersects_with_rect(&self, other: Rectangle) -> bool {
    unsafe { crate::ffi::CheckCollisionCircleRec(self.center, self.radius, other) }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawCircleV(self.center, self.radius, color) };
  }

  pub fn draw_sector(&self, start_angle: f32, end_angle: f32, segments: i32, color: Color) {
    unsafe {
      crate::ffi::DrawCircleSector(
        self.center,
        self.radius,
        start_angle,
        end_angle,
        segments,
        color,
      );
    }
  }

  pub fn draw_gradient(&self, inner: Color, outer: Color) {
    unsafe {
      crate::ffi::DrawCircleGradient(
        self.center.x as i32,
        self.center.y as i32,
        self.radius,
        inner,
        outer,
      )
    };
  }

  pub fn draw_border(&self, color: Color) {
    unsafe { crate::ffi::DrawCircleLinesV(self.center, self.radius, color) };
  }

  pub fn draw_sector_border(&self, start_angle: f32, end_angle: f32, segments: i32, color: Color) {
    unsafe {
      crate::ffi::DrawCircleSectorLines(
        self.center,
        self.radius,
        start_angle,
        end_angle,
        segments,
        color,
      );
    }
  }
}
