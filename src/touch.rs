/// Touch-related functions container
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
  pub fn position(index: i32) -> crate::vector2::Vector2 {
    return unsafe { crate::ffi::GetTouchPosition(index) };
  }

  /// Get touch point identifier for provided index
  pub fn point_id(index: i32) -> i32 {
    return unsafe { crate::ffi::GetTouchPointId(index) };
  }

  /// Get number of touch points
  pub fn point_count() -> i32 {
    return unsafe { crate::ffi::GetTouchPointCount() };
  }
}
