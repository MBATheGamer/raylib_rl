pub struct Text {
  content: std::ffi::CString,
  pub font_size: i32,
}

impl Text {
  pub fn new(content: &str, font_size: i32) -> Text {
    let content = std::ffi::CString::new(content).expect("[ERROR]: Expecting a valid string");

    return Text { content, font_size };
  }

  pub fn set_line_spacing(spacing: i32) {
    unsafe { crate::ffi::SetTextLineSpacing(spacing) };
  }

  pub fn set_content(&mut self, content: &str) {
    self.content = std::ffi::CString::new(content).expect("[ERROR]: Expecting a valid string");
  }

  pub fn measure(&self) -> i32 {
    return unsafe { crate::ffi::MeasureText(self.content.as_ptr(), self.font_size) };
  }

  pub fn measure_ex(&self, font: &crate::font::Font, spacing: f32) -> crate::vector2::Vector2 {
    return unsafe {
      crate::ffi::MeasureTextEx(
        font.raw,
        self.content.as_ptr(),
        self.font_size as f32,
        spacing,
      )
    };
  }

  pub fn draw_fps(pos_x: i32, pos_y: i32) {
    unsafe { crate::ffi::DrawFPS(pos_x, pos_y) };
  }

  pub fn draw(&self, pos_x: i32, pos_y: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawText(self.content.as_ptr(), pos_x, pos_y, self.font_size, color) };
  }

  /// Draw text (using default font) within an image (destination)
  pub fn draw_to_image(
    &self,
    dest: &mut crate::image::Image,
    position: crate::vector2::Vector2,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawTextEx(
        &mut dest.raw,
        crate::ffi::GetFontDefault(),
        self.content.as_ptr(),
        position,
        self.font_size as f32,
        1.0,
        color,
      )
    };
  }

  pub fn draw_ex(
    &self,
    font: &crate::font::Font,
    position: crate::vector2::Vector2,
    spacing: f32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawTextEx(
        font.raw,
        self.content.as_ptr(),
        position,
        self.font_size as f32,
        spacing,
        color,
      )
    };
  }

  /// Draw text (custom sprite font) within an image (destination)
  pub fn draw_to_image_ex(
    &self,
    dest: &mut crate::image::Image,
    font: &crate::font::Font,
    position: crate::vector2::Vector2,
    spacing: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawTextEx(
        &mut dest.raw,
        font.raw,
        self.content.as_ptr(),
        position,
        self.font_size as f32,
        spacing,
        tint,
      )
    };
  }

  pub fn draw_pro(
    &self,
    font: &crate::font::Font,
    position: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: f32,
    spacing: f32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawTextPro(
        font.raw,
        self.content.as_ptr(),
        position,
        origin,
        rotation,
        self.font_size as f32,
        spacing,
        color,
      )
    };
  }

  /// Draw text using and: Font pro parameters (rotation)
  pub fn draw_to_image_pro(
    &self,
    dest: &mut crate::image::Image,
    font: &crate::font::Font,
    position: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: f32,
    spacing: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawTextPro(
        &mut dest.raw,
        font.raw,
        self.content.as_ptr(),
        position,
        origin,
        rotation,
        self.font_size as f32,
        spacing,
        tint,
      )
    };
  }
}
