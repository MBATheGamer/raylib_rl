#[repr(C)]
/// Material, includes shader and maps
pub struct Material {
  /// Material shader
  shader: crate::shader::Shader,

  /// Material maps array (MAX_MATERIAL_MAPS)
  maps: *mut crate::material_map::MaterialMap,

  /// Material generic parameters (if required)
  params: [f32; 4],
}
