pub struct Input;

impl Input {
  pub fn new() -> Self {
    return Self;
  }

  pub fn get_mouse_wheel_move(self) -> f32 {
    return unsafe { crate::ffi::input::GetMouseWheelMove() };
  }
}
