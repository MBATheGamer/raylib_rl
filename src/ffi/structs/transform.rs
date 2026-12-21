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

impl Transform {
  /// Get translation
  pub fn translation(&self) -> crate::vector3::Vector3 {
    return self.translation;
  }

  /// Get rotation
  pub fn rotation(&self) -> crate::quaternion::Quaternion {
    return self.rotation;
  }

  /// Get scale
  pub fn scale(&self) -> crate::vector3::Vector3 {
    return self.scale;
  }
}
