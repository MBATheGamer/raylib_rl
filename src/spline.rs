use crate::vector2::Vector2;

#[derive(Clone)]
pub struct Spline {
  points: Vec<Vector2>,
  thick: f32,
}
