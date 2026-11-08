#[repr(C)]
/// MaterialMap
pub struct MaterialMap {
  /// Material map texture
  texture: crate::texture::Texture,

  /// Material map color
  color: crate::color::Color,

  /// Material map value
  value: f32,
}
