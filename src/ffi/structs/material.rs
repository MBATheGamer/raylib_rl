#[repr(C)]
/// Material, includes shader and maps
#[derive(Clone, Copy)]
pub struct Material {
  /// Material shader
  shader: super::Shader,

  /// Material maps array (MAX_MATERIAL_MAPS)
  maps: *mut crate::material_map::MaterialMap,

  /// Material generic parameters (if required)
  params: [f32; 4],
}

impl Material {
  pub fn set_texture(
    &mut self,
    map_type: crate::prelude::MaterialMapIndex,
    texture: &crate::prelude::Texture,
  ) {
    unsafe { crate::ffi::SetMaterialTexture(self, map_type, texture.raw) }
  }
}
