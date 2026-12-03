/// Capsule struct
#[derive(Clone, Copy)]
pub struct Capsule {
  pub(crate) start_pos: crate::vector3::Vector3,
  pub(crate) end_pos: crate::vector3::Vector3,
  pub(crate) radius: f32,
  pub(crate) rings: i32,
  pub(crate) slices: i32,
}
