#[derive(Clone)]
/// Font, font texture and GlyphInfo array data
pub struct Font {
  pub(crate) raw: crate::ffi::Font,
}

impl Default for Font {
  /// Get the default Font
  fn default() -> Font {
    let raw = unsafe { crate::ffi::GetFontDefault() };

    return Font { raw };
  }
}

impl Font {
  /// Font constructor
  pub fn new(base_size: i32, glyph_count: i32) -> Font {
    return Font {
      raw: crate::ffi::Font {
        base_size,
        glyph_count,
        glyph_padding: 0,
        texture: crate::ffi::Texture::default(),
        recs: std::ptr::null_mut(),
        glyphs: std::ptr::null_mut(),
      },
    };
  }

  /// Load font from file into GPU memory (VRAM)
  pub fn load(file_name: &str) -> Font {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let raw = unsafe { crate::ffi::LoadFont(file_name.as_ptr()) };

    return Font { raw };
  }

  /// Load font from file with defined codepoints and generation size, use empty array for codepoints and 0 for codepoint_count to load the default character set, font size is provided in pixels height
  /// Note: codepoints.len() and codepoint_count are not the same
  pub fn load_ex(
    file_name: &str,
    font_size: i32,
    codepoints: &[i32],
    codepoint_count: i32,
  ) -> Font {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");

    let ptr = if codepoints.is_empty() {
      std::ptr::null()
    } else {
      codepoints.as_ptr()
    };

    let raw =
      unsafe { crate::ffi::LoadFontEx(file_name.as_ptr(), font_size, ptr, codepoint_count) };

    return Font { raw };
  }

  /// Load font from memory buffer, fileType refers to extension: i.e. '.ttf'
  pub fn load_from_memory(
    file_type: &str,
    file_data: &[u8],
    font_size: i32,
    codepoints: &[i32],
    codepoint_count: i32,
  ) -> Font {
    let file_type = std::ffi::CString::new(file_type).expect("[ERROR] Expecting a valid string");

    let codepoints = if codepoints.is_empty() {
      std::ptr::null()
    } else {
      codepoints.as_ptr()
    };

    let raw = unsafe {
      crate::ffi::LoadFontFromMemory(
        file_type.as_ptr(),
        file_data.as_ptr(),
        file_data.len() as i32,
        font_size,
        codepoints,
        codepoint_count,
      )
    };

    return Font { raw };
  }

  /// Load font data for further use
  pub fn load_data(
    file_data: &[u8],
    font_size: i32,
    codepoints: &[i32],
    codepoint_count: i32,
    font_type: crate::font_type::FontType,
    glyph_count: &mut i32,
  ) -> *mut crate::glyph_info::GlyphInfo {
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
}

impl Drop for Font {
  /// Unload font from GPU memory (VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadFont(self.raw) }
  }
}

impl std::ops::Deref for Font {
  type Target = crate::ffi::Font;

  fn deref(&self) -> &crate::ffi::Font {
    return &self.raw;
  }
}

impl std::ops::DerefMut for Font {
  fn deref_mut(&mut self) -> &mut crate::ffi::Font {
    return &mut self.raw;
  }
}
