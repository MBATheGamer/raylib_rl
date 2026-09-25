use crate::{circle::Circle, color::Color, vector2::Vector2};

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Rectangle {
  pub x: f32,
  pub y: f32,
  pub width: f32,
  pub height: f32,
}

impl Rectangle {
  pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
    return Self {
      x,
      y,
      width,
      height,
    };
  }

  pub fn contains(&self, point: Vector2) -> bool {
    return unsafe { crate::ffi::CheckCollisionPointRec(point, *self) };
  }

  pub fn intersects(&self, other: Rectangle) -> bool {
    unsafe { crate::ffi::CheckCollisionRecs(*self, other) }
  }

  pub fn intersects_with_circle(&self, other: Circle) -> bool {
    unsafe { crate::ffi::CheckCollisionCircleRec(other.center, other.radius, *self) }
  }

  pub fn intersection(&self, other_rect: Rectangle) -> Rectangle {
    unsafe { crate::ffi::GetCollisionRec(*self, other_rect) }
  }

  pub fn draw(&self, color: Color) {
    unsafe { crate::ffi::DrawRectangleRec(*self, color) };
  }

  pub fn draw_gradient_v(&self, top: Color, bottom: Color) {
    unsafe {
      crate::ffi::DrawRectangleGradientV(
        self.x as i32,
        self.y as i32,
        self.width as i32,
        self.height as i32,
        top,
        bottom,
      );
    };
  }

  pub fn draw_gradient_h(&self, left: Color, right: Color) {
    unsafe {
      crate::ffi::DrawRectangleGradientH(
        self.x as i32,
        self.y as i32,
        self.width as i32,
        self.height as i32,
        left,
        right,
      );
    };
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
      );
    };
  }

  pub fn draw_border_ex(&self, line_thick: f32, color: Color) {
    unsafe {
      crate::ffi::DrawRectangleLinesEx(*self, line_thick, color);
    };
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
    unsafe { crate::ffi::DrawRectanglePro(*self, origin, rotation, color) }
  }
}
