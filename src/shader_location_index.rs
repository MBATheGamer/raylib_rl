#[repr(i32)]
/// Shader location index
#[derive(Clone, Copy, PartialEq, PartialOrd)]
/// NOTE: Some locations are tried to be set automatically on shader loading, but only if default attributes/uniforms names are found
pub enum ShaderLocationIndex {
  /// Shader location: vertex attribute: position
  VertexPosition = 0,

  /// Shader location: vertex attribute: texcoord01
  VertexTexcoord01,

  /// Shader location: vertex attribute: texcoord02
  VertexTexcoord02,

  /// Shader location: vertex attribute: normal
  VertexNormal,

  /// Shader location: vertex attribute: tangent
  VertexTangent,

  /// Shader location: vertex attribute: color
  VertexColor,

  /// Shader location: matrix uniform: model-view-projection
  MatrixMvp,

  /// Shader location: matrix uniform: view (camera transform)
  MatrixView,

  /// Shader location: matrix uniform: projection
  MatrixProjection,

  /// Shader location: matrix uniform: model (transform)
  MatrixModel,

  /// Shader location: matrix uniform: normal
  MatrixNormal,

  /// Shader location: vector uniform: view
  VectorView,

  /// Shader location: vector uniform: diffuse color
  ColorDiffuse,

  /// Shader location: vector uniform: specular color
  ColorSpecular,

  /// Shader location: vector uniform: ambient color
  ColorAmbient,

  /// Shader location: sampler2d texture: albedo (same as: MapDiffuse)
  MapAlbedo,

  /// Shader location: sampler2d texture: metalness (same as: MapSpecular)
  MapMetalness,

  /// Shader location: sampler2d texture: normal
  MapNormal,

  /// Shader location: sampler2d texture: roughness
  MapRoughness,

  /// Shader location: sampler2d texture: occlusion
  MapOcclusion,

  /// Shader location: sampler2d texture: emission
  MapEmission,

  /// Shader location: sampler2d texture: heightmap
  MapHeight,

  /// Shader location: samplerCube texture: cubemap
  MapCubemap,

  /// Shader location: samplerCube texture: irradiance
  MapIrradiance,

  /// Shader location: samplerCube texture: prefilter
  MapPrefilter,

  /// Shader location: sampler2d texture: brdf
  MapBrdf,

  /// Shader location: vertex attribute: bone indices
  VertexBoneids,

  /// Shader location: vertex attribute: bone weights
  VertexBoneweights,

  /// Shader location: matrix attribute: bone transforms (animation)
  MatrixBonetransforms,

  /// Shader location: vertex attribute: instance transforms
  VertexInstancetransform,
}
