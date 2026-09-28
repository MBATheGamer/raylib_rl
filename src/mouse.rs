use crate::{mouse_cursor::MouseCursor, vector2::Vector2};

pub struct Mouse;

impl Mouse {
  pub fn get_position() -> Vector2 {
    unsafe { crate::ffi::GetMousePosition() }
  }

  pub fn get_wheel_move() -> f32 {
    unsafe { crate::ffi::GetMouseWheelMove() }
  }

  pub fn get_delta() -> Vector2 {
    unsafe { crate::ffi::GetMouseDelta() }
  }

  pub fn get_x() -> i32 {
    unsafe { crate::ffi::GetMouseX() }
  }

  pub fn get_y() -> i32 {
    unsafe { crate::ffi::GetMouseY() }
  }

  pub fn set_cursor(cursor: MouseCursor) {
    unsafe { crate::ffi::SetMouseCursor(cursor) }
  }
}
