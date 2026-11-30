#[repr(C)]
#[derive(Clone, Copy)]
/// Font, font texture and GlyphInfo array data
pub struct Font {
  /// Base size (default chars height)
  pub(crate) base_size: i32,

  /// Number of glyph characters
  pub(crate) glyph_count: i32,

  /// Padding around the glyph characters
  pub(crate) glyph_padding: i32,

  /// Texture atlas containing the glyphs
  pub(crate) texture: crate::ffi::Texture,

  /// Rectangles in texture for the glyphs
  pub(crate) recs: *mut crate::prelude::Rectangle,

  /// Glyphs info data
  pub(crate) glyphs: *mut crate::glyph_info::GlyphInfo,
}

impl Font {
  /// Check if font is valid (font data loaded, WARNING: GPU texture not checked)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsFontValid(*self) };
  }

  /// Generate image font atlas using chars info
  pub fn gen_image_atlas(&mut self, padding: i32, pack_method: i32) -> crate::prelude::Image {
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

    return crate::prelude::Image { raw };
  }

  pub fn base_size(&self) -> i32 {
    return self.base_size;
  }

  pub fn glyph_count(&self) -> i32 {
    return self.glyph_count;
  }

  pub fn texture(&self) -> &crate::ffi::Texture {
    return &self.texture;
  }

  pub fn mut_texture(&mut self) -> &mut crate::ffi::Texture {
    return &mut self.texture;
  }

  pub fn set_texture(&mut self, texture: crate::prelude::Texture) {
    self.texture = texture.raw;
  }

  pub fn set_glyphs(&mut self, glyphs: *mut crate::glyph_info::GlyphInfo) {
    self.glyphs = glyphs;
  }

  /// Measure string size for an existing array of codepoints for Font
  pub fn measure_codepoints(
    &self,
    codepoints: &[i32],
    length: i32,
    font_size: f32,
    spacing: f32,
  ) -> crate::vector2::Vector2 {
    return unsafe {
      crate::ffi::MesureTextCodepoints(*self, codepoints.as_ptr(), length, font_size, spacing)
    };
  }

  /// Get glyph index position in font for a codepoint (unicode character), fallback to '?' if not found
  pub fn glyph_index(&self, codepoint: i32) -> i32 {
    return unsafe { crate::ffi::GetGlyphIndex(*self, codepoint) };
  }

  /// Get glyph font info data for a codepoint (unicode character), fallback to '?' if not found
  pub fn glyph_info(&self, codepoint: i32) -> crate::glyph_info::GlyphInfo {
    return unsafe { crate::ffi::GetGlyphInfo(*self, codepoint) };
  }

  /// Get glyph rectangle in font atlas for a codepoint (unicode character), fallback to '?' if not found
  pub fn glyph_atlas_rec(&self, codepoint: i32) -> crate::rectangle::Rectangle {
    return unsafe { crate::ffi::GetGlyphAtlasRec(*self, codepoint) };
  }

  /// Draw one character (codepoint)
  pub fn draw_codepoint(
    &self,
    codepoint: i32,
    position: crate::vector2::Vector2,
    font_size: f32,
    tint: crate::color::Color,
  ) {
    unsafe { crate::ffi::DrawTextCodepoint(*self, codepoint, position, font_size, tint) };
  }

  /// Draw multiple characters (codepoint)
  pub fn draw_codepoints(
    &self,
    codepoints: &[i32],
    codepoint_count: i32,
    position: crate::vector2::Vector2,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawTextCodepoints(
        *self,
        codepoints.as_ptr(),
        codepoint_count,
        position,
        font_size,
        spacing,
        tint,
      )
    };
  }
}
