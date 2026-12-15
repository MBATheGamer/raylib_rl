#[repr(C)]
#[derive(Clone, Copy)]
/// Render batch type
pub struct RenderBatch {
  /// Number of vertex buffers (multi-buffering support)
  buffer_count: std::ffi::c_int,

  /// Current buffer tracking in case of multi-buffering
  current_buffer: std::ffi::c_int,

  /// Dynamic buffer(s) for vertex data
  vertex_buffer: *mut crate::vertex_buffer::VertexBuffer,

  /// Draw calls array, depends on textureId
  draws: *mut crate::draw_call::DrawCall,

  /// Draw calls counter
  draw_counter: std::ffi::c_int,

  /// Current depth value for next draw
  current_depth: std::ffi::c_float,
}
