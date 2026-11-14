#[repr(C)]
#[derive(Clone, Copy)]
/// GlyphInfo, font characters glyphs info
pub struct GlyphInfo {
  /// Character value (Unicode)
  pub(crate) value: i32,

  /// Character offset X when drawing
  pub(crate) offset_x: i32,

  /// Character offset Y when drawing
  pub(crate) offset_y: i32,

  /// Character advance position X
  pub(crate) advance_x: i32,

  /// Character image data
  pub(crate) image: crate::ffi::Image,
}
