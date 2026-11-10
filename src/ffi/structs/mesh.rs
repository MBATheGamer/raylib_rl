#[repr(C)]
#[derive(Clone, Copy)]
/// Mesh, vertex data and vao/vbo
pub struct Mesh {
  /// Number of vertices stored in arrays
  vertex_count: i32,

  /// Number of triangles stored (indexed or not)
  triangle_count: i32,

  // Vertex attributes data
  /// Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
  vertices: *mut f32,

  /// Vertex texture coordinates (UV - 2 components per vertex) (shader-location = 1)
  texcoords: *mut f32,

  /// Vertex texture second coordinates (UV - 2 components per vertex) (shader-location = 5)
  texcoords2: *mut f32,

  /// Vertex normals (XYZ - 3 components per vertex) (shader-location = 2)
  normals: *mut f32,

  /// Vertex tangents (XYZW - 4 components per vertex) (shader-location = 4)
  tangents: *mut f32,

  /// Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)
  colors: *mut u8,

  /// Vertex indices (in case vertex data comes indexed)
  indices: *mut u16,

  // Skin data for animation
  /// Number of bones (MAX: 256 bones)
  bone_count: i32,

  /// Vertex bone indices, up to 4 bones influence by vertex (skinning) (shader-location = 6)
  bone_indices: *mut u8,

  /// Vertex bone weight, up to 4 bones influence by vertex (skinning) (shader-location = 7)
  bone_weights: *mut f32,

  // Runtime animation vertex data (CPU skinning)
  // NOTE: In case of GPU skinning, not used, pointers are NULL
  /// Animated vertex positions (after bones transformations)
  anim_vertices: *mut f32,

  /// Animated normals (after bones transformations)
  anim_normals: *mut f32,

  // OpenGL identifiers
  /// OpenGL Vertex Array Object id
  vao_id: u32,

  /// OpenGL Vertex Buffer Objects id (default vertex data)
  vbo_id: *mut u32,
}
