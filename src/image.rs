use std::ffi::c_void;

use crate::pixel_format::PixelFormat;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Image {
  data: *mut c_void,   // Image raw data
  width: i32,          // Image base width
  height: i32,         // Image base height
  mipmaps: i32,        // Mipmap levels, 1 by default
  format: PixelFormat, // Data format (PixelFormat type)
}
