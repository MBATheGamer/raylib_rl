use crate::vector2::Vector2;

#[derive(Clone)]
pub struct Spline {
  points: Vec<Vector2>,
  thick: f32,
}

impl Spline {
  pub fn new(points: &[Vector2], thick: f32) -> Self {
    Self {
      points: points.to_vec(),
      thick,
    }
  }

  pub fn push(&mut self, point: Vector2) {
    self.points.push(point);
  }

  pub fn pop(&mut self) {
    self.points.pop();
  }
}
