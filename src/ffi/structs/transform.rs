#[repr(C)]
#[derive(Clone, Copy)]
/// Transform, vertex transformation data
pub struct Transform {
  /// Translation
  pub(crate) translation: crate::vector3::Vector3,

  /// Rotation
  pub(crate) rotation: crate::quaternion::Quaternion,

  /// Scale
  pub(crate) scale: crate::vector3::Vector3,
}
