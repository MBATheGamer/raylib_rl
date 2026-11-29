use crate::{color::Color, vector2::Vector2};

#[derive(Clone, Copy)]
pub struct Pixel {
  position: Vector2,
}

impl Pixel {
  /// Pixel constructor
  pub fn new(x: f32, y: f32) -> Pixel {
    return Pixel {
      position: Vector2::new(x, y),
    };
  }

  /// Draw a pixel using geometry [Can be slow, use with care]
  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawPixelV(self.position, color) };
  }
}
