use crate::{color::Color, vector2::Vector2};

#[derive(Clone)]
pub struct Spline {
  points: Vec<Vector2>,
  thick: f32,
}

impl Spline {
  pub fn new(points: &[Vector2], thick: f32) -> Self {
    Self {
      points: points.to_vec(),
      thick,
    }
  }

  pub fn push(&mut self, point: Vector2) {
    self.points.push(point);
  }

  pub fn pop(&mut self) {
    self.points.pop();
  }

  pub fn draw_linear(&self, color: Color) {
    if self.points.len() > 2 {
      unsafe {
        crate::ffi::DrawSplineLinear(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    } else if self.points.len() == 2 {
      unsafe {
        crate::ffi::DrawSplineSegmentLinear(self.points[0], self.points[1], self.thick, color)
      }
    }
  }

  pub fn draw_basis(&self, color: Color) {
    if self.points.len() > 4 {
      unsafe {
        crate::ffi::DrawSplineBasis(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    } else if self.points.len() == 4 {
      unsafe {
        crate::ffi::DrawSplineSegmentBasis(
          self.points[0],
          self.points[1],
          self.points[2],
          self.points[3],
          self.thick,
          color,
        )
      }
    }
  }

  pub fn draw_catmull_rom(&self, color: Color) {
    if self.points.len() > 4 {
      unsafe {
        crate::ffi::DrawSplineCatmullRom(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    } else if self.points.len() == 4 {
      unsafe {
        crate::ffi::DrawSplineSegmentCatmullRom(
          self.points[0],
          self.points[1],
          self.points[2],
          self.points[3],
          self.thick,
          color,
        )
      }
    }
  }

  pub fn draw_bezier_quadratic(&self, color: Color) {
    if self.points.len() > 3 {
      unsafe {
        crate::ffi::DrawSplineBezierQuadratic(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    } else if self.points.len() == 3 {
      unsafe {
        crate::ffi::DrawSplineSegmentBezierQuadratic(
          self.points[0],
          self.points[1],
          self.points[2],
          self.thick,
          color,
        )
      }
    }
  }
}
