unsafe extern "C" {
  // Font loading/unloading functions
  pub fn GetFontDefault() -> super::Font;
  pub fn LoadFont(file_name: *const std::ffi::c_char) -> super::Font;
  pub fn LoadFontEx(
    file_name: *const std::ffi::c_char,
    font_size: std::ffi::c_int,
    codepoints: *const std::ffi::c_int,
    codepoint_count: std::ffi::c_int,
  ) -> super::Font;
  pub fn LoadFontFromImage(
    image: super::Image,
    key: crate::color::Color,
    first_char: std::ffi::c_int,
  ) -> super::Font;
  pub fn LoadFontFromMemory(
    file_type: *const std::ffi::c_char,
    file_data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
    font_size: std::ffi::c_int,
    codepoints: *const std::ffi::c_int,
    codepoint_count: std::ffi::c_int,
  ) -> super::Font;
  pub fn IsFontValid(font: super::Font) -> bool;
  pub fn LoadFontData(
    file_data: *const std::ffi::c_uchar,
    data_size: std::ffi::c_int,
    font_size: std::ffi::c_int,
    codepoints: *const std::ffi::c_int,
    codepoint_count: std::ffi::c_int,
    font_type: crate::font_type::FontType,
    glyph_count: *mut std::ffi::c_int,
  ) -> *mut crate::glyph_info::GlyphInfo;
  pub fn GenImageFontAtlas(
    glyphs: *const crate::glyph_info::GlyphInfo,
    glyph_recs: *mut *mut crate::rectangle::Rectangle,
    glyph_count: std::ffi::c_int,
    font_size: std::ffi::c_int,
    padding: std::ffi::c_int,
    pack_method: std::ffi::c_int,
  ) -> super::Image;
  // pub fn UnloadFontData(glyphs: *mut GlyphInfo, glyph_count: i32);
  pub fn UnloadFont(font: super::Font);
  // pub fn ExportFontAsCode(font: Font, file_name: *const i8) -> bool;

  // Text drawing functions
  pub fn DrawFPS(pos_x: std::ffi::c_int, pos_y: std::ffi::c_int);
  pub fn DrawText(
    text: *const std::ffi::c_char,
    pos_x: std::ffi::c_int,
    pos_y: std::ffi::c_int,
    font_size: std::ffi::c_int,
    color: crate::color::Color,
  );
  pub fn DrawTextEx(
    font: super::Font,
    text: *const std::ffi::c_char,
    position: crate::vector2::Vector2,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn DrawTextPro(
    font: super::Font,
    text: *const std::ffi::c_char,
    position: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: std::ffi::c_float,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn DrawTextCodepoint(
    font: super::Font,
    codepoint: std::ffi::c_int,
    position: crate::vector2::Vector2,
    font_size: std::ffi::c_float,
    tint: crate::color::Color,
  );
  pub fn DrawTextCodepoints(
    font: super::Font,
    codepoints: *const std::ffi::c_int,
    codepoint_count: std::ffi::c_int,
    position: crate::vector2::Vector2,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
    tint: crate::color::Color,
  );

  // Text font info functions
  pub fn SetTextLineSpacing(spacing: std::ffi::c_int);
  pub fn MeasureText(text: *const std::ffi::c_char, font_size: std::ffi::c_int) -> std::ffi::c_int;
  pub fn MeasureTextEx(
    font: super::Font,
    text: *const std::ffi::c_char,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
  ) -> crate::vector2::Vector2;
  pub fn MeasureTextCodepoints(
    font: super::Font,
    codepoints: *const std::ffi::c_int,
    length: std::ffi::c_int,
    font_size: std::ffi::c_float,
    spacing: std::ffi::c_float,
  ) -> crate::vector2::Vector2;
  pub fn GetGlyphIndex(font: super::Font, codepoint: std::ffi::c_int) -> std::ffi::c_int;
  pub fn GetGlyphInfo(
    font: super::Font,
    codepoint: std::ffi::c_int,
  ) -> crate::glyph_info::GlyphInfo;
  pub fn GetGlyphAtlasRec(
    font: super::Font,
    codepoint: std::ffi::c_int,
  ) -> crate::rectangle::Rectangle;

  // Text codepoints management functions (unicode characters)
  // pub fn LoadUTF8(codepoints: *const i32, length: i32) -> *mut i8;
  // pub fn UnloadUTF8(text: *mut i8);
  // pub fn LoadCodepoints(text: *const i8, count: *mut i32) -> *mut i32;
  // pub fn UnloadCodepoints(codepoints: *mut i32);
  // pub fn GetCodepointCount(text: *const i8) -> i32;
  // pub fn GetCodepoint(text: *const i8, codepoint_size: *mut i32) -> i32;
  // pub fn GetCodepointNext(text: *const i8, codepoint_size: *mut i32) -> i32;
  // pub fn GetCodepointPrevious(text: *const i8, codepoint_size: *mut i32) -> i32;
  // pub fn CodepointToUTF8(codepoint: i32, utf8_size: *mut i32) -> *const i8;
}
