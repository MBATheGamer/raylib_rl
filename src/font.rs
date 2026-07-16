use crate::{glyph_info::GlyphInfo, rectangle_raw::RectangleRaw, texture_raw::TextureRaw};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Font {
  base_size: i32,          // Base size (default chars height)
  glyph_count: i32,        // Number of glyph characters
  glyph_padding: i32,      // Padding around the glyph characters
  texture: TextureRaw,     // Texture atlas containing the glyphs
  recs: *mut RectangleRaw, // Rectangles in texture for the glyphs
  glyphs: *mut GlyphInfo,  // Glyphs info data
}

impl Default for Font {
  fn default() -> Self {
    return unsafe { crate::ffi::GetFontDefault() };
  }
}
