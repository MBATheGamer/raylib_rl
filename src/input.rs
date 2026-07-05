use crate::keyboard_key::KeyboardKey;

pub struct Input;

impl Input {
  pub fn new() -> Self {
    return Self;
  }

  pub fn is_key_pressed(&self, key: KeyboardKey) -> bool {
    return unsafe { crate::ffi::IsKeyPressed(key) };
  }

  pub fn is_key_down(&self, key: KeyboardKey) -> bool {
    return unsafe { crate::ffi::IsKeyDown(key) };
  }

  pub fn get_mouse_wheel_move(&self) -> f32 {
    return unsafe { crate::ffi::GetMouseWheelMove() };
  }
}
