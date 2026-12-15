#[repr(i32)]
/// Shader attribute data types
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum ShaderAttributeDataType {
  /// Shader attribute type: float
  Float = 0,

  /// Shader attribute type: vec2 (2 float)
  Vec2,

  /// Shader attribute type: vec3 (3 float)
  Vec3,

  /// Shader attribute type: vec4 (4 float)
  Vec4,
}
