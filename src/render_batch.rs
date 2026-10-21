#[repr(C)]
// Render batch type
pub struct RenderBatch {
  // Number of vertex buffers (multi-buffering support)
  buffer_count: i32,

  // Current buffer tracking in case of multi-buffering
  current_buffer: i32,

  // Dynamic buffer(s) for vertex data
  vertex_buffer: *mut crate::vertex_buffer::VertexBuffer,

  // Draw calls array, depends on textureId
  draws: *mut crate::draw_call::DrawCall,

  // Draw calls counter
  draw_counter: i32,

  // Current depth value for next draw
  current_depth: f32,
}
