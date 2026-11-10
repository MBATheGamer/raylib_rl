#[repr(C)]
/// MaterialMap
#[derive(Clone, Copy)]
pub struct MaterialMap {
  /// Material map texture
  texture: crate::ffi::Texture,

  /// Material map color
  color: crate::color::Color,

  /// Material map value
  value: f32,
}
