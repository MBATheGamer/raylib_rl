#[repr(C)]
#[derive(Clone, Copy)]
/// NPatchInfo, n-patch layout info
pub struct NPatchInfo {
  /// Texture source rectangle
  pub(crate) source: crate::rectangle::Rectangle,

  /// Left border offset
  pub(crate) left: std::ffi::c_int,

  /// Top border offset
  pub(crate) top: std::ffi::c_int,

  /// Right border offset
  pub(crate) right: std::ffi::c_int,

  /// Bottom border offset
  pub(crate) bottom: std::ffi::c_int,

  /// Layout of the n-patch: 3x3, 1x3 or 3x1
  pub(crate) layout: crate::n_patch_layout::NPatchLayout,
}

impl NPatchInfo {
  pub fn new(
    source: crate::rectangle::Rectangle,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    layout: crate::n_patch_layout::NPatchLayout,
  ) -> NPatchInfo {
    NPatchInfo {
      source,
      left,
      top,
      right,
      bottom,
      layout,
    }
  }
}
