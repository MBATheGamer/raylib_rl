#[repr(C)]
#[derive(Clone, Copy)]
/// Model, meshes, materials and animation data
pub struct Model {
  /// Local transform matrix
  pub(crate) transform: crate::matrix::Matrix,

  /// Number of meshes
  pub(crate) mesh_count: std::ffi::c_int,

  /// Number of materials
  pub(crate) material_count: std::ffi::c_int,

  /// Meshes array
  pub(crate) meshes: *mut super::Mesh,

  /// Materials array
  pub(crate) materials: *mut super::Material,

  /// Mesh material number
  pub(crate) mesh_material: *mut std::ffi::c_int,

  // Animation data
  /// Skeleton for animation
  pub(crate) skeleton: super::ModelSkeleton,

  // Runtime animation data (CPU/GPU skinning)
  /// Current animation pose (Transform[])
  pub(crate) current_pose: super::ModelAnimPose,

  /// Bones animated transformation matrices
  pub(crate) bone_matrices: *mut crate::matrix::Matrix,
}

impl Model {
  /// Get local transform matrix
  pub fn transform(&self) -> crate::matrix::Matrix {
    return self.transform;
  }

  /// Set local transform matrix
  pub fn set_transform(&mut self, transform: crate::matrix::Matrix) {
    self.transform = transform;
  }

  /// Get number of meshes
  pub fn mesh_count(&self) -> usize {
    return self.mesh_count as usize;
  }

  /// Get mesh by index
  pub fn mesh(&self, index: usize) -> &super::Mesh {
    return unsafe { &*self.meshes.add(index) };
  }

  /// Get mesh by index as mutable
  pub fn mesh_mut(&mut self, index: usize) -> &mut super::Mesh {
    return unsafe { &mut *self.meshes.add(index) };
  }

  /// Get material by index
  pub fn material(&self, index: usize) -> &super::Material {
    return unsafe { &*self.materials.add(index) };
  }

  /// Get material by index as mutable
  pub fn material_mut(&mut self, index: usize) -> &mut super::Material {
    return unsafe { &mut *self.materials.add(index) };
  }

  /// Get skeleton
  pub fn skeleton(&self) -> super::ModelSkeleton {
    return self.skeleton;
  }

  /// Check if model is valid (loaded in GPU, VAO/VBOs)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsModelValid(*self) };
  }

  /// Compute model bounding box limits (considers all meshes)
  pub fn bounding_box(&self) -> crate::bounding_box::BoundingBox {
    return unsafe { crate::ffi::GetModelBoundingBox(*self) };
  }

  /// Update model animation pose (vertex buffers and bone matrices)
  pub fn update_animation(&self, anim: super::ModelAnimation, frame: f32) {
    unsafe { crate::ffi::UpdateModelAnimation(*self, anim, frame) };
  }

  /// Update model animation pose, blending two animations
  pub fn update_animation_ex(
    &self,
    anim_a: super::ModelAnimation,
    frame_a: f32,
    anim_b: super::ModelAnimation,
    frame_b: f32,
    blend: f32,
  ) {
    unsafe { crate::ffi::UpdateModelAnimationEx(*self, anim_a, frame_a, anim_b, frame_b, blend) };
  }

  /// Set material for a mesh
  pub fn set_mesh_material(&mut self, mesh_id: i32, material_id: i32) {
    unsafe { crate::ffi::SetModelMeshMaterial(self, mesh_id, material_id) };
  }

  /// Check model animation skeleton match
  pub fn is_animation_valid(&self, anim: super::ModelAnimation) -> bool {
    return unsafe { crate::ffi::IsModelAnimationValid(*self, anim) };
  }

  /// Draw a model (with texture if set)
  pub fn draw(&self, position: crate::vector3::Vector3, scale: f32, tint: crate::color::Color) {
    unsafe { crate::ffi::DrawModel(*self, position, scale, tint) };
  }

  /// Draw a model wires (with texture if set)
  pub fn draw_wires(
    &self,
    position: crate::vector3::Vector3,
    scale: f32,
    tint: crate::color::Color,
  ) {
    unsafe { crate::ffi::DrawModelWires(*self, position, scale, tint) };
  }

  /// Draw a model wires with custom transform
  pub fn draw_wires_ex(
    &self,
    position: crate::vector3::Vector3,
    rotation_axis: crate::vector3::Vector3,
    rotation_angle: f32,
    scale: crate::vector3::Vector3,
    tint: crate::color::Color,
  ) {
    unsafe {
      crate::ffi::DrawModelWiresEx(*self, position, rotation_axis, rotation_angle, scale, tint)
    };
  }

  /// Draw a model with custom transform
  pub fn draw_ex(
    &self,
    position: crate::prelude::Vector3,
    rotation_axis: crate::prelude::Vector3,
    rotation_angle: f32,
    scale: crate::prelude::Vector3,
    tint: crate::prelude::Color,
  ) {
    unsafe {
      crate::ffi::DrawModelEx(*self, position, rotation_axis, rotation_angle, scale, tint);
    }
  }
}
