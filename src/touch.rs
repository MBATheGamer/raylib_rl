use crate::prelude::Vector2;

pub struct Touch;

impl Touch {
  /// Get touch position X for touch point 0 (relative to screen size)
  pub fn x() -> i32 {
    return unsafe { crate::ffi::GetTouchX() };
  }

  /// Get touch position Y for touch point 0 (relative to screen size)
  pub fn y() -> i32 {
    return unsafe { crate::ffi::GetTouchY() };
  }

  /// Get touch position XY for a touch point index (relative to screen size)
  pub fn position(index: i32) -> Vector2 {
    unsafe { crate::ffi::GetTouchPosition(index) }
  }

  /// Get number of touch points
  pub fn point_count() -> i32 {
    unsafe { crate::ffi::GetTouchPointCount() }
  }
}
