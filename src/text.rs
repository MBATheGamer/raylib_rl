use std::ffi::CString;

use crate::{color::Color, colors::BLACK, font::Font, vector2::Vector2};

pub struct Text {
  content: CString,
  pub position: Vector2,
  pub font_size: i32,
  pub color: Color,
}

impl Text {
  pub fn new(content: &str) -> Self {
    let content = CString::new(content).expect("[ERROR]: Expecting a valid string");

    return Self {
      content: content,
      position: Vector2::zero(),
      font_size: 10,
      color: BLACK,
    };
  }

  pub fn with_all(content: &str, position: Vector2, font_size: i32, color: Color) -> Self {
    let content = CString::new(content).expect("[ERROR]: Expecting a valid string");

    return Self {
      content,
      position,
      font_size,
      color,
    };
  }

  pub fn set_content(&mut self, content: &str) {
    self.content = CString::new(content).expect("[ERROR]: Expecting a valid string");
  }

  pub fn draw(&self) {
    unsafe {
      crate::ffi::DrawText(
        self.content.as_ptr(),
        self.position.x as i32,
        self.position.y as i32,
        self.font_size,
        self.color,
      )
    }
  }

  pub fn draw_ex(&self, font: &Font, spacing: f32) {
    unsafe {
      crate::ffi::DrawTextEx(
        *font,
        self.content.as_ptr(),
        self.position,
        self.font_size as f32,
        spacing,
        self.color,
      );
    }
  }

  pub fn draw_pro(&self, font: &Font, origin: Vector2, rotation: f32, spacing: f32) {
    unsafe {
      crate::ffi::DrawTextPro(
        *font,
        self.content.as_ptr(),
        self.position,
        origin,
        rotation,
        self.font_size as f32,
        spacing,
        self.color,
      );
    }
  }
}
