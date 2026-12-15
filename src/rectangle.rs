#[repr(C)]
/// Rectangle, 4 components
#[derive(Clone, Copy, Default)]
pub struct Rectangle {
  /// Rectangle top-left corner position x
  pub x: std::ffi::c_float,

  /// Rectangle top-left corner position y
  pub y: std::ffi::c_float,

  /// Rectangle width
  pub width: std::ffi::c_float,

  /// Rectangle height
  pub height: std::ffi::c_float,
}

impl Rectangle {
  /// Rectangle constructor
  pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Rectangle {
    return Rectangle {
      x,
      y,
      width,
      height,
    };
  }

  /// Check if point is inside rectangle
  pub fn contains(&self, point: crate::vector2::Vector2) -> bool {
    return (point.x >= self.x)
      && (point.x < (self.x + self.width))
      && (point.y >= self.y)
      && (point.y < (self.y + self.height));
  }

  /// Check collision between two rectangles
  pub fn intersects(&self, other: Rectangle) -> bool {
    return (self.x < (other.x + other.width) && (self.x + self.width) > other.x)
      && (self.y < (other.y + other.height) && (self.y + self.height) > other.y);
  }

  /// Check collision between circle and rectangle
  pub fn intersects_with_circle(&self, other: crate::circle::Circle) -> bool {
    let rec_center_x = self.x + self.width / 2.0;
    let rec_center_y = self.y + self.height / 2.0;

    let dx = (other.center.x - rec_center_x).abs();
    let dy = (other.center.y - rec_center_y).abs();

    if (dx <= (self.width / 2.0 + other.radius)) && (dy <= (self.height / 2.0 + other.radius)) {
      if dx <= (self.width / 2.0) || dy <= (self.height / 2.0) {
        return true;
      } else {
        let corner_distance_sq = (dx - self.width / 2.0) * (dx - self.width / 2.0)
          + (dy - self.height / 2.0) * (dy - self.height / 2.0);

        return corner_distance_sq <= (other.radius * other.radius);
      }
    }

    return false;
  }

  /// Get collision rectangle for two rectangles collision
  pub fn intersection(&self, other: Rectangle) -> Rectangle {
    let left = if self.x > other.x { self.x } else { other.x };
    let right1 = self.x + self.width;
    let right2 = other.x + other.width;
    let right = if right1 < right2 { right1 } else { right2 };
    let top = if self.y > other.y { self.y } else { other.y };
    let bottom1 = self.y + self.height;
    let bottom2 = other.y + other.height;
    let bottom = if bottom1 < bottom2 { bottom1 } else { bottom2 };

    if (left < right) && (top < bottom) {
      return Rectangle {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
      };
    }

    return Rectangle {
      x: 0.0,
      y: 0.0,
      width: 0.0,
      height: 0.0,
    };
  }

  /// Draw a color-filled rectangle
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRectanglePro(*self, crate::vector2::Vector2::zero(), 0.0, color) };
  }

  /// Draw rectangle within an image
  pub fn draw_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    unsafe { crate::ffi::ImageDrawRectangleRec(&mut dest.raw, *self, color) };
  }

  /// Draw a vertical-gradient-filled rectangle
  pub fn draw_gradient_v(&self, top: crate::color::Color, bottom: crate::color::Color) {
    unsafe { crate::ffi::DrawRectangleGradientEx(*self, top, bottom, bottom, top) };
  }

  /// Draw a horizontal-gradient-filled rectangle
  pub fn draw_gradient_h(&self, left: crate::color::Color, right: crate::color::Color) {
    unsafe { crate::ffi::DrawRectangleGradientEx(*self, left, left, right, right) };
  }

  /// Draw a gradient-filled rectangle with custom vertex colors, counter-clockwise color order
  pub fn draw_gradient_ex(
    &self,
    top_left: crate::color::Color,
    bottom_left: crate::color::Color,
    bottom_right: crate::color::Color,
    top_right: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawRectangleGradientEx(*self, top_left, bottom_left, bottom_right, top_right)
    };
  }

  /// Draw rectangle with gradient colors within an image, counter-clockwise color order
  pub fn draw_gradient_to_image_ex(
    self,
    dest: &mut crate::image::Image,
    colors: &[crate::color::Color],
  ) {
    if colors.len() == 2 || colors.len() == 4 {
      unsafe {
        crate::ffi::ImageDrawRectangleGradientEx(
          &mut dest.raw,
          self,
          colors[0],
          colors[1],
          colors[2],
          colors[4],
        )
      };
    }
  }

  /// Draw rectangle outline
  pub fn draw_outline(&self, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawRectangleLines(
        self.x as i32,
        self.y as i32,
        self.width as i32,
        self.height as i32,
        color,
      )
    };
  }

  /// Draw rectangle lines within an image
  pub fn draw_outline_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    self.draw_outline_to_image_ex(dest, 1.0, color);
  }

  /// Draw rectangle outline with line thickness
  pub fn draw_outline_ex(&self, line_thick: f32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRectangleLinesEx(*self, line_thick, color) };
  }

  /// Draw rectangle lines within an image with line thickness
  pub fn draw_outline_to_image_ex(
    &self,
    dest: &mut crate::image::Image,
    thick: f32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut dest.raw,
        crate::rectangle::Rectangle {
          x: self.x,
          y: self.y,
          width: self.width,
          height: thick,
        },
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut dest.raw,
        crate::rectangle::Rectangle {
          x: self.x,
          y: self.y + thick,
          width: thick,
          height: self.height - thick * 2.0,
        },
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut dest.raw,
        crate::rectangle::Rectangle {
          x: self.x + self.width - thick,
          y: self.y + thick,
          width: thick,
          height: self.height - thick * 2.0,
        },
        color,
      )
    };
    unsafe {
      crate::ffi::ImageDrawRectangleRec(
        &mut dest.raw,
        crate::rectangle::Rectangle {
          x: self.x,
          y: self.y + self.height - thick,
          width: self.width,
          height: thick,
        },
        color,
      )
    };
  }

  /// Draw rectangle with rounded edges
  pub fn draw_rounded(&self, roundness: f32, segments: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRectangleRounded(*self, roundness, segments, color) };
  }

  /// Draw rectangle lines with rounded edges
  pub fn draw_rounded_outline(&self, roundness: f32, segments: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawRectangleRoundedLines(*self, roundness, segments, color) };
  }

  /// Draw rectangle lines with rounded edges outline and line thickness
  pub fn draw_rounded_outline_ex(
    &self,
    roundness: f32,
    segments: i32,
    line_thick: f32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawRectangleRoundedLinesEx(*self, roundness, segments, line_thick, color)
    };
  }

  /// Draw a color-filled rectangle with pro parameters
  pub fn draw_pro(
    &self,
    origin: crate::vector2::Vector2,
    rotation: f32,
    color: crate::color::Color,
  ) {
    unsafe { crate::ffi::DrawRectanglePro(*self, origin, rotation, color) };
  }

  /// Draw a color-filled rectangle with pro parameters within and image
  pub fn draw_to_image_pro(
    &self,
    dest: &mut crate::image::Image,
    origin: crate::vector2::Vector2,
    rotation: f32,
    color: crate::color::Color,
  ) {
    unsafe { crate::ffi::ImageDrawRectanglePro(&mut dest.raw, *self, origin, rotation, color) };
  }
}
