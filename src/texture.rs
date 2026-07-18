use std::ffi::CString;

use crate::color::Color;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Texture {
  id: u32,
  width: i32,
  height: i32,
  mipmaps: i32,
  format: i32,
}

impl Texture {
  pub fn load(file_name: &str) -> Self {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    return unsafe { crate::ffi::LoadTexture(file_name.as_ptr()) };
  }

  pub fn draw(&self, x: i32, y: i32, tint: Color) {
    unsafe { crate::ffi::DrawTexture(*self, x, y, tint) };
  }
}
