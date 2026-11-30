/// Ring struct
#[derive(Clone, Copy)]
pub struct Ring {
  center: crate::vector2::Vector2,
  inner_radius: f32,
  outer_radius: f32,
}

impl Ring {
  /// Ring constructor
  pub fn new(center: crate::vector2::Vector2, inner_radius: f32, outer_radius: f32) -> Ring {
    return Ring {
      center,
      inner_radius,
      outer_radius,
    };
  }

  /// Draw ring
  pub fn draw(&self, start_angle: f32, end_angle: f32, segments: i32, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawRing(
        self.center,
        self.inner_radius,
        self.outer_radius,
        start_angle,
        end_angle,
        segments,
        color,
      )
    };
  }

  /// Draw ring outline
  pub fn draw_outline(
    &self,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawRingLines(
        self.center,
        self.inner_radius,
        self.outer_radius,
        start_angle,
        end_angle,
        segments,
        color,
      )
    };
  }
}
