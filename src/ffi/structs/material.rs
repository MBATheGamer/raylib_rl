#[repr(C)]
#[derive(Clone, Copy)]
/// Material, includes shader and maps
pub struct Material {
  /// Material shader
  pub(crate) shader: super::Shader,

  /// Material maps array
  pub(crate) maps: *mut crate::material_map::MaterialMap,

  /// Material generic parameters (if required)
  pub(crate) params: [std::ffi::c_float; 4],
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
