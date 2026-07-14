use crate::vector2::Vector2;

#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Camera2D {
  pub offset: Vector2<f32>,
  pub target: Vector2<f32>,
  pub rotation: f32,
  pub zoom: f32,
}
