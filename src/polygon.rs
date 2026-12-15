/// Polygon struct
#[derive(Clone, Copy)]
pub struct Polygon {
  center: crate::vector2::Vector2,
  sides: i32,
  radius: f32,
  rotation: f32,
}

impl Polygon {
  /// Polygon constructor
  pub fn new(center: crate::vector2::Vector2, sides: i32, radius: f32, rotation: f32) -> Polygon {
    return Polygon {
      center,
      sides,
      radius,
      rotation,
    };
  }

  //// Draw a polygon of n sides
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawPoly(self.center, self.sides, self.radius, self.rotation, color) };
  }

  /// Draw a polygon outline of n sides
  pub fn draw_outline(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawPolyLines(self.center, self.sides, self.radius, self.rotation, color)
    };
  }

  /// Draw a polygon outline of n sides with line thickness
  pub fn draw_outline_ex(&self, line_thick: f32, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawPolyLinesEx(
        self.center,
        self.sides,
        self.radius,
        self.rotation,
        line_thick,
        color,
      )
    };
  }
}
