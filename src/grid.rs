/// Grid struct
#[derive(Clone, Copy)]
pub struct Grid {
  pub(crate) slices: i32,
  pub(crate) spacing: f32,
}

impl Grid {
  /// Grid constructor
  pub const fn new(slices: i32, spacing: f32) -> Grid {
    return Grid { slices, spacing };
  }

  /// Draw a grid (centered at (0, 0, 0))
  pub fn draw(&self) {
    unsafe { crate::ffi::DrawGrid(self.slices, self.spacing) };
  }
}
