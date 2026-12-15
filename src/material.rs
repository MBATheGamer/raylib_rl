#[derive(Clone)]
/// Material, includes shader and maps
pub struct Material {
  pub(crate) raw: crate::ffi::Material,
}

impl Material {
  /// Load materials from model file
  pub fn load_materials(file_name: &str) -> Vec<Material> {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid string");
    let mut material_count = 0;

    let ptr = unsafe { crate::ffi::LoadMaterials(file_name.as_ptr(), &mut material_count) };

    return unsafe {
      Vec::from_raw_parts(ptr, material_count as usize, material_count as usize)
        .iter()
        .map(|&raw| return Material { raw })
        .collect()
    };
  }
}

impl Default for Material {
  /// Load default material (Supports: DIFFUSE, SPECULAR, NORMAL maps)
  fn default() -> Material {
    let raw = unsafe { crate::ffi::LoadMaterialDefault() };

    return Material { raw };
  }
}

impl Drop for Material {
  /// Unload material from GPU memory (VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadMaterial(self.raw) };
  }
}
