pub struct Grid {
  slices: i32,
  spacing: f32,
}

impl Grid {
  pub const fn new(slices: i32, spacing: f32) -> Self {
    return Self { slices, spacing };
  }
}
