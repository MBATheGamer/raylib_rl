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
