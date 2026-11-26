#[repr(i32)]
/// Mouse buttons
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum MouseButton {
  /// Mouse button left
  Left = 0,

  /// Mouse button right
  Right = 1,

  /// Mouse button middle (pressed wheel)
  Middle = 2,

  /// Mouse button side (advanced mouse device)
  Side = 3,

  /// Mouse button extra (advanced mouse device)
  Extra = 4,

  /// Mouse button forward (advanced mouse device)
  Forward = 5,

  /// Mouse button back (advanced mouse device)
  Back = 6,
}

impl MouseButton {
  /// Check if mouse button has been pressed once
  pub fn is_pressed(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonPressed(*self) };
  }

  /// Check if mouse button is being pressed
  pub fn is_down(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonDown(*self) };
  }

  /// Check if mouse button has been released once
  pub fn is_released(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonReleased(*self) };
  }

  /// Check if mouse button is NOT being pressed
  pub fn is_up(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonUp(*self) };
  }
}
