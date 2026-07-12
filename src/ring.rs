use crate::{color::Color, colors::BLACK, vector2::Vector2};

pub struct Ring {
  center: Vector2<f32>,
  inner_radius: f32,
  outer_radius: f32,
  start_angle: f32,
  end_angle: f32,
  segment: i32,
  color: Color,
}

impl Ring {
  pub fn new(
    center: Vector2<f32>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segment: i32,
  ) -> Self {
    return Self {
      center,
      inner_radius,
      outer_radius,
      start_angle,
      end_angle,
      segment,
      color: BLACK,
    };
  }

  pub fn with_all(
    center: Vector2<f32>,
    inner_radius: f32,
    outer_radius: f32,
    start_angle: f32,
    end_angle: f32,
    segment: i32,
    color: Color,
  ) -> Self {
    return Self {
      center,
      inner_radius,
      outer_radius,
      start_angle,
      end_angle,
      segment,
      color,
    };
  }
}
