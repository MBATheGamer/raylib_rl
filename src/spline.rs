use crate::{color::Color, spline_type::SplineType, vector2::Vector2};

#[derive(Clone)]
pub struct Spline {
  spline_type: SplineType,
  points: Vec<Vector2>,
  thick: f32,
}

impl Spline {
  pub fn new(spline_type: SplineType, points: &[Vector2], thick: f32) -> Spline {
    Spline {
      points: points.to_vec(),
      spline_type,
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

  fn dist_sq_point_segment(p: Vector2, segment: &[Vector2]) -> f32 {
    let (ab_x, ab_y, ap_x, ap_y) = (
      segment[1].x - segment[0].x,
      segment[1].y - segment[0].y,
      p.x - segment[0].x,
      p.y - segment[0].y,
    );

    let len_sq = ab_x * ab_x + ab_y * ab_y;
    let mut t = if len_sq > 0.0 {
      (ap_x * ab_x + ap_y * ab_y) / len_sq
    } else {
      0.0
    };

    t = t.clamp(0.0, 1.0); // clamp to the segment

    let (dx, dy) = (ap_x - t * ab_x, ap_y - t * ab_y);

    return dx * dx + dy * dy;
  }

  fn check_linear_collision(point: Vector2, segment: &[Vector2], thick: f32) -> bool {
    let r_sq = (thick * 0.5) * (thick * 0.5);

    let abx = segment[1].x - segment[0].x;
    let aby = segment[1].y - segment[0].y;
    let apx = point.x - segment[0].x;
    let apy = point.y - segment[0].y;
    let len_sq = abx * abx + aby * aby;

    // The quad: the projection falls inside the segment and the distance to its line is <= thick/2.
    // cross = distance*length, so comparing squares avoids both the sqrt and the division.
    let dot = apx * abx + apy * aby;
    if len_sq > 0.0 && dot >= 0.0 && dot <= len_sq {
      let cross = apx * aby - apy * abx;
      if cross * cross <= r_sq * len_sq {
        return true;
      }
    }

    // TODO
    // if SPLINE_LINEAR_ROUND_JOINTS != 0 {
    //   if apx * apx + apy * apy <= r_sq {
    //     return true;
    //   }

    //   let bpx = point.x - segment[1].x;
    //   let bpy = point.y - segment[1].y;
    //   if bpx * bpx + bpy * bpy <= r_sq {
    //     return true;
    //   }
    // }

    return false;
  }

  pub fn draw(&self, color: Color) {
    match self.spline_type {
      SplineType::Linear => {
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
      SplineType::Basis => {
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
      SplineType::CatmullRom => {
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
      SplineType::BezierQuadratic => {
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
      SplineType::BezierCubic => {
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
  }
}
