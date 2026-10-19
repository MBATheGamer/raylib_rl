pub struct Rl;

impl Rl {
  // Functions Declaration - Matrix operations
  pub fn matrix_mode(mode: crate::matrix_mode::MatrixMode) {
    unsafe { crate::ffi::rlMatrixMode(mode) }
  }

  pub fn matrix<Fn: FnOnce()>(fun: Fn) {
    unsafe { crate::ffi::rlPushMatrix() };
    fun();
    unsafe { crate::ffi::rlPopMatrix() };
  }

  pub fn load_identity() {
    unsafe { crate::ffi::rlLoadIdentity() }
  }

  pub fn translate(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlTranslatef(x, y, z) };
  }

  pub fn rotate(angle: f32, x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlRotatef(angle, x, y, z) };
  }

  pub fn scale(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlScalef(x, y, z) }
  }

  pub fn multiply_matrix(matrix: &[f32]) {
    unsafe { crate::ffi::rlMultMatrixf(matrix.as_ptr()) }
  }

  pub fn frustum(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64) {
    unsafe { crate::ffi::rlFrustum(left, right, bottom, top, znear, zfar) }
  }

  pub fn ortho(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64) {
    unsafe { crate::ffi::rlOrtho(left, right, bottom, top, znear, zfar) }
  }

  pub fn viewport(x: i32, y: i32, width: i32, height: i32) {
    unsafe { crate::ffi::rlViewport(x, y, width, height) }
  }

  pub fn set_clip_planes(near_plane: f64, far_plane: f64) {
    unsafe { crate::ffi::rlSetClipPlanes(near_plane, far_plane) }
  }

  pub fn get_cull_distance_near() -> f64 {
    unsafe { crate::ffi::rlGetCullDistanceNear() }
  }

  pub fn get_cull_distance_far() -> f64 {
    unsafe { crate::ffi::rlGetCullDistanceFar() }
  }

  // Functions Declaration - Vertex level operations
  pub fn begin(mode: crate::draw_mode::DrawMode) {
    unsafe { crate::ffi::rlBegin(mode) }
  }

  pub fn end() {
    unsafe { crate::ffi::rlEnd() }
  }

  pub fn vertex2i(x: i32, y: i32) {
    unsafe { crate::ffi::rlVertex2i(x, y) }
  }

  pub fn vertex2f(x: f32, y: f32) {
    unsafe { crate::ffi::rlVertex2f(x, y) }
  }

  pub fn vertex3(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlVertex3f(x, y, z) }
  }

  pub fn tex_coord2(x: f32, y: f32) {
    unsafe { crate::ffi::rlTexCoord2f(x, y) }
  }

  pub fn normal3(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlNormal3f(x, y, z) }
  }

  pub fn color4ub(red: u8, green: u8, blue: u8, alpha: u8) {
    unsafe { crate::ffi::rlColor4ub(red, green, blue, alpha) }
  }

  pub fn color3(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlColor3f(x, y, z) }
  }

  pub fn color4(x: f32, y: f32, z: f32, w: f32) {
    unsafe { crate::ffi::rlColor4f(x, y, z, w) }
  }

  // Functions Declaration - OpenGL style functions (common to 1.1, 3.3+, ES2)
  // NOTE: This functions are used to completely abstract raylib code from OpenGL layer, some of them are direct wrappers over OpenGL calls, some others are custom

  // Vertex buffers state
  pub fn enable_vertex_array(vao_id: u32) -> bool {
    unsafe { crate::ffi::rlEnableVertexArray(vao_id) }
  }

  pub fn disable_vertex_array() {
    unsafe { crate::ffi::rlDisableVertexArray() }
  }

  pub fn enable_vertex_buffer(id: u32) {
    unsafe { crate::ffi::rlEnableVertexBuffer(id) }
  }

  pub fn disable_vertex_buffer() {
    unsafe { crate::ffi::rlDisableVertexBuffer() }
  }

  pub fn enable_vertex_buffer_element(id: u32) {
    unsafe { crate::ffi::rlEnableVertexBufferElement(id) }
  }

  pub fn disable_vertex_buffer_element() {
    unsafe { crate::ffi::rlDisableVertexBufferElement() }
  }

  pub fn enable_vertex_attribute(index: u32) {
    unsafe { crate::ffi::rlEnableVertexAttribute(index) }
  }

  pub fn disable_vertex_attribute(index: u32) {
    unsafe { crate::ffi::rlDisableVertexAttribute(index) }
  }

  pub fn enable_state_pointer(vertex_attrib_type: i32, buffer: *mut std::ffi::c_void) {
    unsafe { crate::ffi::rlEnableStatePointer(vertex_attrib_type, buffer) }
  }

  pub fn disable_state_pointer(vertex_attrib_type: i32) {
    unsafe { crate::ffi::rlDisableStatePointer(vertex_attrib_type) }
  }

  // Textures state
  pub fn active_texture_slot(slot: i32) {
    unsafe { crate::ffi::rlActiveTextureSlot(slot) }
  }

  pub fn enable_texture(id: u32) {
    unsafe { crate::ffi::rlEnableTexture(id) }
  }

  pub fn disable_texture() {
    unsafe { crate::ffi::rlDisableTexture() }
  }

  pub fn enable_texture_cubemap(id: u32) {
    unsafe { crate::ffi::rlEnableTextureCubemap(id) }
  }

  pub fn disable_texture_cubemap() {
    unsafe { crate::ffi::rlDisableTextureCubemap() }
  }

  pub fn texture_parameters(id: u32, param: i32, value: i32) {
    unsafe { crate::ffi::rlTextureParameters(id, param, value) }
  }

  pub fn cubemap_parameters(id: u32, param: i32, value: i32) {
    unsafe { crate::ffi::rlCubemapParameters(id, param, value) }
  }

  // Shader state
  pub fn enable_shader(id: u32) {
    unsafe { crate::ffi::rlEnableShader(id) }
  }

  pub fn disable_shader() {
    unsafe { crate::ffi::rlDisableShader() }
  }

  // Framebuffer state
  pub fn enable_framebuffer(id: u32) {
    unsafe { crate::ffi::rlEnableFramebuffer(id) }
  }

  pub fn disable_framebuffer() {
    unsafe { crate::ffi::rlDisableFramebuffer() }
  }

  pub fn get_active_framebuffer() -> u32 {
    unsafe { crate::ffi::rlGetActiveFramebuffer() }
  }

  pub fn active_draw_buffers(count: i32) {
    unsafe { crate::ffi::rlActiveDrawBuffers(count) }
  }

  pub fn blit_framebuffer(
    src_x: i32,
    src_y: i32,
    src_width: i32,
    src_height: i32,
    dst_x: i32,
    dst_y: i32,
    dst_width: i32,
    dst_height: i32,
    buffer_mask: i32,
  ) {
    unsafe {
      crate::ffi::rlBlitFramebuffer(
        src_x,
        src_y,
        src_width,
        src_height,
        dst_x,
        dst_y,
        dst_width,
        dst_height,
        buffer_mask,
      )
    }
  }

  pub fn bind_framebuffer(target: u32, framebuffer: u32) {
    unsafe { crate::ffi::rlBindFramebuffer(target, framebuffer) }
  }
}
