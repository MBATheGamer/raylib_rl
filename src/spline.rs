#[derive(Clone)]
/// Spline struct
pub struct Spline {
  spline_type: crate::spline_type::SplineType,
  points: Vec<crate::vector2::Vector2>,
  thick: f32,
}

impl Spline {
  /// Spline constructor
  pub fn new(
    spline_type: crate::spline_type::SplineType,
    points: &[crate::vector2::Vector2],
    thick: f32,
  ) -> Spline {
    Spline {
      points: points.to_vec(),
      spline_type,
      thick,
    }
  }

  /// Add point to Spline
  pub fn push(&mut self, point: crate::vector2::Vector2) {
    self.points.push(point);
  }

  /// Remove last point from Spline
  pub fn pop(&mut self) -> Option<crate::vector2::Vector2> {
    return self.points.pop();
  }

  /// Remove point from Spline
  pub fn remove(&mut self, index: usize) -> crate::vector2::Vector2 {
    return self.points.remove(index);
  }

  /// Get spline point for a given t [0.0 .. 1.0], Linear
  pub fn get_point_linear(
    start_pos: crate::vector2::Vector2,
    end_pos: crate::vector2::Vector2,
    t: f32,
  ) -> crate::vector2::Vector2 {
    return crate::vector2::Vector2::new(
      start_pos.x * (1.0 - t) + end_pos.x * t,
      start_pos.y * (1.0 - t) + end_pos.y * t,
    );
  }

  /// Get spline point for a given t [0.0 .. 1.0], B-Spline
  pub fn get_point_basis(points: [crate::vector2::Vector2; 4], t: f32) -> crate::vector2::Vector2 {
    let a = [
      (-points[0].x + 3.0 * points[1].x - 3.0 * points[2].x + points[3].x) / 6.0,
      (3.0 * points[0].x - 6.0 * points[1].x + 3.0 * points[2].x) / 6.0,
      (-3.0 * points[0].x + 3.0 * points[2].x) / 6.0,
      (points[0].x + 4.0 * points[1].x + points[2].x) / 6.0,
    ];

    let b = [
      (-points[0].y + 3.0 * points[1].y - 3.0 * points[2].y + points[3].y) / 6.0,
      (3.0 * points[0].y - 6.0 * points[1].y + 3.0 * points[2].y) / 6.0,
      (-3.0 * points[0].y + 3.0 * points[2].y) / 6.0,
      (points[0].y + 4.0 * points[1].y + points[2].y) / 6.0,
    ];

    return crate::vector2::Vector2::new(
      a[3] + t * (a[2] + t * (a[1] + t * a[0])),
      b[3] + t * (b[2] + t * (b[1] + t * b[0])),
    );
  }

  /// Get spline point for a given t [0.0 .. 1.0], Catmull-Rom
  pub fn get_point_catmull_rom(
    points: [crate::vector2::Vector2; 4],
    t: f32,
  ) -> crate::vector2::Vector2 {
    let q0 = (-t * t * t) + (2.0 * t * t) + (-t);
    let q1 = (3.0 * t * t * t) + (-5.0 * t * t) + 2.0;
    let q2 = (-3.0 * t * t * t) + (4.0 * t * t) + t;
    let q3 = t * t * t - t * t;

    return crate::vector2::Vector2::new(
      0.5 * ((points[0].x * q0) + (points[1].x * q1) + (points[2].x * q2) + (points[3].x * q3)),
      0.5 * ((points[0].y * q0) + (points[1].y * q1) + (points[2].y * q2) + (points[3].y * q3)),
    );
  }

  /// Get spline point for a given t [0.0 .. 1.0], Quadratic Bezier
  pub fn get_point_bezier_quadratic(
    start_pos: crate::vector2::Vector2,
    control_pos: crate::vector2::Vector2,
    end_pos: crate::vector2::Vector2,
    t: f32,
  ) -> crate::vector2::Vector2 {
    let a = (1.0 - t).powi(2);
    let b = 2.0 * (1.0 - t) * t;
    let c = t.powi(2);

    return crate::vector2::Vector2::new(
      a * start_pos.y + b * control_pos.y + c * end_pos.y,
      a * start_pos.x + b * control_pos.x + c * end_pos.x,
    );
  }

