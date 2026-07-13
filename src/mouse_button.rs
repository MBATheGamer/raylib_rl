#[repr(i32)]
/// Mouse buttons
#[derive(Clone, Copy)]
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
  pub fn is_pressed(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonPressed(*self) };
  }

  pub fn is_down(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonDown(*self) };
  }

  pub fn is_released(&self) -> bool {
    return unsafe { crate::ffi::IsMouseButtonReleased(*self) };
  }
}
