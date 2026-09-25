#[derive(Clone, Copy)]
pub struct Pixel {
  x: i32,
  y: i32,
}

impl Pixel {
  pub fn new(x: i32, y: i32) -> Self {
    Self { x, y }
  }
}
