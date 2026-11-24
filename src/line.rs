use crate::{color::Color, ffi::DrawLineStrip, vector2::Vector2};

pub struct Line {
  points: Vec<Vector2>,
}

impl Line {
  const SPLINE_SEGMENT_DIVISIONS: usize = 24;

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
    let delta = Vector2::new(
      self.points[1].x - self.points[0].x,
      self.points[1].y - self.points[0].y,
    );
    let length = (delta.x * delta.x + delta.y * delta.y).sqrt();

    if length > 0.0 && thick > 0.0 {
      let scale = thick / (2.0 * length);

      let radius = Vector2::new(-scale * delta.y, scale * delta.x);
      let strip = [
        Vector2::new(self.points[0].x - radius.x, self.points[0].y - radius.y),
        Vector2::new(self.points[0].x + radius.x, self.points[0].y + radius.y),
        Vector2::new(self.points[1].x - radius.x, self.points[1].y - radius.y),
        Vector2::new(self.points[1].x + radius.x, self.points[1].y + radius.y),
      ];

      unsafe { crate::ffi::DrawTriangleStrip(strip.as_ptr(), 4, color) }
    }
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
    let mut previous = self.points[0];
    let mut current = Vector2::zero();

    let mut points = [Vector2::zero(); 2 * Self::SPLINE_SEGMENT_DIVISIONS + 2];

    for i in 1..Self::SPLINE_SEGMENT_DIVISIONS {
      // Cubic easing in-out
      // NOTE: Easing is calculated only for y position value
      current.y = Self::ease_cubic_in_out(
        i as f32,
        self.points[0].y,
        self.points[1].y - self.points[0].y,
        Self::SPLINE_SEGMENT_DIVISIONS as f32,
      );
      current.x =
        previous.x + (self.points[1].x - self.points[0].x) / Self::SPLINE_SEGMENT_DIVISIONS as f32;

      let dy = current.y - previous.y;
      let dx = current.x - previous.x;
      let size = 0.5 * thick / (dx * dx + dy * dy).sqrt();

      if i == 1 {
        points[0].x = previous.x + dy * size;
        points[0].y = previous.y - dx * size;
        points[1].x = previous.x - dy * size;
        points[1].y = previous.y + dx * size;
      }

      points[2 * i + 1].x = current.x - dy * size;
      points[2 * i + 1].y = current.y + dx * size;
      points[2 * i].x = current.x + dy * size;
      points[2 * i].y = current.y - dx * size;

      previous = current;
    }

    unsafe {
      crate::ffi::DrawTriangleStrip(
        self.points.as_ptr(),
        (2 * Self::SPLINE_SEGMENT_DIVISIONS + 2) as i32,
        color,
      )
    };
  }

  pub fn draw_dashed(&self, dash_size: i32, space_size: i32, color: Color) {
    unsafe {
      crate::ffi::DrawLineDashed(self.points[0], self.points[1], dash_size, space_size, color)
    }
  }

  // Cubic easing in-out
  // NOTE: Used by DrawLineBezier() only
  fn ease_cubic_in_out(mut t: f32, b: f32, c: f32, d: f32) -> f32 {
    t /= 0.5 * d;
    if t < 1.0 {
      return 0.5 * c * t * t * t + b;
    } else {
      t -= 2.0;
      return 0.5 * c * (t * t * t + 2.0) + b;
    }
  }
}
