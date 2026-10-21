#[repr(C)]
// Dynamic vertex buffers (position + texcoords + colors + indices arrays)
pub struct VertexBuffer {
  // Number of elements in the buffer (QUADS)
  element_count: i32,

  // Vertex position (XYZ - 3 components per vertex) (shader-location = 0)
  vertices: *mut f32,

  // Vertex texture coordinates (UV - 2 components per vertex) (shader-location = 1)
  texcoords: *mut f32,

  // Vertex normal (XYZ - 3 components per vertex) (shader-location = 2)
  normals: *mut f32,

  // Vertex colors (RGBA - 4 components per vertex) (shader-location = 3)
  colors: *mut u8,

  #[cfg(feature = "desktop")]
  // Vertex indices (in case vertex data comes indexed) (6 indices per quad)
  indices: *mut u32,

  #[cfg(feature = "mobile")]
  // Vertex indices (in case vertex data comes indexed) (6 indices per quad)
  indices: *mut u16,

  // OpenGL Vertex Array Object id
  vao_id: u32,

  // OpenGL Vertex Buffer Objects id (5 types of vertex data)
  vbo_id: [u32; 5],
}
