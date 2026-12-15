#[repr(i32)]
/// GL Shader type
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum GlShader {
  /// GL_FRAGMENT_SHADER
  Fragment = 0x8B30,

  /// GL_VERTEX_SHADER
  Vertex = 0x8B31,

  /// GL_COMPUTE_SHADER
  Compute = 0x91B9,
}
