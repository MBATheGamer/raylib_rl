#[repr(i32)]
/// Texture parameters: filter mode
#[derive(Clone, Copy, PartialEq, PartialOrd)]
/// NOTE 1: Filtering considers mipmaps if available in the texture
/// NOTE 2: Filter is accordingly set for minification and magnification
pub enum TextureFilter {
  /// No filter, just pixel approximation
  Point = 0,

  /// Linear filtering
  Bilinear,

  /// Trilinear filtering (linear with mipmaps)
  Trilinear,

  /// Anisotropic filtering 4x
  Anisotropic4x,

  /// Anisotropic filtering 8x
  Anisotropic8x,

  /// Anisotropic filtering 16x
  Anisotropic16x,
}
