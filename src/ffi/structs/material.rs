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
  /// Check if material is valid (shader assigned, map textures loaded in GPU)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsMaterialValid(*self) };
  }

  /// Set texture for a material map type (MaterialMapIndex::Albedo, MaterialMapIndex::Metalness...)
  pub fn set_texture(
    &mut self,
    map_type: crate::prelude::MaterialMapIndex,
    texture: &crate::prelude::Texture,
  ) {
    unsafe { crate::ffi::SetMaterialTexture(self, map_type, texture.raw) };
  }

  /// Set material shader
  pub fn set_shader(&mut self, shader: crate::shader::Shader) {
    self.shader = shader.raw;
  }

  /// Get material map by index
  pub fn map(&self, index: usize) -> &crate::material_map::MaterialMap {
    return unsafe { &*self.maps.add(index) };
  }

  /// Get material map by index
  pub fn map_mut(&mut self, index: usize) -> &mut crate::material_map::MaterialMap {
    return unsafe { &mut *self.maps.add(index) };
  }
}
