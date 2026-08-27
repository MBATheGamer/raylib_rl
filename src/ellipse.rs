use crate::vector2::Vector2;

pub struct Ellipse {
  pub center: Vector2,
  pub radius: Vector2,
}

impl Ellipse {
  pub fn new(center: Vector2, radius: Vector2) -> Self {
    Self { center, radius }
  }
}
