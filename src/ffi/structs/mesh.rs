#[repr(C)]
#[derive(Clone, Copy)]
/// Mesh, vertex data and vao/vbo
pub struct Mesh {
  /// Number of vertices stored in arrays
  pub(crate) vertex_count: i32,

  /// Number of triangles stored (indexed or not)
  pub(crate) triangle_count: i32,

  // Vertex attributes data
  /// Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
  pub(crate) vertices: *mut f32,

  /// Vertex texture coordinates (UV - 2 components per vertex) (shader-location = 1)
  pub(crate) texcoords: *mut f32,

  /// Vertex texture second coordinates (UV - 2 components per vertex) (shader-location = 5)
  pub(crate) texcoords2: *mut f32,

  /// Vertex normals (XYZ - 3 components per vertex) (shader-location = 2)
  pub(crate) normals: *mut f32,

  /// Vertex tangents (XYZW - 4 components per vertex) (shader-location = 4)
  pub(crate) tangents: *mut f32,

  /// Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)
  pub(crate) colors: *mut u8,

  /// Vertex indices (in case vertex data comes indexed)
  pub(crate) indices: *mut u16,

  // Skin data for animation
  /// Number of bones (MAX: 256 bones)
  pub(crate) bone_count: i32,

  /// Vertex bone indices, up to 4 bones influence by vertex (skinning) (shader-location = 6)
  pub(crate) bone_indices: *mut u8,

  /// Vertex bone weight, up to 4 bones influence by vertex (skinning) (shader-location = 7)
  pub(crate) bone_weights: *mut f32,

  // Runtime animation vertex data (CPU skinning)
  // NOTE: In case of GPU skinning, not used, pointers are NULL
  /// Animated vertex positions (after bones transformations)
  pub(crate) anim_vertices: *mut f32,

  /// Animated normals (after bones transformations)
  pub(crate) anim_normals: *mut f32,

  // OpenGL identifiers
  /// OpenGL Vertex Array Object id
  pub(crate) vao_id: u32,

  /// OpenGL Vertex Buffer Objects id (default vertex data)
  pub(crate) vbo_id: *mut u32,
}
