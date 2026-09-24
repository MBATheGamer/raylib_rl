use std::ffi::c_void;

use crate::{color::Color, pixel_format::PixelFormat};

#[repr(C)]
#[derive(Clone)]
pub struct Image {
  data: *mut c_void,
  width: i32,
  height: i32,
  mipmaps: i32,
  format: PixelFormat,
}

impl Image {
  pub fn gen_color(width: i32, height: i32, color: Color) -> Image {
    return unsafe { super::ffi::GenImageColor(width, height, color) };
  }

  pub fn is_valid(&self) -> bool {
    unsafe { crate::ffi::IsImageValid(self.clone()) }
  }

  pub fn data(&self) -> *const c_void {
    return self.data;
  }

  pub fn draw_pixel(&mut self, pos_x: i32, pos_y: i32, color: Color) {
    unsafe { crate::ffi::ImageDrawPixel(self, pos_x, pos_y, color) };
  }
}

impl Drop for Image {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadImage(self.clone()) }
  }
}
