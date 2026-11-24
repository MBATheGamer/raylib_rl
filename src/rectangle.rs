use crate::{circle::Circle, color::Color, vector2::Vector2};

#[repr(C)]
#[derive(Clone, Copy, Default)]
/// Rectangle, 4 components
pub struct Rectangle {
  /// Rectangle top-left corner position x
  pub x: f32,

  /// Rectangle top-left corner position y
  pub y: f32,

  /// Rectangle width
  pub width: f32,

  /// Rectangle height
  pub height: f32,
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
  pub fn contains(&self, point: Vector2) -> bool {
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
  pub fn intersects_with_circle(&self, other: Circle) -> bool {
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

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawRectanglePro(*self, Vector2::zero(), 0.0, color) };
  }

  pub fn draw_gradient_v(&self, top: Color, bottom: Color) {
    unsafe { crate::ffi::DrawRectangleGradientEx(*self, top, bottom, bottom, top) };
  }

  pub fn draw_gradient_h(&self, left: Color, right: Color) {
    unsafe { crate::ffi::DrawRectangleGradientEx(*self, left, left, right, right) };
  }

  pub fn draw_gradient_ex(
    &self,
    top_left: Color,
    bottom_left: Color,
    bottom_right: Color,
    top_right: Color,
  ) {
    unsafe {
      crate::ffi::DrawRectangleGradientEx(*self, top_left, bottom_left, bottom_right, top_right)
    };
  }

  pub fn draw_border(&self, color: Color) {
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

  pub fn draw_border_ex(&self, line_thick: f32, color: Color) {
    unsafe { crate::ffi::DrawRectangleLinesEx(*self, line_thick, color) };
  }

  pub fn draw_rounded(&self, roundness: f32, segments: i32, color: Color) {
    unsafe { crate::ffi::DrawRectangleRounded(*self, roundness, segments, color) };
  }

  pub fn draw_rounded_border(&self, roundness: f32, segments: i32, color: Color) {
    unsafe { crate::ffi::DrawRectangleRoundedLines(*self, roundness, segments, color) };
  }

  pub fn draw_rounded_border_ex(
    &self,
    roundness: f32,
    segments: i32,
    line_thick: f32,
    color: Color,
  ) {
    unsafe {
      crate::ffi::DrawRectangleRoundedLinesEx(*self, roundness, segments, line_thick, color)
    };
  }

  pub fn draw_pro(&self, origin: Vector2, rotation: f32, color: Color) {
    unsafe { crate::ffi::DrawRectanglePro(*self, origin, rotation, color) };
  }
}
