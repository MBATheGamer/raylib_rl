/// Gamepad
#[derive(Clone, Copy)]
pub struct Gamepad {
  id: i32,
}

impl Gamepad {
  /// Gamepad constructor
  pub const fn new(id: i32) -> Gamepad {
    return Gamepad { id };
  }

  /// Get gamepad axis
  pub const fn axis(&self, index: i32) -> crate::prelude::GamepadAxis {
    return match index {
      1 => crate::prelude::GamepadAxis::LeftY,
      2 => crate::prelude::GamepadAxis::RightX,
      3 => crate::prelude::GamepadAxis::RightY,
      4 => crate::prelude::GamepadAxis::LeftTrigger,
      5 => crate::prelude::GamepadAxis::RightTrigger,
      _ => crate::prelude::GamepadAxis::LeftX,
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
    let gamepad_name = unsafe { std::ffi::CStr::from_ptr(crate::ffi::GetGamepadName(self.id)) };

    return gamepad_name
      .to_str()
      .expect("[ERROR] Expecting valid string");
  }

  /// Check if gamepad button has been pressed once
  pub fn is_button_pressed(&self, button: crate::prelude::GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonPressed(self.id, button) };
  }

  /// Check if gamepad button is being pressed
  pub fn is_button_down(&self, button: crate::prelude::GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonDown(self.id, button) };
  }

  /// Check if gamepad button has been released once
  pub fn is_button_released(&self, button: crate::prelude::GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonReleased(self.id, button) };
  }

  /// Check if gamepad button is NOT being pressed
  pub fn is_button_up(&self, button: crate::prelude::GamepadButton) -> bool {
    return unsafe { crate::ffi::IsGamepadButtonUp(self.id, button) };
  }

  /// Get the last gamepad button pressed
  pub fn button_pressed(&self) -> crate::prelude::GamepadButton {
    let button_id = unsafe { crate::ffi::GetGamepadButtonPressed() };

    return match button_id {
      1 => crate::prelude::GamepadButton::LeftFaceUp,
      2 => crate::prelude::GamepadButton::LeftFaceRight,
      3 => crate::prelude::GamepadButton::LeftFaceDown,
      4 => crate::prelude::GamepadButton::LeftFaceLeft,
      5 => crate::prelude::GamepadButton::RightFaceUp,
      6 => crate::prelude::GamepadButton::RightFaceRight,
      7 => crate::prelude::GamepadButton::RightFaceDown,
      8 => crate::prelude::GamepadButton::RightFaceLeft,
      9 => crate::prelude::GamepadButton::LeftTrigger1,
      10 => crate::prelude::GamepadButton::LeftTrigger2,
      11 => crate::prelude::GamepadButton::RightTrigger1,
      12 => crate::prelude::GamepadButton::RightTrigger2,
      13 => crate::prelude::GamepadButton::MiddleLeft,
      14 => crate::prelude::GamepadButton::Middle,
      15 => crate::prelude::GamepadButton::MiddleRight,
      16 => crate::prelude::GamepadButton::LeftThumb,
      17 => crate::prelude::GamepadButton::RightThumb,
      _ => crate::prelude::GamepadButton::Unknown,
    };
  }

  /// Get axis count for a gamepad
  pub fn axis_count(&self) -> i32 {
    return unsafe { crate::ffi::GetGamepadAxisCount(self.id) };
  }

  /// Get movement value for a gamepad axis
  pub fn axis_movement(&self, axis: crate::prelude::GamepadAxis) -> f32 {
    return unsafe { crate::ffi::GetGamepadAxisMovement(self.id, axis) };
  }

  /// Set internal gamepad mappings (SDL_GameControllerDB)
  pub fn set_mappings(mappings: &str) -> i32 {
    let mappings = std::ffi::CString::new(mappings).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::SetGamepadMappings(mappings.as_ptr()) };
  }

  /// Set gamepad vibration for both motors (duration in seconds)
  pub fn set_vibration(&self, left_motor: f32, right_motor: f32, duration: f32) {
    return unsafe { crate::ffi::SetGamepadVibration(self.id, left_motor, right_motor, duration) };
  }
}
