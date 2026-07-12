use crate::{color::Color, colors::BLACK, vector2::Vector2};

pub struct Ring {
  center: Vector2<f32>,
  inner_radius: f32,
  outer_radius: f32,
  start_angle: f32,
  end_angle: f32,
  segments: i32,
  color: Color,
}

impl Ring {
  pub fn new(
    center: Vector2<f32>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
  ) -> Self {
    return Self {
      center,
      inner_radius,
      outer_radius,
      start_angle,
      end_angle,
      segments,
      color: BLACK,
    };
  }

  pub fn with_all(
    center: Vector2<f32>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: Color,
  ) -> Self {
    return Self {
      center,
      inner_radius,
      outer_radius,
      start_angle,
      end_angle,
      segments,
      color,
    };
  }

  pub fn draw(&self) {
    unsafe {
      crate::ffi::DrawRing(
        self.center,
        self.inner_radius,
        self.outer_radius,
        self.start_angle,
        self.end_angle,
        self.segments,
        self.color,
      );
    }
  }
}
