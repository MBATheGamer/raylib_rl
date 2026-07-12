use crate::{color::Color, vector2::Vector2};

pub struct Ring {
  center: Vector2<f32>,
  inner_radius: f32,
  outer_radius: f32,
  start_angle: f32,
  end_angle: f32,
  segment: i32,
  color: Color,
}
