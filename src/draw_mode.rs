#[repr(i32)]
/// Primitive assembly draw modes
pub enum DrawMode {
  /// GL_LINES
  Lines = 0x0001,

  /// GL_TRIANGLES
  Triangles = 0x0004,

  /// GL_QUADS
  Quads = 0x0007,
}
