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
  /// Load materials from model file
  pub fn load_materials(file_name: &str) -> Vec<Material> {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut material_count = 0;

    let ptr = unsafe { crate::ffi::LoadMaterials(file_name.as_ptr(), &mut material_count) };

    return unsafe { Vec::from_raw_parts(ptr, material_count as usize, material_count as usize) };
  }

  /// Check if material is valid (shader assigned, map textures loaded in GPU)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsMaterialValid(material) };
  }

  /// Set texture for a material map type (MaterialMapIndex::Albedo, MaterialMapIndex::Metalness...)
  pub fn set_texture(
    &mut self,
    map_type: crate::prelude::MaterialMapIndex,
    texture: &crate::prelude::Texture,
  ) {
    unsafe { crate::ffi::SetMaterialTexture(self, map_type, texture.raw) };
  }
}

impl Default for Material {
  /// Load default material (Supports: DIFFUSE, SPECULAR, NORMAL maps)
  fn default() -> Material {
    return unsafe { crate::ffi::LoadMaterialDefault() };
  }
}

impl Drop for Material {
  /// Unload material from GPU memory (VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMaterial(*self) };
  }
}
