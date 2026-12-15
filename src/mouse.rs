/// Mouse-related functions container
pub struct Mouse;

impl Mouse {
  /// Get mouse position X
  pub fn x() -> i32 {
    return unsafe { crate::ffi::GetMouseX() };
  }

  /// Get mouse position Y
  pub fn y() -> i32 {
    return unsafe { crate::ffi::GetMouseY() };
  }

  /// Get mouse position XY
  pub fn position() -> crate::vector2::Vector2 {
    return unsafe { crate::ffi::GetMousePosition() };
  }

  /// Get mouse delta between frames
  pub fn delta() -> crate::vector2::Vector2 {
    return unsafe { crate::ffi::GetMouseDelta() };
  }

  /// Set mouse position XY
  pub fn set_position(x: i32, y: i32) {
    unsafe { crate::ffi::SetMousePosition(x, y) };
  }

  /// Set mouse offset
  pub fn set_offset(offset_x: i32, offset_y: i32) {
    unsafe { crate::ffi::SetMouseOffset(offset_x, offset_y) };
  }

  /// Set mouse scaling
  pub fn set_scale(scale_x: f32, scale_y: f32) {
    unsafe { crate::ffi::SetMouseScale(scale_x, scale_y) }
  }

  /// Get mouse wheel movement for X or Y, whichever is larger
  pub fn wheel_move() -> f32 {
    return unsafe { crate::ffi::GetMouseWheelMove() };
  }

  /// Get mouse wheel movement for both X and Y
  pub fn wheel_move_v() -> crate::prelude::Vector2 {
    return unsafe { crate::ffi::GetMouseWheelMoveV() };
  }

  /// Set mouse cursor
  pub fn set_cursor(cursor: crate::mouse_cursor::MouseCursor) {
    unsafe { crate::ffi::SetMouseCursor(cursor) };
  }
}
