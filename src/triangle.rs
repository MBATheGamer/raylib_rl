#[derive(Clone)]
/// Triangle struct
pub struct Triangle {
  points: Vec<crate::vector2::Vector2>,
}

impl Triangle {
  /// Triangle constructor
  pub fn new(
    a: crate::vector2::Vector2,
    b: crate::vector2::Vector2,
    c: crate::vector2::Vector2,
  ) -> Triangle {
    return Triangle {
      points: vec![a, b, c],
    };
  }

  /// Add point to triangle
  pub fn push(&mut self, point: crate::vector2::Vector2) {
    self.points.push(point);
  }

  /// Remove last point triangle
  pub fn pop(&mut self) -> Option<crate::vector2::Vector2> {
    if self.points.len() > 3 {
      return self.points.pop();
    } else {
      return None;
    }
  }

  /// Draw a color-filled triangle, counter-clockwise vertex order
  pub fn draw(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawTriangleGradient(
        self.points[0],
        self.points[1],
        self.points[2],
        color,
        color,
        color,
      )
    };
  }

  /// Draw triangle within an image
  pub fn draw_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    unsafe {
      crate::ffi::ImageDrawTriangle(
        &mut dest.raw,
        self.points[0],
        self.points[1],
        self.points[2],
        color,
      )
    };
  }

  /// Draw triangle outline, counter-clockwise vertex order
  pub fn draw_outline(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawTriangleLines(self.points[0], self.points[1], self.points[2], color) };
  }

  /// Draw triangle outline within an image
  pub fn draw_outline_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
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
    unsafe {
      crate::ffi::ImageDrawLine(
        &mut dest.raw,
        self.points[1].x as i32,
        self.points[1].y as i32,
        self.points[2].x as i32,
        self.points[2].y as i32,
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawLine(
        &mut dest.raw,
        self.points[2].x as i32,
        self.points[2].y as i32,
        self.points[0].x as i32,
        self.points[0].y as i32,
        color,
      )
    };
  }

  /// Draw triangle outline with line thickness, counter-clockwise vertex order
  pub fn draw_outline_ex(&self, line_thick: f32, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawTriangleLinesEx(
        self.points[0],
        self.points[1],
        self.points[2],
        line_thick,
        color,
      )
    };
  }

  /// Draw triangle with interpolated colors, counter-clockwise vertex/color order
  pub fn draw_gradient(
    &self,
    c1: crate::color::Color,
    c2: crate::color::Color,
    c3: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawTriangleGradient(self.points[0], self.points[1], self.points[2], c1, c2, c3)
    };
  }

  /// Draw triangle with interpolated colors within an image
  pub fn draw_gradient_to_image(
    &self,
    dest: &mut crate::image::Image,
    c1: crate::color::Color,
    c2: crate::color::Color,
    c3: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawTriangleGradient(
        &mut dest.raw,
        self.points[0],
        self.points[1],
        self.points[2],
        c1,
        c2,
        c3,
      )
    };
  }

  /// Draw a triangle fan defined by points (first vertex is the center)
  pub fn draw_fan(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawTriangleFan(self.points.as_ptr(), self.points.len() as i32, color) };
  }

  /// Draw a triangle fan defined by points within an image (first vertex is the center)
  pub fn draw_fan_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    if self.points.len() >= 3 {
      for i in 1..self.points.len() - 1 {
        unsafe {
          crate::ffi::ImageDrawTriangle(
            &mut dest.raw,
            self.points[0],
            self.points[i],
            self.points[i + 1],
            color,
          )
        };
      }
    }
  }

  /// Draw a triangle strip defined by points
  pub fn draw_strip(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawTriangleStrip(self.points.as_ptr(), self.points.len() as i32, color) };
  }

  /// Draw a triangle strip defined by points within an image
  pub fn draw_strip_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    if self.points.len() >= 3 {
      for i in 2..self.points.len() {
        if i % 2 == 0 {
          unsafe {
            crate::ffi::ImageDrawTriangle(
              &mut dest.raw,
              self.points[i],
              self.points[i - 2],
              self.points[i - 1],
              color,
            )
          };
        } else {
          unsafe {
            crate::ffi::ImageDrawTriangle(
              &mut dest.raw,
              self.points[i],
              self.points[i - 1],
              self.points[i - 2],
              color,
            )
          };
        }
      }
    }
  }
}
