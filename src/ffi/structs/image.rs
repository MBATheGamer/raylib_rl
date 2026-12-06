#[repr(C)]
#[derive(Clone, Copy)]
/// Image, pixel data stored in CPU memory (RAM)
pub struct Image {
  /// Image raw data
  pub(crate) data: *mut std::ffi::c_void,

  /// Image base width
  pub(crate) width: std::ffi::c_int,

  /// Image base height
  pub(crate) height: std::ffi::c_int,

  /// Mipmap levels, 1 by default
  pub(crate) mipmaps: std::ffi::c_int,

  /// Data format (PixelFormat type)
  pub(crate) format: crate::pixel_format::PixelFormat,
}

impl Image {
  pub fn data(&self, count: usize) -> *const std::ffi::c_void {
    return unsafe { self.data.add(count) };
  }

  pub fn width(&self) -> i32 {
    return self.width;
  }

  pub fn height(&self) -> i32 {
    return self.height;
  }

  /// Get Color from a source pixel pointer of certain format
  pub fn pixel_color(&self, index: usize) -> crate::color::Color {
    return unsafe { crate::ffi::GetPixelColor(self.data.add(index), self.format) };
  }

  /// Set color formatted into destination pixel pointer
  pub fn set_pixel_color(&self, index: usize, color: crate::color::Color) {
    unsafe { crate::ffi::SetPixelColor(self.data.add(index), color, self.format) };
  }

  /// Get pixel data size in bytes for certain format
  pub fn pixel_data_size(&self) -> i32 {
    return unsafe { crate::ffi::GetPixelDataSize(self.width, self.height, self.format) };
  }
}
