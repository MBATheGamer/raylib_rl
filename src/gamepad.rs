pub struct Gamepad {
  id: i32,
}

impl Gamepad {
  pub const fn new(id: i32) -> Self {
    return Self { id };
  }
}
