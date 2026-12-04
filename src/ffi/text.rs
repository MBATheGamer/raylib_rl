unsafe extern "C" {
  // Font loading/unloading functions
  pub fn GetFontDefault() -> super::Font;
  pub fn LoadFont(file_name: *const i8) -> super::Font;
  pub fn LoadFontEx(
    file_name: *const i8,
    font_size: i32,
    codepoints: *const i32,
    codepoint_count: i32,
  ) -> super::Font;
  pub fn LoadFontFromImage(
    image: super::Image,
    key: crate::color::Color,
    first_char: i32,
  ) -> super::Font;
  pub fn LoadFontFromMemory(
    file_type: *const i8,
    file_data: *const u8,
    data_size: i32,
    font_size: i32,
    codepoints: *const i32,
    codepoint_count: i32,
  ) -> super::Font;
  pub fn IsFontValid(font: super::Font) -> bool;
  pub fn LoadFontData(
    file_data: *const u8,
    data_size: i32,
    font_size: i32,
    codepoints: *const i32,
    codepoint_count: i32,
    font_type: crate::font_type::FontType,
    glyph_count: *mut i32,
  ) -> *mut crate::glyph_info::GlyphInfo;
  pub fn GenImageFontAtlas(
    glyphs: *const crate::glyph_info::GlyphInfo,
    glyph_recs: *mut *mut crate::rectangle::Rectangle,
    glyph_count: i32,
    font_size: i32,
    padding: i32,
    pack_method: i32,
  ) -> super::Image;
  // pub fn UnloadFontData(glyphs: *mut GlyphInfo, glyph_count: i32);
  pub fn UnloadFont(font: super::Font);
  // pub fn ExportFontAsCode(font: Font, file_name: *const i8) -> bool;

  // Text drawing functions
  pub fn DrawFPS(pos_x: i32, pos_y: i32);
  pub fn DrawText(
    text: *const i8,
    pos_x: i32,
    pos_y: i32,
    font_size: i32,
    color: crate::color::Color,
  );
  pub fn DrawTextEx(
    font: super::Font,
    text: *const i8,
    position: crate::vector2::Vector2,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  );
  pub fn DrawTextPro(
    font: super::Font,
    text: *const i8,
    position: crate::vector2::Vector2,
    origin: crate::vector2::Vector2,
    rotation: f32,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  );
  pub fn DrawTextCodepoint(
    font: super::Font,
    codepoint: i32,
    position: crate::vector2::Vector2,
    font_size: f32,
    tint: crate::color::Color,
  );
  pub fn DrawTextCodepoints(
    font: super::Font,
    codepoints: *const i32,
    codepoint_count: i32,
    position: crate::vector2::Vector2,
    font_size: f32,
    spacing: f32,
    tint: crate::color::Color,
  );

  // Text font info functions
  pub fn SetTextLineSpacing(spacing: i32);
  pub fn MeasureText(text: *const i8, font_size: i32) -> i32;
  pub fn MeasureTextEx(
    font: super::Font,
    text: *const i8,
    font_size: f32,
    spacing: f32,
  ) -> crate::vector2::Vector2;
  pub fn MeasureTextCodepoints(
    font: super::Font,
    codepoints: *const i32,
    length: i32,
    font_size: f32,
    spacing: f32,
  ) -> crate::vector2::Vector2;
  pub fn GetGlyphIndex(font: super::Font, codepoint: i32) -> i32;
  pub fn GetGlyphInfo(font: super::Font, codepoint: i32) -> crate::glyph_info::GlyphInfo;
  pub fn GetGlyphAtlasRec(font: super::Font, codepoint: i32) -> crate::rectangle::Rectangle;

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
