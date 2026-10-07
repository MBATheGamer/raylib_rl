#[repr(C)]
pub struct NPatchInfo {
  source: crate::rectangle::Rectangle,
  left: i32,
  top: i32,
  right: i32,
  bottom: i32,
  layout: i32,
}
