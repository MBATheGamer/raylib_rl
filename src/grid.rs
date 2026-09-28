pub struct Grid {
  slices: i32,
  spacing: f32,
}

impl Grid {
  pub const fn new(slices: i32, spacing: f32) -> Grid {
    Grid { slices, spacing }
  }

  pub fn draw(&self) {
    unsafe { crate::ffi::DrawGrid(self.slices, self.spacing) }
  }
}
