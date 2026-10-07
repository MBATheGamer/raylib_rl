#[repr(C)]
#[derive(Clone, Copy)]
pub struct NPatchInfo {
  source: crate::rectangle::Rectangle,
  left: i32,
  top: i32,
  right: i32,
  bottom: i32,
  layout: crate::n_patch_layout::NPatchLayout,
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
