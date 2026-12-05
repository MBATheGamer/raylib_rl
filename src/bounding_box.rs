use crate::vector3::Vector3;

#[repr(C)]
// BoundingBox
#[derive(Clone, Copy)]
pub struct BoundingBox {
  /// Minimum vertex box-corner
  pub(crate) min: Vector3,

  /// Maximum vertex box-corner
  pub(crate) max: Vector3,
}

impl BoundingBox {
  /// BoundingBox constructor
  pub fn new(min: Vector3, max: Vector3) -> BoundingBox {
    return BoundingBox { min, max };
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
  pub fn intersects_with_sphere(self, sphere: crate::sphere::Sphere) -> bool {
    let closest_point = crate::vector3::Vector3::new(
      sphere.center_pos.x.clamp(self.min.x, self.max.x),
      sphere.center_pos.y.clamp(self.min.y, self.max.y),
      sphere.center_pos.z.clamp(self.min.z, self.max.z),
    );

    if sphere.center_pos.distance_sqr(closest_point) <= sphere.radius * sphere.radius {
      return true;
    }

    return false;
  }
}
