use crate::{color::Color, colors::BLACK, vector2::Vector2};

pub struct Line {
  start_pos: Vector2<f32>,
  end_pos: Vector2<f32>,
  thick: f32,
  color: Color,
}

impl Line {
  pub fn new(start_pos: Vector2<f32>, end_pos: Vector2<f32>) -> Self {
    return Self {
      start_pos,
      end_pos,
      thick: 1.0,
      color: BLACK,
    };
  }

  pub fn with_all(
    start_pos: Vector2<f32>,
    end_pos: Vector2<f32>,
    thick: f32,
    color: Color,
  ) -> Self {
    return Self {
      start_pos,
      end_pos,
      thick,
      color,
    };
  }

  pub fn draw(&self) {
    unsafe { crate::ffi::DrawLineV(self.start_pos, self.end_pos, self.color) };
  }

  pub fn draw_ex(&self) {
    unsafe { crate::ffi::DrawLineEx(self.start_pos, self.end_pos, self.thick, self.color) };
  }
}
