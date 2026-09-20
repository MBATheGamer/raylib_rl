use std::ffi::CString;

use crate::{glyph_info::GlyphInfo, rectangle::Rectangle, texture::Texture};

#[repr(C)]
#[derive(Clone)]
pub struct Font {
  base_size: i32,         // Base size (default chars height)
  glyph_count: i32,       // Number of glyph characters
  glyph_padding: i32,     // Padding around the glyph characters
  texture: Texture,       // Texture atlas containing the glyphs
  recs: *mut Rectangle,   // Rectangles in texture for the glyphs
  glyphs: *mut GlyphInfo, // Glyphs info data
}

impl Default for Font {
  fn default() -> Self {
    return unsafe { crate::ffi::GetFontDefault() };
  }
}

impl Font {
  pub fn load(file_name: &str) -> Font {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::LoadFont(file_name.as_ptr()) };
  }
}

impl Drop for Font {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadFont(self.clone()) }
  }
}
