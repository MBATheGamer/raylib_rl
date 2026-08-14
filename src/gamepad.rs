use std::ffi::CStr;

use crate::prelude::{GamepadAxis, GamepadButton};

pub struct Gamepad {
  id: i32,
}

impl Gamepad {
  pub const fn new(id: i32) -> Self {
    return Self { id };
  }

  pub const fn get_axis(&self, index: i32) -> GamepadAxis {
    return match index {
      1 => GamepadAxis::LeftY,
      2 => GamepadAxis::RightX,
      3 => GamepadAxis::RightY,
      4 => GamepadAxis::LeftTrigger,
      5 => GamepadAxis::RightTrigger,
      _ => GamepadAxis::LeftX,
    };
  }

  pub fn is_available(&self) -> bool {
    return unsafe { crate::ffi::IsGamepadAvailable(self.id) };
  }

  pub fn get_axis_count(&self) -> i32 {
    return unsafe { crate::ffi::GetGamepadAxisCount(self.id) };
  }

  pub fn set_vibration(&self, left_motor: f32, right_motor: f32, duration: f32) {
    unsafe { crate::ffi::SetGamepadVibration(self.id, left_motor, right_motor, duration) };
  }

  pub fn id(&self) -> i32 {
    return self.id;
  }

  pub fn get_name(&self) -> &'static str {
    let gamepad_name = unsafe { CStr::from_ptr(crate::ffi::GetGamepadName(self.id)) };

    return gamepad_name
      .to_str()
      .expect("[ERROR] Expecting valid string");
  }

  pub fn get_axis_movement(&self, axis: GamepadAxis) -> f32 {
    return unsafe { crate::ffi::GetGamepadAxisMovement(self.id, axis) };
  }

  pub fn is_button_down(&self, button: GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonDown(self.id, button) };
  }

  pub fn is_button_pressed(&self, button: GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonPressed(self.id, button) };
  }

  pub fn get_button_pressed(&self) -> GamepadButton {
    let button_id = unsafe { crate::ffi::GetGamepadButtonPressed() };

    return match button_id {
      1 => GamepadButton::LeftFaceUp,
      2 => GamepadButton::LeftFaceRight,
      3 => GamepadButton::LeftFaceDown,
      4 => GamepadButton::LeftFaceLeft,
      5 => GamepadButton::RightFaceUp,
      6 => GamepadButton::RightFaceRight,
      7 => GamepadButton::RightFaceDown,
      8 => GamepadButton::RightFaceLeft,
      9 => GamepadButton::LeftTrigger1,
      10 => GamepadButton::LeftTrigger2,
      11 => GamepadButton::RightTrigger1,
      12 => GamepadButton::RightTrigger2,
      13 => GamepadButton::MiddleLeft,
      14 => GamepadButton::Middle,
      15 => GamepadButton::MiddleRight,
      16 => GamepadButton::LeftThumb,
      17 => GamepadButton::RightThumb,
      _ => GamepadButton::Unknown,
    };
  }
}
