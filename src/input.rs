use crate::keyboard_key::KeyboardKey;

pub struct Input;

impl Input {
  pub fn new() -> Self {
    return Self;
  }

  pub fn is_key_pressed(&self, key: KeyboardKey) -> bool {
    return unsafe { crate::ffi::input::IsKeyPressed(key) };
  }

  pub fn get_mouse_wheel_move(&self) -> f32 {
    return unsafe { crate::ffi::input::GetMouseWheelMove() };
  }
}
