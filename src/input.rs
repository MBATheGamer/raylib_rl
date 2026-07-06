use crate::{keyboard_key::KeyboardKey, mouse_button::MouseButton, prelude::Vector2};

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

  pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
    return unsafe { crate::ffi::IsMouseButtonPressed(button) };
  }

  pub fn get_mouse_position(&self) -> Vector2<f32> {
    return unsafe { crate::ffi::GetMousePosition() };
  }

  pub fn get_mouse_wheel_move(&self) -> f32 {
    return unsafe { crate::ffi::GetMouseWheelMove() };
  }
}
