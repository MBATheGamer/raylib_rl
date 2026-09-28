use crate::{color::Color, vector2::Vector2};

pub struct Ellipse {
  pub center: Vector2,
  pub radius: Vector2,
}

impl Ellipse {
  pub fn new(center: Vector2, radius: Vector2) -> Ellipse {
    Ellipse { center, radius }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawEllipseV(self.center, self.radius.x, self.radius.y, color) }
  }

  pub fn draw_border(&self, color: Color) {
    unsafe { crate::ffi::DrawEllipseLinesV(self.center, self.radius.x, self.radius.y, color) }
  }
}
