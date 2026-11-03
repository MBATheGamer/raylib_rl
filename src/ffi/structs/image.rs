#[repr(C)]
#[derive(Copy)]
pub struct Image {
  pub data: *mut std::ffi::c_void,
  pub width: i32,
  pub height: i32,
  pub mipmaps: i32,
  pub format: crate::pixel_format::PixelFormat,
}

impl Clone for Image {
  fn clone(&self) -> Self {
    return unsafe { crate::ffi::ImageCopy(*self) };
  }
}
