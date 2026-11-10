use std::ffi::CString;

use crate::{
  font_type::FontType, glyph_info::GlyphInfo, image::Image, rectangle::Rectangle, texture::Texture,
};

#[repr(C)]
#[derive(Clone)]
pub struct Font {
  pub base_size: i32,           // Base size (default chars height)
  pub glyph_count: i32,         // Number of glyph characters
  glyph_padding: i32,           // Padding around the glyph characters
  texture: crate::ffi::Texture, // Texture atlas containing the glyphs
  recs: *mut Rectangle,         // Rectangles in texture for the glyphs
  glyphs: *mut GlyphInfo,       // Glyphs info data
}

impl Default for Font {
  fn default() -> Font {
    unsafe { crate::ffi::GetFontDefault() }
  }
}

impl Font {
  pub fn new(base_size: i32, glyph_count: i32) -> Font {
    Font {
      base_size,
      glyph_count,
      glyph_padding: 0,
      texture: crate::ffi::Texture::default(),
      recs: std::ptr::null_mut(),
      glyphs: std::ptr::null_mut(),
    }
  }

  pub fn load(file_name: &str) -> Font {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::LoadFont(file_name.as_ptr()) }
  }

  pub fn load_ex(
    file_name: &str,
    font_size: i32,
    codepoints: &[i32],
    codepoint_count: i32,
  ) -> Font {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let ptr = if codepoints.is_empty() {
      std::ptr::null()
    } else {
      codepoints.as_ptr()
    };

    unsafe { crate::ffi::LoadFontEx(file_name.as_ptr(), font_size, ptr, codepoint_count) }
  }

  pub fn load_data(
    file_data: &[u8],
    font_size: i32,
    codepoints: &[i32],
    codepoint_count: i32,
    font_type: FontType,
    glyph_count: &mut i32,
  ) -> *mut GlyphInfo {
    let codepoints = if codepoints.is_empty() {
      std::ptr::null()
    } else {
      codepoints.as_ptr()
    };

    unsafe {
      crate::ffi::LoadFontData(
        file_data.as_ptr(),
        file_data.len() as i32,
        font_size,
        codepoints,
        codepoint_count,
        font_type,
        glyph_count,
      )
    }
  }

  pub fn gen_image_atlas(&mut self, padding: i32, pack_method: i32) -> Image {
    let raw = unsafe {
      crate::ffi::GenImageFontAtlas(
        self.glyphs,
        &mut self.recs,
        self.glyph_count,
        self.base_size,
        padding,
        pack_method,
      )
    };

    return Image { raw };
  }

  pub fn texture(&self) -> &crate::ffi::Texture {
    return &self.texture;
  }

  pub fn mut_texture(&mut self) -> &mut crate::ffi::Texture {
    return &mut self.texture;
  }

  pub fn set_texture(&mut self, texture: Texture) {
    self.texture = texture.raw;
  }

  pub fn set_glyphs(&mut self, glyphs: *mut GlyphInfo) {
    self.glyphs = glyphs;
  }
}

impl Drop for Font {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadFont(self.clone()) }
  }
}
