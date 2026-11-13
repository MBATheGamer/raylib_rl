use std::ffi::CString;

use crate::{color::Color, font::Font, vector2::Vector2};

pub struct Text {
  content: CString,
  pub font_size: i32,
}

impl Text {
  pub fn new(content: &str, font_size: i32) -> Text {
    let content = CString::new(content).expect("[ERROR]: Expecting a valid string");

    Text { content, font_size }
  }

  pub fn set_line_spacing(spacing: i32) {
    unsafe { crate::ffi::SetTextLineSpacing(spacing) }
  }

  pub fn set_content(&mut self, content: &str) {
    self.content = CString::new(content).expect("[ERROR]: Expecting a valid string");
  }

  pub fn measure(&self) -> i32 {
    unsafe { crate::ffi::MeasureText(self.content.as_ptr(), self.font_size) }
  }

  pub fn measure_ex(&self, font: Font, spacing: f32) -> Vector2 {
    unsafe {
      crate::ffi::MeasureTextEx(
        font.raw,
        self.content.as_ptr(),
        self.font_size as f32,
        spacing,
      )
    }
  }

  pub fn draw_fps(pos_x: i32, pos_y: i32) {
    unsafe { crate::ffi::DrawFPS(pos_x, pos_y) };
  }

  pub fn draw(&self, pos_x: i32, pos_y: i32, color: Color) {
    unsafe { crate::ffi::DrawText(self.content.as_ptr(), pos_x, pos_y, self.font_size, color) }
  }

  pub fn draw_ex(&self, font: &Font, position: Vector2, spacing: f32, color: Color) {
    unsafe {
      crate::ffi::DrawTextEx(
        font.raw,
        self.content.as_ptr(),
        position,
        self.font_size as f32,
        spacing,
        color,
      );
    }
  }

  pub fn draw_pro(
    &self,
    font: &Font,
    position: Vector2,
    origin: Vector2,
    rotation: f32,
    spacing: f32,
    color: Color,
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
      );
    }
  }
}
