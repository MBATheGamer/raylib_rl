#[repr(C)]
// Draw call type
// NOTE: Only texture changes register a new draw, other state-change-related elements are not used at this moment (vaoId, shaderId, matrices), raylib forces a batch draw call if any of those state-change happens (this is done in core module)
pub struct DrawCall {
  // Drawing mode: LINES, TRIANGLES, QUADS
  mode: i32,

  // Number of vertex of the draw
  vertex_count: i32,

  // Number of vertex required for index alignment (LINES, TRIANGLES)
  vertex_alignment: i32,

  // Vertex array id to be used on the draw -> Using RLGL.currentBatch->vertexBuffer.vaoId
  // vaoId: u32,

  // Shader id to be used on the draw -> Using RLGL.currentShaderId
  // shader_id: u32,

  // Texture id to be used on the draw -> Use to create new draw call if changes
  texture_id: u32,
  // Projection matrix for this draw -> Using RLGL.projection by default
  // projection: Matrix,

  // Modelview matrix for this draw -> Using RLGL.modelview by default
  // modelview: Matrix,
}