  /// Get spline point for a given t [0.0 .. 1.0], Cubic Bezier
  pub fn get_point_bezier_cubic(
    start_pos: crate::vector2::Vector2,
    start_control_pos: crate::vector2::Vector2,
    end_control_pos: crate::vector2::Vector2,
    end_pos: crate::vector2::Vector2,
    t: f32,
  ) -> crate::vector2::Vector2 {
    let a = (1.0 - t).powi(3);
    let b = 3.0 * (1.0 - t).powi(2) * t;
    let c = 3.0 * (1.0 - t) * t.powi(2);
    let d = t.powi(3);

    return crate::vector2::Vector2::new(
      a * start_pos.y + b * start_control_pos.y + c * end_control_pos.y + d * end_pos.y,
      a * start_pos.x + b * start_control_pos.x + c * end_control_pos.x + d * end_pos.x,
    );
  }

  fn dist_sq_point_segment(p: crate::vector2::Vector2, segment: &[crate::vector2::Vector2]) -> f32 {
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

  fn check_linear_collision(
    point: crate::vector2::Vector2,
    segment: &[crate::vector2::Vector2],
    thick: f32,
  ) -> bool {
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

  fn check_basis_collision(
    point: crate::vector2::Vector2,
    segment: &[crate::vector2::Vector2],
    thick: f32,
  ) -> bool {
    // The same curve written as a cubic Bezier
    let b0 = crate::vector2::Vector2::new(
      (segment[0].x + 4.0 * segment[1].x + segment[2].x) / 6.0,
      (segment[0].y + 4.0 * segment[1].y + segment[2].y) / 6.0,
    );
    let b1 = crate::vector2::Vector2::new(
      (4.0 * segment[1].x + 2.0 * segment[2].x) / 6.0,
      (4.0 * segment[1].y + 2.0 * segment[2].y) / 6.0,
    );
    let b2 = crate::vector2::Vector2::new(
      (2.0 * segment[1].x + 4.0 * segment[2].x) / 6.0,
      (2.0 * segment[1].y + 4.0 * segment[2].y) / 6.0,
    );
    let b3 = crate::vector2::Vector2::new(
      (segment[1].x + 4.0 * segment[2].x + segment[3].x) / 6.0,
      (segment[1].y + 4.0 * segment[2].y + segment[3].y) / 6.0,
    );

    return Self::check_bezier_cubic_collision(point, &[b0, b1, b2, b3], thick);
  }

  fn check_catmull_rom_collision(
    point: crate::vector2::Vector2,
    segment: &[crate::vector2::Vector2],
    thick: f32,
  ) -> bool {
    // A uniform Catmull-Rom segment is exactly this cubic Bezier: start p1, end p2,
    // and control points taken from the tangents (p2 - p0)/2 and (p3 - p1)/2 divided by 3.
    let c1 = crate::vector2::Vector2::new(
      segment[1].x + (segment[2].x - segment[0].x) / 6.0,
      segment[1].y + (segment[2].y - segment[0].y) / 6.0,
    );
    let c2 = crate::vector2::Vector2::new(
      segment[2].x - (segment[3].x - segment[1].x) / 6.0,
      segment[2].y - (segment[3].y - segment[1].y) / 6.0,
    );

    return Self::check_bezier_cubic_collision(point, &[segment[1], c1, c2, segment[2]], thick);
  }

  fn check_bezier_quadratic_collision(
    point: crate::vector2::Vector2,
    segment: &[crate::vector2::Vector2],
    thick: f32,
  ) -> bool {
    let r = thick * 0.5;

    // Cheap reject: a Bezier curve stays inside the bounding box of its control points
    let min_x = segment[1].x.min(segment[2].x).min(segment[0].x) - r;
    let max_x = segment[1].x.max(segment[2].x).max(segment[0].x) + r;
    let min_y = segment[1].y.min(segment[2].y).min(segment[0].y) - r;
    let max_y = segment[1].y.max(segment[2].y).max(segment[0].y) + r;

    if point.x < min_x || point.x > max_x || point.y < min_y || point.y > max_y {
      return false;
    }
    let r_sq = r * r;
    let mut prev = segment[0];

    for i in 1..=crate::SPLINE_SEGMENT_DIVISIONS {
      let t = i as f32 / crate::SPLINE_SEGMENT_DIVISIONS as f32;
      let a = 1.0 - t;

      // B(t) = (1-t)^2*p0 + 2(1-t)t*c1 + t^2*p2
      let current = crate::vector2::Vector2::new(
        a * a * segment[0].x + 2.0 * a * t * segment[1].x + t * t * segment[2].x,
        a * a * segment[0].y + 2.0 * a * t * segment[1].y + t * t * segment[2].y,
      );

      if Self::dist_sq_point_segment(point, &[prev, current]) <= r_sq {
        return true;
      }

      prev = current;
    }

    return false;
  }

  fn check_bezier_cubic_collision(
    point: crate::vector2::Vector2,
    segment: &[crate::vector2::Vector2],
    thick: f32,
  ) -> bool {
    let r = thick * 0.5;

    // Cheap reject: a Bezier curve stays inside the bounding box of its control points
    let min_x = segment[0]
      .x
      .min(segment[1].x)
      .min(segment[2].x)
      .min(segment[3].x)
      - r;
    let max_x = segment[0]
      .x
      .max(segment[1].x)
      .max(segment[2].x)
      .max(segment[3].x)
      + r;
    let min_y = segment[0]
      .y
      .min(segment[1].y)
      .min(segment[2].y)
      .min(segment[3].y)
      - r;
    let max_y = segment[0]
      .y
      .max(segment[1].y)
      .max(segment[2].y)
      .max(segment[3].y)
      + r;
    if point.x < min_x || point.x > max_x || point.y < min_y || point.y > max_y {
      return false;
    }

    // B(t) = ((a*t + b)*t + c)*t + p0  (the Bernstein form expanded into a polynomial: fewer operations per step)
    let a = crate::vector2::Vector2::new(
      -segment[0].x + 3.0 * (segment[1].x - segment[2].x) + segment[3].x,
      -segment[0].y + 3.0 * (segment[1].y - segment[2].y) + segment[3].y,
    );
    let b = crate::vector2::Vector2::new(
      3.0 * (segment[0].x - 2.0 * segment[1].x + segment[2].x),
      3.0 * (segment[0].y - 2.0 * segment[1].y + segment[2].y),
    );
    let c = crate::vector2::Vector2::new(
      3.0 * (segment[1].x - segment[0].x),
      3.0 * (segment[1].y - segment[0].y),
    );

    let r_sq = r * r;
    let mut prev = segment[0];

    for i in 1..=crate::SPLINE_SEGMENT_DIVISIONS {
      // land exactly on the end point, no rounding drift
      let current = if i < crate::SPLINE_SEGMENT_DIVISIONS {
        let t = i as f32 / crate::SPLINE_SEGMENT_DIVISIONS as f32;

        crate::vector2::Vector2::new(
          ((a.x * t + b.x) * t + c.x) * t + segment[0].x,
          ((a.y * t + b.y) * t + c.y) * t + segment[0].y,
        )
      } else {
        segment[3]
      };

      if Self::dist_sq_point_segment(point, &[prev, current]) <= r_sq {
        return true;
      }
      prev = current;
    }

    return false;
  }

  /// Check if point belongs to spline with defined margin in pixels [threshold]
  pub fn contains(&self, point: crate::vector2::Vector2) -> bool {
    match self.spline_type {
      crate::spline_type::SplineType::Linear => {
        if self.points.len() < 2 {
          return false;
        }

        for i in 0..self.points.len() - 1 {
          if Self::check_linear_collision(point, &self.points[i..i + 2], self.thick) {
            return true;
          }
        }
      }
      crate::spline_type::SplineType::Basis => {
        if self.points.len() < 4 {
          return false;
        }

        // Every window of 4 consecutive points shapes one segment, so pointCount - 3 segments
        for i in 0..(self.points.len() - 3) {
          if Self::check_basis_collision(point, &self.points[i..i + 4], self.thick) {
            return true;
          }
        }
      }
      crate::spline_type::SplineType::CatmullRom => {
        if self.points.len() < 4 {
          return false;
        }

        // Segment i goes from points[i + 1] to points[i + 2], so pointCount - 3 segments
        for i in 0..(self.points.len() - 3) {
          if Self::check_catmull_rom_collision(point, &self.points[i..i + 4], self.thick) {
            return true;
          }
        }
      }
      crate::spline_type::SplineType::BezierQuadratic => {
        if self.points.len() < 3 {
          return false;
        }

        // [p1, c2, p3, c4, p5, ...] -> each segment uses 3 points and shares its end with the next one
        for i in (0..(self.points.len() - 2)).step_by(2) {
          if Self::check_bezier_quadratic_collision(point, &self.points[i..i + 3], self.thick) {
            return true;
          }
        }
      }
      crate::spline_type::SplineType::BezierCubic => {
        if self.points.len() < 4 {
          return false;
        }

        // [p1, c2, c3, p4, c5, c6, p7, ...] -> each segment uses 4 points and shares its end with the next one
        for i in (0..(self.points.len() - 3)).step_by(3) {
          if Self::check_bezier_cubic_collision(point, &self.points[i..i + 4], self.thick) {
            return true;
          }
        }
      }
    }

    return false;
  }

  /// Draw spline
  pub fn draw(&self, color: crate::color::Color) {
    match self.spline_type {
      // Draw spline: Linear, minimum 2 points
      crate::spline_type::SplineType::Linear => {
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

      // Draw spline: B-Spline, minimum 4 points
      crate::spline_type::SplineType::Basis => {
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

      // Draw spline: Catmull-Rom, minimum 4 points
      crate::spline_type::SplineType::CatmullRom => {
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

      // Draw spline: Quadratic Bezier, minimum 3 points (1 control point)
      crate::spline_type::SplineType::BezierQuadratic => {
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

      // Draw spline: Cubic Bezier, minimum 4 points (2 control points)
      crate::spline_type::SplineType::BezierCubic => {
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

  /// Draw spline segment
  pub fn draw_spline(&self, color: crate::color::Color) {
    match self.spline_type {
      // Draw spline segment: Linear, 2 points
      crate::spline_type::SplineType::Linear => {
        unsafe {
          crate::ffi::DrawSplineSegmentLinear(self.points[0], self.points[1], self.thick, color)
        };
      }

      // Draw spline segment: B-Spline, 4 points
      crate::spline_type::SplineType::Basis => {
        unsafe {
          crate::ffi::DrawSplineSegmentBasis(
            self.points[0],
            self.points[1],
            self.points[2],
            self.points[3],
            self.thick,
            color,
          )
        };
      }

      // Draw spline segment: Catmull-Rom, 4 points
      crate::spline_type::SplineType::CatmullRom => {
        unsafe {
          crate::ffi::DrawSplineSegmentCatmullRom(
            self.points[0],
            self.points[1],
            self.points[2],
            self.points[3],
            self.thick,
            color,
          )
        };
      }

      // Draw spline segment: Quadratic Bezier, 2 points, 1 control point
      crate::spline_type::SplineType::BezierQuadratic => {
        unsafe {
          crate::ffi::DrawSplineSegmentBezierQuadratic(
            self.points[0],
            self.points[1],
            self.points[2],
            self.thick,
            color,
          )
        };
      }

      // Draw spline segment: Cubic Bezier, 2 points, 2 control points
      crate::spline_type::SplineType::BezierCubic => {
        unsafe {
          crate::ffi::DrawSplineSegmentBezierCubic(
            self.points[0],
            self.points[1],
            self.points[2],
            self.points[3],
            self.thick,
            color,
          )
        };
      }
    }
  }
}
