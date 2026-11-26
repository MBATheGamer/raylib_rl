use std::ffi::CStr;

use crate::prelude::{GamepadAxis, GamepadButton};

pub struct Gamepad {
  id: i32,
}

impl Gamepad {
  /// Gamepad constructor
  pub const fn new(id: i32) -> Gamepad {
    return Gamepad { id };
  }

  /// Get gamepad axis
  pub const fn axis(&self, index: i32) -> GamepadAxis {
    return match index {
      1 => GamepadAxis::LeftY,
      2 => GamepadAxis::RightX,
      3 => GamepadAxis::RightY,
      4 => GamepadAxis::LeftTrigger,
      5 => GamepadAxis::RightTrigger,
      _ => GamepadAxis::LeftX,
    };
  }

  /// Get gamepad number
  pub fn id(&self) -> i32 {
    return self.id;
  }

  /// Check if gamepad is available
  pub fn is_available(&self) -> bool {
    return unsafe { crate::ffi::IsGamepadAvailable(self.id) };
  }

  /// Get gamepad internal name id
  pub fn name(&self) -> &'static str {
    let gamepad_name = unsafe { CStr::from_ptr(crate::ffi::GetGamepadName(self.id)) };

    return gamepad_name
      .to_str()
      .expect("[ERROR] Expecting valid string");
  }

  /// Check if gamepad button has been pressed once
  pub fn is_button_pressed(&self, button: GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonPressed(self.id, button) };
  }

  /// Check if gamepad button is being pressed
  pub fn is_button_down(&self, button: GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonDown(self.id, button) };
  }

  /// Get the last gamepad button pressed
  pub fn button_pressed(&self) -> GamepadButton {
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

  /// Get axis count for a gamepad
  pub fn axis_count(&self) -> i32 {
    return unsafe { crate::ffi::GetGamepadAxisCount(self.id) };
  }

  /// Get movement value for a gamepad axis
  pub fn axis_movement(&self, axis: GamepadAxis) -> f32 {
    return unsafe { crate::ffi::GetGamepadAxisMovement(self.id, axis) };
  }

  /// Set gamepad vibration for both motors (duration in seconds)
  pub fn set_vibration(&self, left_motor: f32, right_motor: f32, duration: f32) {
    return unsafe { crate::ffi::SetGamepadVibration(self.id, left_motor, right_motor, duration) };
  }
}
