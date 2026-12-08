/// Line struct
#[derive(Clone)]
pub struct Line {
  pub(crate) points: Vec<crate::vector2::Vector2>,
}

impl Line {
  /// Line constructor
  pub fn new(start_pos: crate::vector2::Vector2, end_pos: crate::vector2::Vector2) -> Line {
    return Line {
      points: vec![start_pos, end_pos],
    };
  }

  /// Check if point belongs to line created between two points [p1] and [p2] with defined margin in pixels [threshold]
  pub fn contains(&self, point: crate::vector2::Vector2, threshold: i32) -> bool {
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

  /// Draw a line
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawLineV(self.points[0], self.points[1], color) };
  }

  /// Draw line within an image
  pub fn draw_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    if self.points.len() > 1 {
      unsafe {
        crate::ffi::ImageDrawLine(
          &mut dest.raw,
          self.points[0].x as i32,
          self.points[0].y as i32,
          self.points[1].x as i32,
          self.points[1].y as i32,
          color,
        )
      };
    }
  }

  /// Draw a line (using triangles/quads)
  pub fn draw_ex(&self, thick: f32, color: crate::color::Color) {
    let delta = crate::vector2::Vector2::new(
      self.points[1].x - self.points[0].x,
      self.points[1].y - self.points[0].y,
    );
    let length = (delta.x * delta.x + delta.y * delta.y).sqrt();

    if length > 0.0 && thick > 0.0 {
      let scale = thick / (2.0 * length);

      let radius = crate::vector2::Vector2::new(-scale * delta.y, scale * delta.x);
      let strip = [
        crate::vector2::Vector2::new(self.points[0].x - radius.x, self.points[0].y - radius.y),
        crate::vector2::Vector2::new(self.points[0].x + radius.x, self.points[0].y + radius.y),
        crate::vector2::Vector2::new(self.points[1].x - radius.x, self.points[1].y - radius.y),
        crate::vector2::Vector2::new(self.points[1].x + radius.x, self.points[1].y + radius.y),
      ];

      unsafe { crate::ffi::DrawTriangleStrip(strip.as_ptr(), 4, color) }
    }
  }

  /// Draw a line defining thickness within an image
  pub fn draw_to_image_ex(
    &self,
    dest: &mut crate::image::Image,
    thick: i32,
    color: crate::color::Color,
  ) {
    if self.points.len() > 1 {
      unsafe {
        crate::ffi::ImageDrawLineEx(&mut dest.raw, self.points[0], self.points[1], thick, color)
      };
    }
  }

  /// Add point to line
  pub fn push(&mut self, point: crate::vector2::Vector2) {
    self.points.push(point);
  }

  /// Remove point from line
  pub fn pop(&mut self) -> Option<crate::vector2::Vector2> {
    return self.points.pop();
  }

  /// Draw lines sequence (using gl lines)
  pub fn draw_strip(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawLineStrip(self.points.as_ptr(), self.points.len() as i32, color) }
  }

  /// Draw a lines sequence within an image
  pub fn draw_to_image_strip(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    for i in 0..self.points.len() - 1 {
      unsafe {
        crate::ffi::ImageDrawLine(
          &mut dest.raw,
          self.points[i].x as i32,
          self.points[i].y as i32,
          self.points[i + 1].x as i32,
          self.points[i + 1].y as i32,
          color,
        )
      };
    }
  }

  /// Draw line segment cubic-bezier in-out interpolation
  pub fn draw_bezier(&self, thick: f32, color: crate::color::Color) {
    let mut previous = self.points[0];
    let mut current = crate::vector2::Vector2::zero();

    let mut points = [crate::vector2::Vector2::zero(); 2 * crate::SPLINE_SEGMENT_DIVISIONS + 2];

    for i in 1..crate::SPLINE_SEGMENT_DIVISIONS {
      // Cubic easing in-out
      // NOTE: Easing is calculated only for y position value
      current.y = Self::ease_cubic_in_out(
        i as f32,
        self.points[0].y,
        self.points[1].y - self.points[0].y,
        crate::SPLINE_SEGMENT_DIVISIONS as f32,
      );
      current.x =
        previous.x + (self.points[1].x - self.points[0].x) / crate::SPLINE_SEGMENT_DIVISIONS as f32;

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
        (2 * crate::SPLINE_SEGMENT_DIVISIONS + 2) as i32,
        color,
      )
    };
  }

  /// Draw a dashed line
  pub fn draw_dashed(&self, dash_size: i32, space_size: i32, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawLineDashed(self.points[0], self.points[1], dash_size, space_size, color)
    };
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
