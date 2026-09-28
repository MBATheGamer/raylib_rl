use crate::{color::Color, vector2::Vector2};

#[derive(Clone)]
pub struct Spline {
  points: Vec<Vector2>,
  thick: f32,
}

impl Spline {
  pub fn new(points: &[Vector2], thick: f32) -> Spline {
    Spline {
      points: points.to_vec(),
      thick,
    }
  }

  pub fn push(&mut self, point: Vector2) {
    self.points.push(point);
  }

  pub fn pop(&mut self) -> Option<Vector2> {
    self.points.pop()
  }

  pub fn get_point_linear(start_pos: Vector2, end_pos: Vector2, t: f32) -> Vector2 {
    unsafe { crate::ffi::GetSplinePointLinear(start_pos, end_pos, t) }
  }

  pub fn get_point_basis(p1: Vector2, p2: Vector2, p3: Vector2, p4: Vector2, t: f32) -> Vector2 {
    unsafe { crate::ffi::GetSplinePointBasis(p1, p2, p3, p4, t) }
  }

  pub fn get_point_catmull_rom(
    p1: Vector2,
    p2: Vector2,
    p3: Vector2,
    p4: Vector2,
    t: f32,
  ) -> Vector2 {
    unsafe { crate::ffi::GetSplinePointCatmullRom(p1, p2, p3, p4, t) }
  }

  pub fn get_point_bezier_quadratic(p1: Vector2, p2: Vector2, p3: Vector2, t: f32) -> Vector2 {
    unsafe { crate::ffi::GetSplinePointBezierQuad(p1, p2, p3, t) }
  }

  pub fn get_point_bezier_cubic(
    p1: Vector2,
    p2: Vector2,
    p3: Vector2,
    p4: Vector2,
    t: f32,
  ) -> Vector2 {
    unsafe { crate::ffi::GetSplinePointBezierCubic(p1, p2, p3, p4, t) }
  }

  pub fn draw_linear(&self, color: Color) {
    if self.points.len() >= 2 {
      unsafe {
        crate::ffi::DrawSplineLinear(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    }
  }

  pub fn draw_basis(&self, color: Color) {
    if self.points.len() >= 4 {
      unsafe {
        crate::ffi::DrawSplineBasis(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    }
  }

  pub fn draw_catmull_rom(&self, color: Color) {
    if self.points.len() >= 4 {
      unsafe {
        crate::ffi::DrawSplineCatmullRom(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    }
  }

  pub fn draw_bezier_quadratic(&self, color: Color) {
    if self.points.len() >= 3 {
      unsafe {
        crate::ffi::DrawSplineBezierQuadratic(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    }
  }

  pub fn draw_bezier_cubic(&self, color: Color) {
    if self.points.len() >= 4 {
      unsafe {
        crate::ffi::DrawSplineBezierCubic(
          self.points.as_ptr(),
          self.points.len() as i32,
          self.thick,
          color,
        );
      }
    }
  }
}
