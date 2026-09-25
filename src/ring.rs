use crate::{color::Color, vector2::Vector2};

pub struct Ring {
  center: Vector2,
  inner_radius: f32,
  outer_radius: f32,
}

impl Ring {
  pub fn new(center: Vector2, inner_radius: f32, outer_radius: f32) -> Self {
    return Self {
      center,
      inner_radius,
      outer_radius,
    };
  }

  pub fn draw(&self, start_angle: f32, end_angle: f32, segments: i32, color: Color) {
    unsafe {
      crate::ffi::DrawRing(
        self.center,
        self.inner_radius,
        self.outer_radius,
        start_angle,
        end_angle,
        segments,
        color,
      );
    }
  }

  pub fn draw_border(&self, start_angle: f32, end_angle: f32, segments: i32, color: Color) {
    unsafe {
      crate::ffi::DrawRingLines(
        self.center,
        self.inner_radius,
        self.outer_radius,
        start_angle,
        end_angle,
        segments,
        color,
      )
    }
  }
}
