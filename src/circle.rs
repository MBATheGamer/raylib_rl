/// Circle struct
#[derive(Clone, Copy)]
pub struct Circle {
  pub center: crate::vector2::Vector2,
  pub radius: f32,
}

impl Circle {
  /// Circle constructor
  pub const fn new(center: crate::vector2::Vector2, radius: f32) -> Circle {
    return Circle { center, radius };
  }

  /// Check if point is inside circle
  pub fn contains(&self, point: crate::vector2::Vector2) -> bool {
    let distance_squared = (point.x - self.center.x) * (point.x - self.center.x)
      + (point.y - self.center.y) * (point.y - self.center.y);

    if distance_squared <= self.radius * self.radius {
      return true;
    }

    return false;
  }

  /// Check collision between two circles
  pub fn intersects(&self, other: Circle) -> bool {
    let dx = other.center.x - self.center.x; // X distance between centers
    let dy = other.center.y - self.center.y; // Y distance between centers

    let distance_squared = dx * dx + dy * dy; // Distance between centers squared
    let radius_sum = self.radius + other.radius;

    return distance_squared <= (radius_sum * radius_sum);
  }

  /// Check collision between circle and rectangle
  pub fn intersects_with_rect(&self, other: crate::rectangle::Rectangle) -> bool {
    let rec_center_x = other.x + other.width / 2.0;
    let rec_center_y = other.y + other.height / 2.0;

    let dx = (self.center.x - rec_center_x).abs();
    let dy = (self.center.y - rec_center_y).abs();

    if (dx <= (other.width / 2.0 + self.radius)) && (dy <= (other.height / 2.0 + self.radius)) {
      if dx <= (other.width / 2.0) || dy <= (other.height / 2.0) {
        return true;
      } else {
        let corner_distance_sq = (dx - other.width / 2.0) * (dx - other.width / 2.0)
          + (dy - other.height / 2.0) * (dy - other.height / 2.0);

        return corner_distance_sq <= (self.radius * self.radius);
      }
    }

    return false;
  }

  /// Draw a color-filled circle
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawCircleSector(self.center, self.radius, 0.0, 360.0, 36, color) };
  }

  /// Draw a filled circle within an image
  pub fn draw_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    unsafe {
      crate::ffi::ImageDrawCircle(
        &mut dest.raw,
        self.center.x as i32,
        self.center.y as i32,
        self.radius as i32,
        color,
      )
    };
  }

  /// Draw a gradient-filled circle
  pub fn draw_gradient(&self, inner: crate::color::Color, outer: crate::color::Color) {
    unsafe { crate::ffi::DrawCircleGradient(self.center, self.radius, inner, outer) };
  }

  /// Draw a gradient-filled circle within an image
  pub fn draw_gradient_to_image(
    &self,
    dest: &mut crate::image::Image,
    inner: crate::color::Color,
    outer: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::ImageDrawCircleGradient(&mut dest.raw, self.center, self.radius, inner, outer)
    };
  }

  /// Draw a piece of a circle
  pub fn draw_sector(
    &self,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawCircleSector(
        self.center,
        self.radius,
        start_angle,
        end_angle,
        segments,
        color,
      )
    };
  }

  /// Draw circle sector outline
  pub fn draw_sector_outline(
    &self,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawCircleSectorLines(
        self.center,
        self.radius,
        start_angle,
        end_angle,
        segments,
        color,
      )
    };
  }

  /// Draw circle sector outline with thickness
  pub fn draw_sector_outline_ex(
    &self,
    start_angle: f32,
    end_angle: f32,
    segments: i32,
    thick: f32,
    color: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawCircleSectorLinesEx(
        self.center,
        self.radius,
        start_angle,
        end_angle,
        segments,
        thick,
        color,
      )
    };
  }

  /// Draw circle outline
  pub fn draw_outline(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawCircleLinesV(self.center, self.radius, color) };
  }

  /// Draw circle outline within an image
  pub fn draw_outline_to_image(&self, dest: &mut crate::image::Image, color: crate::color::Color) {
    unsafe {
      crate::ffi::ImageDrawCircleLines(
        &mut dest.raw,
        self.center.x as i32,
        self.center.y as i32,
        self.radius as i32,
        color,
      )
    };
  }

  /// Draw circle outline with line thickness
  pub fn draw_outline_ex(&self, thick: f32, color: crate::color::Color) {
    unsafe {
      crate::ffi::DrawRing(
        self.center,
        self.radius - thick,
        self.radius,
        0.0,
        360.0,
        36,
        color,
      );
    }
  }
}
