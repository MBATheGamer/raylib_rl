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

  /// Animation data

  /// Number of bones
  pub(crate) bone_count: i32,

  /// Bones information (skeleton)
  pub(crate) bones: *mut super::BoneInfo,

  /// Bones base transformation (pose)
  pub(crate) bind_pose: *mut super::Transform,
}
