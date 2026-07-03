use crate::{color::Color, prelude::Vector2};

unsafe extern "C" {
  // Basic shapes drawing functions
  pub fn DrawCircleV(center: Vector2<f32>, radius: f32, color: Color);
}
