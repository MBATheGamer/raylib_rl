#[repr(i32)]
/// Matrix modes (equivalent to OpenGL)
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum MatrixMode {
  /// GL_MODELVIEW
  Modelview = 0x1700,

  /// GL_PROJECTION
  Projection = 0x1701,

  /// GL_TEXTURE
  Texture = 0x1702,
}
