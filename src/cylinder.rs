/// Cylinder struct
#[derive(Clone, Copy)]
pub struct Cylinder {
  pub(crate) position: crate::vector3::Vector3,
  pub(crate) top_radius: f32,
  pub(crate) bottom_radius: f32,
  pub(crate) sides: i32,
}
