#[repr(C)]
#[derive(Clone, Copy)]
/// Dynamic vertex buffers (position + texcoords + colors + indices arrays)
pub struct VertexBuffer {
  /// Number of elements in the buffer (QUADS)
  element_count: std::ffi::c_int,

  /// Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
  vertices: *mut std::ffi::c_float,

  /// Vertex texture coordinates (UV - 2 components per vertex) (shader-location = 1)
  texcoords: *mut std::ffi::c_float,

  /// Vertex normal (XYZ - 3 components per vertex) (shader-location = 2)
  normals: *mut std::ffi::c_float,

  /// Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)
  colors: *mut std::ffi::c_uchar,

  #[cfg(feature = "desktop")]
  /// Vertex indices (in case vertex data comes indexed) (6 indices per quad)
  indices: *mut std::ffi::c_uint,

  #[cfg(feature = "mobile")]
  /// Vertex indices (in case vertex data comes indexed) (6 indices per quad)
  indices: *mut std::ffi::c_ushort,

  /// OpenGL Vertex Array Object id
  vao_id: std::ffi::c_uint,

  /// OpenGL Vertex Buffer Objects id (5 types of vertex data)
  vbo_id: [std::ffi::c_uint; 5],
}
