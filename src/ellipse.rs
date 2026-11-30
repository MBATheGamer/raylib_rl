use crate::{color::Color, vector2::Vector2};

/// Ellipse struct
#[derive(Clone, Copy)]
pub struct Ellipse {
  pub center: Vector2,
  pub radius: Vector2,
}

impl Ellipse {
  /// Ellipse constructor
  pub fn new(center: Vector2, radius: Vector2) -> Ellipse {
    return Ellipse { center, radius };
  }

  /// Draw ellipse
  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawEllipseV(self.center, self.radius.x, self.radius.y, color) };
  }

  /// Draw ellipse outline
  pub fn draw_outline(&self, color: Color) {
    unsafe { crate::ffi::DrawEllipseLinesV(self.center, self.radius.x, self.radius.y, color) };
  }
}
