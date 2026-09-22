#[repr(i32)]
pub enum FontType {
  /// Default font generation, anti-aliased
  Default = 0,

  /// Bitmap font generation, no anti-aliasing
  Bitmap,

  /// SDF font generation, requires external shader
  SDF,
}
