#[repr(C)]
/// Model, meshes, materials and animation data
#[derive(Clone, Copy)]
pub struct Model {
  /// Local transform matrix
  pub(crate) transform: crate::matrix::Matrix,

  /// Number of meshes
  pub(crate) mesh_count: i32,

  /// Number of materials
  pub(crate) material_count: i32,

  /// Meshes array
  pub(crate) meshes: *mut super::Mesh,

  /// Materials array
  pub(crate) materials: *mut super::Material,

  /// Mesh material number
  pub(crate) mesh_material: *mut i32,

  // Animation data
  /// Skeleton for animation
  pub(crate) skeleton: super::ModelSkeleton,

  // Runtime animation data (CPU/GPU skinning)
  /// Current animation pose (Transform[])
  pub(crate) current_pose: *mut super::Transform,

  /// Bones animated transformation matrices
  pub(crate) bone_matrices: *mut crate::matrix::Matrix,
}

impl Model {
  pub fn material(&self, index: usize) -> &crate::ffi::Material {
    return unsafe { &*self.materials.add(index) };
  }

  pub fn mut_material(&mut self, index: usize) -> &mut crate::ffi::Material {
    return unsafe { &mut *self.materials.add(index) };
  }

  pub fn update_animation(&self, anim: crate::ffi::ModelAnimation, frame: i32) {
    unsafe { crate::ffi::UpdateModelAnimation(*self, anim, frame) };
  }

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
