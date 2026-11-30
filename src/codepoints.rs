/// Codepoints struct
pub struct Codepoints(Vec<char>);

impl Codepoints {
  /// Draw one character (codepoint)
  pub fn draw_codepoint(
    &self,
    font: &crate::font::Font,
    index: usize,
    position: crate::vector2::Vector2,
    font_size: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawTextCodepoint(font.raw, self.0[index] as i32, position, font_size, tint)
    };
  }

  /// Draw multiple characters (codepoint)
  pub fn draw_codepoints(
    codepoints: Codepoints,
    font: &crate::font::Font,
    codepoint_count: i32,
    position: crate::vector2::Vector2,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawTextCodepoints(
        font.raw,
        codepoints.0.as_ptr() as *const i32,
        codepoint_count,
        position,
        font_size,
        spacing,
        tint,
      )
    };
  }

  /// Measure string size for an existing array of codepoints for Font
  pub fn measure(
    &self,
    font: &crate::font::Font,
    length: i32,
    font_size: f32,
    spacing: f32,
  ) -> crate::vector2::Vector2 {
    return unsafe {
      crate::ffi::MesureTextCodepoints(
        font.raw,
        self.0.as_ptr() as *const i32,
        length,
        font_size,
        spacing,
      )
    };
  }
}
