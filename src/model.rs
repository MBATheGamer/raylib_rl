use std::ffi::CString;

use crate::{color::Color, model_animation::ModelAnimation, vector3::Vector3};

#[repr(C)]
/// Model, meshes, materials and animation data
#[derive(Clone)]
pub struct Model {
  /// Local transform matrix
  transform: crate::matrix::Matrix,

  /// Number of meshes
  mesh_count: i32,

  /// Number of materials
  material_count: i32,

  /// Meshes array
  meshes: *mut crate::mesh::Mesh,

  /// Materials array
  materials: *mut crate::material::Material,

  /// Mesh material number
  mesh_material: *mut i32,

  /// Animation data

  /// Number of bones
  bone_count: i32,

  /// Bones information (skeleton)
  bones: *mut crate::bone_info::BoneInfo,

  /// Bones base transformation (pose)
  bind_pose: *mut crate::transform::Transform,
}

impl Model {
  pub fn load(file_name: &str) -> Model {
    let file_name = CString::new(file_name).expect("[ERROR] Expecting a valid string");

    return unsafe { crate::ffi::LoadModel(file_name.as_ptr()) };
  }

  pub fn material(&self, index: usize) -> &crate::material::Material {
    return unsafe { &*self.materials.add(index) };
  }

  pub fn mut_material(&mut self, index: usize) -> &mut crate::material::Material {
    return unsafe { &mut *self.materials.add(index) };
  }

  pub fn update_animation(&self, anim: ModelAnimation, frame: i32) {
    unsafe { crate::ffi::UpdateModelAnimation(self.clone(), anim, frame) };
  }

  pub fn draw_ex(
    &self,
    position: Vector3,
    rotation_axis: Vector3,
    rotation_angle: f32,
    scale: Vector3,
    tint: Color,
  ) {
    unsafe {
      crate::ffi::DrawModelEx(
        self.clone(),
        position,
        rotation_axis,
        rotation_angle,
        scale,
        tint,
      );
    }
  }
}

impl Drop for Model {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadModel(self.clone()) }
  }
}
