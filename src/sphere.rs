/// Sphere struct
#[derive(Clone, Copy)]
pub struct Sphere {
  pub(crate) center_pos: crate::vector3::Vector3,
  pub(crate) radius: f32,
}

impl Sphere {
  /// Sphere constructor
  pub const fn new(center_pos: crate::vector3::Vector3, radius: f32) -> Sphere {
    return Sphere { center_pos, radius };
  }

  pub fn intersects_with_sphere(self, other: Sphere) -> bool {
    // Check for distances squared to avoid sqrtf()
    let rad_sum = self.radius + other.radius;

    if self.center_pos.distance_sqr(other.center_pos) <= rad_sum * rad_sum {
      return true;
    }

    return false;
  }

  /// Check collision between box and sphere
  pub fn intersects_with_box(self, other: crate::bounding_box::BoundingBox) -> bool {
    let closest_point = crate::vector3::Vector3::new(
      self.center_pos.x.clamp(other.min.x, other.max.x),
      self.center_pos.y.clamp(other.min.y, other.max.y),
      self.center_pos.z.clamp(other.min.z, other.max.z),
    );

    if self.center_pos.distance_sqr(closest_point) <= self.radius * self.radius {
      return true;
    }

    return false;
  }

  /// Draw sphere
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawSphereEx(self.center_pos, self.radius, 16, 16, color) };
  }

  /// Draw sphere with defined rings and slices
  pub fn draw_ex(&self, rings: i32, slices: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawSphereEx(self.center_pos, self.radius, rings, slices, color) };
  }

  /// Draw sphere wires
  pub fn draw_wires(&self, rings: i32, slices: i32, color: crate::color::Color) {
    unsafe { crate::ffi::DrawSphereWires(self.center_pos, self.radius, rings, slices, color) };
  }
}
