#[repr(C)]
#[derive(Clone, Copy)]
/// GlyphInfo, font characters glyphs info
pub struct GlyphInfo {
  /// Character value (Unicode)
  pub(crate) value: std::ffi::c_int,

  /// Character offset X when drawing
  pub(crate) offset_x: std::ffi::c_int,

  /// Character offset Y when drawing
  pub(crate) offset_y: std::ffi::c_int,

  /// Character advance position X
  pub(crate) advance_x: std::ffi::c_int,

  /// Character image data
  pub(crate) image: crate::ffi::Image,
}
