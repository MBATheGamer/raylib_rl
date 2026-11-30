/// Ellipse struct
#[derive(Clone, Copy)]
pub struct Ellipse {
  pub center: crate::vector2::Vector2,
  pub radius: crate::vector2::Vector2,
}

impl Ellipse {
  /// Ellipse constructor
  pub fn new(center: crate::vector2::Vector2, radius: crate::vector2::Vector2) -> Ellipse {
    return Ellipse { center, radius };
  }

  /// Draw ellipse
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawEllipseV(self.center, self.radius.x, self.radius.y, color) };
  }

  /// Draw ellipse outline
  pub fn draw_outline(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawEllipseLinesV(self.center, self.radius.x, self.radius.y, color) };
  }

  /// Draw ellipse outline with line thickness
  pub fn draw_outline_ex(&self, thick: f32, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawEllipseLinesEx(self.center, self.radius.x, self.radius.y, thick, color)
    };
  }
}
