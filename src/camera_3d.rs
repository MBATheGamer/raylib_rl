use crate::{camera_projection::CameraProjection, vector3::Vector3};

#[repr(C)]
pub struct Camera3D {
  pub position: Vector3,
  pub target: Vector3,
  pub up: Vector3,
  pub fovy: f32,
  pub projection: CameraProjection,
}
