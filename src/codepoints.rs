/// Codepoints struct
pub struct Codepoints(Vec<char>);

impl Codepoints {
  pub fn to_str(&self) -> String {
    return self.0.iter().collect();
  }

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
    self,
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
        self.0.as_ptr() as *const i32,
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
    font_size: f32,
    spacing: f32,
  ) -> crate::vector2::Vector2 {
    return unsafe {
      crate::ffi::MeasureTextCodepoints(
        font.raw,
        self.0.as_ptr() as *const i32,
        self.0.len() as i32,
        font_size,
        spacing,
      )
    };
  }
}

impl std::str::FromStr for Codepoints {
  type Err = std::str::Utf8Error;

  /// Get codepoints from string
  fn from_str(s: &str) -> Result<Codepoints, std::str::Utf8Error> {
    return Ok(Codepoints(s.chars().collect()));
  }
}
