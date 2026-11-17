#[repr(i32)]
/// Shader uniform data type
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum ShaderUniformDataType {
  /// Shader uniform type: float
  Float = 0,

  /// Shader uniform type: vec2 (2 float)
  Vec2,

  /// Shader uniform type: vec3 (3 float)
  Vec3,

  /// Shader uniform type: vec4 (4 float)
  Vec4,

  /// Shader uniform type: int
  Int,

  /// Shader uniform type: ivec2 (2 int)
  Ivec2,

  /// Shader uniform type: ivec3 (3 int)
  Ivec3,

  /// Shader uniform type: ivec4 (4 int)
  Ivec4,

  /// Shader uniform type: unsigned int
  Uint,

  /// Shader uniform type: uivec2 (2 unsigned int)
  Uivec2,

  /// Shader uniform type: uivec3 (3 unsigned int)
  Uivec3,

  /// Shader uniform type: uivec4 (4 unsigned int)
  Uivec4,

  /// Shader uniform type: sampler2d
  Sampler2D,
}
