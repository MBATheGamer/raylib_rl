use crate::{
  color::Color,
  ffi::{DrawLineBezier, DrawLineStrip},
  vector2::Vector2,
};

pub struct Line {
  points: Vec<Vector2>,
}

impl Line {
  pub fn new(start_pos: Vector2, end_pos: Vector2) -> Line {
    Line {
      points: vec![start_pos, end_pos],
    }
  }

  pub fn contains(&self, point: Vector2, threshold: i32) -> bool {
    let dxc = point.x - self.points[0].x;
    let dyc = point.y - self.points[0].y;
    let dxl = self.points[1].x - self.points[0].x;
    let dyl = self.points[1].y - self.points[0].y;
    let cross = dxc * dyl - dyc * dxl;

    if cross.abs() < (threshold as f32 * dxl.abs().max(dyl.abs())) {
      if dxl.abs() >= dyl.abs() {
        return if dxl > 0.0 {
          (self.points[0].x <= point.x) && (point.x <= self.points[1].x)
        } else {
          (self.points[1].x <= point.x) && (point.x <= self.points[0].x)
        };
      } else {
        return if dyl > 0.0 {
          (self.points[0].y <= point.y) && (point.y <= self.points[1].y)
        } else {
          (self.points[1].y <= point.y) && (point.y <= self.points[0].y)
        };
      }
    }

    return false;
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawLineV(self.points[0], self.points[1], color) };
  }

  pub fn draw_ex(&self, thick: f32, color: Color) {
    unsafe { crate::ffi::DrawLineEx(self.points[0], self.points[1], thick, color) };
  }

  pub fn push(&mut self, point: Vector2) {
    self.points.push(point);
  }

  pub fn pop(&mut self) -> Option<Vector2> {
    self.points.pop()
  }

  pub fn draw_strip(&self, color: Color) {
    unsafe { DrawLineStrip(self.points.as_ptr(), self.points.len() as i32, color) }
  }

  pub fn draw_bezier(&self, thick: f32, color: Color) {
    unsafe { DrawLineBezier(self.points[0], self.points[1], thick, color) }
  }

  pub fn draw_dashed(&self, dash_size: i32, space_size: i32, color: Color) {
    unsafe {
      crate::ffi::DrawLineDashed(self.points[0], self.points[1], dash_size, space_size, color)
    }
  }
}
