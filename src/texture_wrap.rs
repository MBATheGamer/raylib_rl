#[repr(i32)]
/// Texture parameters: wrap mode
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum TextureWrap {
  /// Repeats texture in tiled mode
  Repeat = 0,

  /// Clamps texture to edge pixel in tiled mode
  Clamp,

  /// Mirrors and repeats the texture in tiled mode
  MirrorRepeat,

  /// Mirrors and clamps to border the texture in tiled mode
  MirrorClamp,
}
