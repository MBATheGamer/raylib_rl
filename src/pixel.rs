use crate::{color::Color, vector2::Vector2};

#[derive(Clone, Copy)]
pub struct Pixel {
  position: Vector2,
}

impl Pixel {
  pub fn new(x: f32, y: f32) -> Pixel {
    Pixel {
      position: Vector2::new(x, y),
    }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawPixelV(self.position, color) }
  }
}
