use crate::color::Color;

#[derive(Clone, Copy)]
pub struct Pixel {
  x: i32,
  y: i32,
}

impl Pixel {
  pub fn new(x: i32, y: i32) -> Pixel {
    Pixel { x, y }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawPixel(self.x, self.y, color) }
  }
}
