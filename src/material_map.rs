#[repr(C)]
/// MaterialMap struct
#[derive(Clone, Copy)]
pub struct MaterialMap {
  /// Material map texture
  pub(crate) texture: crate::ffi::Texture,

  /// Material map color
  pub(crate) color: crate::color::Color,

  /// Material map value
  pub(crate) value: std::ffi::c_float,
}

impl MaterialMap {
  /// Set texture of material map
  pub fn set_texture(&mut self, texture: &crate::texture::Texture) {
    self.texture = texture.raw;
  }

  /// Set material map color
  pub fn set_color(&mut self, color: crate::color::Color) {
    self.color = color;
  }
}
