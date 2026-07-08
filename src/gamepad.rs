pub struct Gamepad {
  id: i32,
}

impl Gamepad {
  pub const fn new(id: i32) -> Self {
    return Self { id };
  }

  pub fn is_available(&self) -> bool {
    return unsafe { crate::ffi::IsGamepadAvailable(self.id) };
  }
}
