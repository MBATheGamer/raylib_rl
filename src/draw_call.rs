#[repr(C)]
/// Draw call type
/// NOTE: Only texture changes register a new draw, other state-change-related elements are not used at this moment (vaoId, shaderId, matrices), raylib forces a batch draw call if any of those state-change happens (this is done in core module)
pub struct DrawCall {
  /// Drawing mode: LINES, TRIANGLES, QUADS
  mode: crate::draw_mode::DrawMode,

  /// Number of vertex of the draw
  vertex_count: std::ffi::c_int,

  /// Number of vertex required for index alignment (LINES, TRIANGLES)
  vertex_alignment: std::ffi::c_int,

  /// Texture id to be used on the draw -> Use to create new draw call if changes
  texture_id: std::ffi::c_uint,
}
