#[repr(C)]
#[derive(Clone, Copy)]
/// Transform, vertex transformation data
pub struct Transform {
  /// Translation
  translation: crate::vector3::Vector3,

  /// Rotation
  rotation: crate::quaternion::Quaternion,

  /// Scale
  scale: crate::vector3::Vector3,
}
