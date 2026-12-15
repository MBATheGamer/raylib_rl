/// Pixel struct
#[derive(Clone, Copy)]
pub struct Pixel {
  position: crate::vector2::Vector2,
}

impl Pixel {
  /// Pixel constructor
  pub fn new(x: f32, y: f32) -> Pixel {
    return Pixel {
      position: crate::vector2::Vector2::new(x, y),
    };
  }

  /// Draw a pixel using geometry [Can be slow, use with care]
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawPixelV(self.position, color) };
  }

  /// Draw pixel within an image
  pub fn draw_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    unsafe {
      crate::ffi::ImageDrawPixel(
        &mut dest.raw,
        self.position.x as i32,
        self.position.y as i32,
        color,
      )
    };
  }
}
