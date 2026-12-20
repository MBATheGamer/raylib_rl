#[repr(C)]
/// BoundingBox
#[derive(Clone, Copy)]
pub struct BoundingBox {
  /// Minimum vertex box-corner
  pub(crate) min: crate::vector3::Vector3,

  /// Maximum vertex box-corner
  pub(crate) max: crate::vector3::Vector3,
}

impl BoundingBox {
  /// BoundingBox constructor
  pub fn new(min: crate::vector3::Vector3, max: crate::vector3::Vector3) -> BoundingBox {
    return BoundingBox { min, max };
  }

  /// Get minimum vertex box-corner
  pub fn min(&self) -> crate::vector3::Vector3 {
    return self.min;
  }

  /// Get maximum vertex box-corner
  pub fn max(&self) -> crate::vector3::Vector3 {
    return self.max;
  }

  /// Check collision between two bounding boxes
  pub fn intersects_with_box(self, box2: BoundingBox) -> bool {
    if self.max.x >= box2.min.x && self.min.x <= box2.max.x {
      if self.max.y < box2.min.y
        || self.min.y > box2.max.y
        || self.max.z < box2.min.z
        || self.min.z > box2.max.z
      {
        return false;
      }
    } else {
      return false;
    }

    return true;
  }

  /// Check collision between box and sphere
  pub fn intersects_with_sphere(self, other: crate::sphere::Sphere) -> bool {
    let closest_point = crate::vector3::Vector3::new(
      other.center_pos.x.clamp(self.min.x, self.max.x),
      other.center_pos.y.clamp(self.min.y, self.max.y),
      other.center_pos.z.clamp(self.min.z, self.max.z),
    );

    if other.center_pos.distance_sqr(closest_point) <= other.radius * other.radius {
      return true;
    }

    return false;
  }

  /// Draw bounding box (wires)
  pub fn draw(&self, color: crate::color::Color) {
    unsafe { crate::ffi::DrawBoundingBox(*self, color) };
  }
}
