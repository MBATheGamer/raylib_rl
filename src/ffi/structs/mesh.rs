#[repr(C)]
#[derive(Clone, Copy)]
/// Mesh, vertex data and vao/vbo
pub struct Mesh {
  /// Number of vertices stored in arrays
  pub(crate) vertex_count: std::ffi::c_int,

  /// Number of triangles stored (indexed or not)
  pub(crate) triangle_count: std::ffi::c_int,

  // Vertex attributes data
  /// Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
  pub(crate) vertices: *mut std::ffi::c_float,

  /// Vertex texture coordinates (UV - 2 components per vertex) (shader-location = 1)
  pub(crate) texcoords: *mut std::ffi::c_float,

  /// Vertex texture second coordinates (UV - 2 components per vertex) (shader-location = 5)
  pub(crate) texcoords2: *mut std::ffi::c_float,

  /// Vertex normals (XYZ - 3 components per vertex) (shader-location = 2)
  pub(crate) normals: *mut std::ffi::c_float,

  /// Vertex tangents (XYZW - 4 components per vertex) (shader-location = 4)
  pub(crate) tangents: *mut std::ffi::c_float,

  /// Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)
  pub(crate) colors: *mut std::ffi::c_uchar,

  /// Vertex indices (in case vertex data comes indexed)
  pub(crate) indices: *mut std::ffi::c_ushort,

  // Skin data for animation
  /// Number of bones (MAX: 256 bones)
  pub(crate) bone_count: std::ffi::c_int,

  /// Vertex bone indices, up to 4 bones influence by vertex (skinning) (shader-location = 6)
  pub(crate) bone_indices: *mut std::ffi::c_uchar,

  /// Vertex bone weight, up to 4 bones influence by vertex (skinning) (shader-location = 7)
  pub(crate) bone_weights: *mut std::ffi::c_float,

  // Runtime animation vertex data (CPU skinning)
  // NOTE: In case of GPU skinning, not used, pointers are NULL
  /// Animated vertex positions (after bones transformations)
  pub(crate) anim_vertices: *mut std::ffi::c_float,

  /// Animated normals (after bones transformations)
  pub(crate) anim_normals: *mut std::ffi::c_float,

  // OpenGL identifiers
  /// OpenGL Vertex Array Object id
  pub(crate) vao_id: std::ffi::c_uint,

  /// OpenGL Vertex Buffer Objects id (default vertex data)
  pub(crate) vbo_id: *mut std::ffi::c_uint,
}
