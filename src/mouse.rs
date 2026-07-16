use crate::vector2::Vector2;

pub struct Mouse;

impl Mouse {
  pub fn get_position() -> Vector2<f32> {
    return unsafe { crate::ffi::GetMousePosition() };
  }

  pub fn get_wheel_move() -> f32 {
    return unsafe { crate::ffi::GetMouseWheelMove() };
  }

  pub fn get_delta() -> Vector2<f32> {
    return unsafe { crate::ffi::GetMouseDelta() };
  }
}
