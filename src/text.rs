use std::ffi::CString;

use crate::{color::Color, colors::BLACK};

pub struct Text {
  content: CString,
  pub x: i32,
  pub y: i32,
  pub font_size: i32,
  pub color: Color,
}

impl Text {
  pub fn new(content: &str) -> Self {
    let content = CString::new(content).expect("[ERROR]: Expecting a valid string");

    return Self {
      content: content,
      x: 0,
      y: 0,
      font_size: 10,
      color: BLACK,
    };
  }

  pub fn with_all(content: &str, pos_x: i32, pos_y: i32, font_size: i32, color: Color) -> Self {
    let content = CString::new(content).expect("[ERROR]: Expecting a valid string");

    return Self {
      content,
      x: pos_x,
      y: pos_y,
      font_size,
      color,
    };
  }

  pub fn set_content(&mut self, content: &str) {
    self.content = CString::new(content).expect("[ERROR]: Expecting a valid string");
  }

  pub fn set_position(&mut self, x: i32, y: i32) {
    self.x = x;
    self.y = y;
  }

  pub fn set_font_size(&mut self, font_size: i32) {
    self.font_size = font_size;
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn draw(&self) {
    unsafe {
      crate::ffi::DrawText(
        self.content.as_ptr(),
        self.x,
        self.y,
        self.font_size,
        self.color,
      )
    }
  }
}
