#[repr(i32)]
/// Material map index
#[derive(Clone, Copy, PartialEq, PartialOrd)]
pub enum MaterialMapIndex {
  /// Albedo material (same as: Diffuse)
  Albedo = 0,

  /// Metalness material (same as: Specular)
  Metalness,

  /// Normal material
  Normal,

  /// Roughness material
  Roughness,

  /// Ambient occlusion material
  Occlusion,

  /// Emission material
  Emission,

  /// Heightmap material
  Height,

  /// Cubemap material (NOTE: Uses GL_TEXTURE_CUBE_MAP)
  Cubemap,

  /// Irradiance material (NOTE: Uses GL_TEXTURE_CUBE_MAP)
  Irradiance,

  /// Prefilter material (NOTE: Uses GL_TEXTURE_CUBE_MAP)
  Prefilter,

  /// Brdf material
  Brdf,
}
