use crate::{color::Color, prelude::Rectangle, rectangle_raw::RectangleRaw};

pub struct RectangleRounded {
  rectangle: RectangleRaw,
  roundness: f32,
  segments: i32,
  color: Color,
}

impl RectangleRounded {
  pub fn new(rectangle: Rectangle, roundness: f32, segments: i32) -> Self {
    let (rectangle, color) = (
      RectangleRaw::new(rectangle.x, rectangle.y, rectangle.width, rectangle.height),
      rectangle.color,
    );
    return Self {
      rectangle,
      roundness,
      segments,
      color,
    };
  }

  pub fn with_all(rectangle: Rectangle, roundness: f32, segments: i32, color: Color) -> Self {
    let rectangle = RectangleRaw::new(rectangle.x, rectangle.y, rectangle.width, rectangle.height);
    return Self {
      rectangle,
      roundness,
      segments,
      color,
    };
  }

  pub fn draw(&self) {
    unsafe {
      crate::ffi::DrawRectangleRounded(self.rectangle, self.roundness, self.segments, self.color)
    };
  }
}
