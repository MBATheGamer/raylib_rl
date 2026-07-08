use crate::{color::Color, prelude::Rectangle, rectangle_raw::RectangleRaw};

pub struct RectangleRounded {
  rectangle: RectangleRaw,
  roundness: f32,
  segments: i32,
  color: Color,
}
