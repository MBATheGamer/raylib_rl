use std::ffi::CString;

use crate::{color::Color, colors::BLACK};

pub struct Text {
  content: CString,
  position_x: i32,
  position_y: i32,
  font_size: i32,
  color: Color,
}

impl Text {
  pub fn new(content: &str) -> Self {
    let content = CString::new(content).expect("[ERROR]: Expecting a valid string");

    return Self {
      content: content,
      position_x: 0,
      position_y: 0,
      font_size: 10,
      color: BLACK,
    };
  }

  pub fn set_position(&mut self, x: i32, y: i32) {
    self.position_x = x;
    self.position_y = y;
  }

  pub fn set_font_size(&mut self, font_size: i32) {
    self.font_size = font_size;
  }

  pub fn set_color(&mut self, color: Color) {
    self.color = color;
  }

  pub fn draw(&self) {
    unsafe {
      crate::ffi::text::DrawText(
        self.content.as_ptr(),
        self.position_x,
        self.position_y,
        self.font_size,
        self.color,
      )
    }
  }
}
