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
}
