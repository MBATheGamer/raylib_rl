use crate::{mouse_cursor::MouseCursor, vector2::Vector2};

pub struct Mouse;

impl Mouse {
  pub fn get_position() -> Vector2 {
    return unsafe { crate::ffi::GetMousePosition() };
  }

  pub fn get_wheel_move() -> f32 {
    return unsafe { crate::ffi::GetMouseWheelMove() };
  }

  pub fn get_delta() -> Vector2 {
    return unsafe { crate::ffi::GetMouseDelta() };
  }

  pub fn get_x() -> i32 {
    return unsafe { crate::ffi::GetMouseX() };
  }

  pub fn get_y() -> i32 {
    return unsafe { crate::ffi::GetMouseY() };
  }

  pub fn set_cursor(cursor: MouseCursor) {
    unsafe { crate::ffi::SetMouseCursor(cursor) }
  }
}
