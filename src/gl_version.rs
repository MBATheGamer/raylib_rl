#[repr(i32)]
/// OpenGL version
#[derive(Clone, Copy, PartialEq)]
pub enum GlVersion {
  /// Software rendering
  OpenglSoftware = 0,

  /// OpenGL 1.1
  Opengl11,

  /// OpenGL 2.1 (GLSL 120)
  Opengl21,

  /// OpenGL 3.3 (GLSL 330)
  Opengl33,

  /// OpenGL 4.3 (using GLSL 330)
  Opengl43,

  /// OpenGL ES 2.0 (GLSL 100)
  OpenglEs20,

  /// OpenGL ES 3.0 (GLSL 300 es)
  OpenglEs30,
}
