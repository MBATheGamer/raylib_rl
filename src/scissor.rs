pub struct Scissor {
  x: i32,
  y: i32,
  width: i32,
  height: i32,
}

impl Scissor {
  pub fn new(x: i32, y: i32, width: i32, height: i32) -> Self {
    Self {
      x,
      y,
      width,
      height,
    }
  }
}
