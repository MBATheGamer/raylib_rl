#[repr(C)]
/// Model, meshes, materials and animation data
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
