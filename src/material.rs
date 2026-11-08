use crate::{material_map_index::MaterialMapIndex, texture::Texture};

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

impl Material {
  pub fn set_texture(&mut self, map_type: MaterialMapIndex, texture: Texture) {
    unsafe { crate::ffi::SetMaterialTexture(self, map_type, texture) }
  }
}
