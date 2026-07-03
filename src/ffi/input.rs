use crate::keyboard_key::KeyboardKey;

unsafe extern "C" {
  // Input-related functions: keyboard
  pub fn IsKeyPressed(key: KeyboardKey) -> bool;

  // Input-related functions: mouse
  pub fn GetMouseWheelMove() -> f32;
}
