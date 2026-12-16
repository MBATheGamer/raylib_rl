pub trait Lerp {
  fn lerp(self, end: Self, amount: Self) -> Self;
}

impl Lerp for f32 {
  fn lerp(self, end: f32, amount: f32) -> f32 {
    return self + amount * (end - self);
  }
}
