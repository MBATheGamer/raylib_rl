#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Vector2<T> {
  pub x: T,
  pub y: T,
}

impl<T> Vector2<T> {
  pub const fn new(x: T, y: T) -> Self {
    return Self { x, y };
  }
}
