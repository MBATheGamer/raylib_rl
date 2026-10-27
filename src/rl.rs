pub struct Rl;

impl Rl {
  // Functions Declaration - Matrix operations
  // Choose the current matrix to be transformed
  pub fn matrix_mode(mode: crate::matrix_mode::MatrixMode) {
    unsafe { crate::ffi::rlMatrixMode(mode) }
  }

  // pub fn matrix<Fn: FnOnce()>(fun: Fn) {
  //   unsafe { crate::ffi::rlPushMatrix() };
  //   fun();
  //   unsafe { crate::ffi::rlPopMatrix() };
  // }

  // Push the current matrix to stack
  pub fn push_matrix() {
    unsafe { crate::ffi::rlPushMatrix() }
  }

  // Pop latest inserted matrix from stack
  pub fn pop_matrix() {
    unsafe { crate::ffi::rlPopMatrix() }
  }

  // Reset current matrix to identity matrix
  pub fn load_identity() {
    unsafe { crate::ffi::rlLoadIdentity() }
  }

  // Multiply the current matrix by a translation matrix
  pub fn translate(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlTranslatef(x, y, z) };
  }

  // Multiply the current matrix by a rotation matrix
  pub fn rotate(angle: f32, x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlRotatef(angle, x, y, z) };
  }

  // Multiply the current matrix by a scaling matrix
  pub fn scale(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlScalef(x, y, z) }
  }

  // Multiply the current matrix by another matrix
  pub fn multiply_matrix(matrix: &[f32]) {
    unsafe { crate::ffi::rlMultMatrixf(matrix.as_ptr()) }
  }

  pub fn frustum(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64) {
    unsafe { crate::ffi::rlFrustum(left, right, bottom, top, znear, zfar) }
  }

  pub fn ortho(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64) {
    unsafe { crate::ffi::rlOrtho(left, right, bottom, top, znear, zfar) }
  }

  // Set the viewport area
  pub fn viewport(x: i32, y: i32, width: i32, height: i32) {
    unsafe { crate::ffi::rlViewport(x, y, width, height) }
  }

  // Set clip planes distances
  pub fn set_clip_planes(near_plane: f64, far_plane: f64) {
    unsafe { crate::ffi::rlSetClipPlanes(near_plane, far_plane) }
  }

  // Get cull plane distance near
  pub fn get_cull_distance_near() -> f64 {
    unsafe { crate::ffi::rlGetCullDistanceNear() }
  }

  // Get cull plane distance far
  pub fn get_cull_distance_far() -> f64 {
    unsafe { crate::ffi::rlGetCullDistanceFar() }
  }

  // Functions Declaration - Vertex level operations
  // Initialize drawing mode (how to organize vertex)
  pub fn begin(mode: crate::draw_mode::DrawMode) {
    unsafe { crate::ffi::rlBegin(mode) }
  }

  // Finish vertex providing
  pub fn end() {
    unsafe { crate::ffi::rlEnd() }
  }

  // Define one vertex (position) - 2 int
  pub fn vertex2i(x: i32, y: i32) {
    unsafe { crate::ffi::rlVertex2i(x, y) }
  }

  // Define one vertex (position) - 2 float
  pub fn vertex2f(x: f32, y: f32) {
    unsafe { crate::ffi::rlVertex2f(x, y) }
  }

  // Define one vertex (position) - 3 float
  pub fn vertex3(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlVertex3f(x, y, z) }
  }

  // Define one vertex (texture coordinate) - 2 float
  pub fn tex_coord2(x: f32, y: f32) {
    unsafe { crate::ffi::rlTexCoord2f(x, y) }
  }

  // Define one vertex (normal) - 3 float
  pub fn normal3(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlNormal3f(x, y, z) }
  }

  // Define one vertex (color) - 4 byte
  pub fn color4ub(red: u8, green: u8, blue: u8, alpha: u8) {
    unsafe { crate::ffi::rlColor4ub(red, green, blue, alpha) }
  }

  // Define one vertex (color) - 3 float
  pub fn color3(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlColor3f(x, y, z) }
  }

  // Define one vertex (color) - 4 float
  pub fn color4(x: f32, y: f32, z: f32, w: f32) {
    unsafe { crate::ffi::rlColor4f(x, y, z, w) }
  }

  // Functions Declaration - OpenGL style functions (common to 1.1, 3.3+, ES2)
  // NOTE: This functions are used to completely abstract raylib code from OpenGL layer, some of them are direct wrappers over OpenGL calls, some others are custom

  // Vertex buffers state
  // Enable vertex array (VAO, if supported)
  pub fn enable_vertex_array(vao_id: u32) -> bool {
    unsafe { crate::ffi::rlEnableVertexArray(vao_id) }
  }

  // Disable vertex array (VAO, if supported)
  pub fn disable_vertex_array() {
    unsafe { crate::ffi::rlDisableVertexArray() }
  }

  // Enable vertex buffer (VBO)
  pub fn enable_vertex_buffer(id: u32) {
    unsafe { crate::ffi::rlEnableVertexBuffer(id) }
  }

  // Disable vertex buffer (VBO)
  pub fn disable_vertex_buffer() {
    unsafe { crate::ffi::rlDisableVertexBuffer() }
  }

  // Enable vertex buffer element (VBO element)
  pub fn enable_vertex_buffer_element(id: u32) {
    unsafe { crate::ffi::rlEnableVertexBufferElement(id) }
  }

  // Disable vertex buffer element (VBO element)
  pub fn disable_vertex_buffer_element() {
    unsafe { crate::ffi::rlDisableVertexBufferElement() }
  }

  // Enable vertex attribute index
  pub fn enable_vertex_attribute(index: u32) {
    unsafe { crate::ffi::rlEnableVertexAttribute(index) }
  }

  // Disable vertex attribute index
  pub fn disable_vertex_attribute(index: u32) {
    unsafe { crate::ffi::rlDisableVertexAttribute(index) }
  }

  /// Enable attribute state pointer
  ///
  /// # Safety
  /// TODO
  pub unsafe fn enable_state_pointer(vertex_attrib_type: i32, buffer: *mut std::ffi::c_void) {
    crate::ffi::rlEnableStatePointer(vertex_attrib_type, buffer)
  }

  // Disable attribute state pointer
  pub fn disable_state_pointer(vertex_attrib_type: i32) {
    unsafe { crate::ffi::rlDisableStatePointer(vertex_attrib_type) }
  }

  // Textures state
  // Select and active a texture slot
  pub fn active_texture_slot(slot: i32) {
    unsafe { crate::ffi::rlActiveTextureSlot(slot) }
  }

  // Enable texture
  pub fn enable_texture(id: u32) {
    unsafe { crate::ffi::rlEnableTexture(id) }
  }

  // Disable texture
  pub fn disable_texture() {
    unsafe { crate::ffi::rlDisableTexture() }
  }

  // Enable texture cubemap
  pub fn enable_texture_cubemap(id: u32) {
    unsafe { crate::ffi::rlEnableTextureCubemap(id) }
  }

  // Disable texture cubemap
  pub fn disable_texture_cubemap() {
    unsafe { crate::ffi::rlDisableTextureCubemap() }
  }

  // Set texture parameters (filter, wrap)
  pub fn texture_parameters(id: u32, param: i32, value: i32) {
    unsafe { crate::ffi::rlTextureParameters(id, param, value) }
  }

  // Set cubemap parameters (filter, wrap)
  pub fn cubemap_parameters(id: u32, param: i32, value: i32) {
    unsafe { crate::ffi::rlCubemapParameters(id, param, value) }
  }

  // Shader state
  // Enable shader program
  pub fn enable_shader(id: u32) {
    unsafe { crate::ffi::rlEnableShader(id) }
  }

  // Disable shader program
  pub fn disable_shader() {
    unsafe { crate::ffi::rlDisableShader() }
  }

  // Framebuffer state
  // Enable render texture (fbo)
  pub fn enable_framebuffer(id: u32) {
    unsafe { crate::ffi::rlEnableFramebuffer(id) }
  }

  // Disable render texture (fbo), return to default framebuffer
  pub fn disable_framebuffer() {
    unsafe { crate::ffi::rlDisableFramebuffer() }
  }

  // Get the currently active render texture (fbo), 0 for default framebuffer
  pub fn get_active_framebuffer() -> u32 {
    unsafe { crate::ffi::rlGetActiveFramebuffer() }
  }

  // Activate multiple draw color buffers
  pub fn active_draw_buffers(count: i32) {
    unsafe { crate::ffi::rlActiveDrawBuffers(count) }
  }

  // Blit active framebuffer to main framebuffer
  pub fn blit_framebuffer(
    src: crate::rectangle::Rectangle,
    dst: crate::rectangle::Rectangle,
    buffer_mask: i32,
  ) {
    unsafe {
      crate::ffi::rlBlitFramebuffer(
        src.x as i32,
        src.y as i32,
        src.width as i32,
        src.height as i32,
        dst.x as i32,
        dst.y as i32,
        dst.width as i32,
        dst.height as i32,
        buffer_mask,
      )
    }
  }

  // Bind framebuffer (FBO)
  pub fn bind_framebuffer(target: u32, framebuffer: u32) {
    unsafe { crate::ffi::rlBindFramebuffer(target, framebuffer) }
  }

  // General render state
  // Enable color blending
  pub fn enable_color_blend() {
    unsafe { crate::ffi::rlEnableColorBlend() }
  }

  // Disable color blending
  pub fn disable_color_blend() {
    unsafe { crate::ffi::rlDisableColorBlend() }
  }

  // Enable depth test
  pub fn enable_depth_test() {
    unsafe { crate::ffi::rlEnableDepthTest() }
  }

  // Disable depth test
  pub fn disable_depth_test() {
    unsafe { crate::ffi::rlDisableDepthTest() }
  }

  // Enable depth write
  pub fn enable_depth_mask() {
    unsafe { crate::ffi::rlEnableDepthMask() }
  }

  // Disable depth write
  pub fn disable_depth_mask() {
    unsafe { crate::ffi::rlDisableDepthMask() }
  }

  // Enable backface culling
  pub fn enable_backface_culling() {
    unsafe { crate::ffi::rlEnableBackfaceCulling() }
  }

  // Disable backface culling
  pub fn disable_backface_culling() {
    unsafe { crate::ffi::rlDisableBackfaceCulling() }
  }

  // Color mask control
  pub fn color_mask(red: bool, green: bool, blue: bool, alpha: bool) {
    unsafe { crate::ffi::rlColorMask(red, green, blue, alpha) }
  }

  // Set face culling mode
  pub fn set_cull_face(mode: crate::cull_mode::CullMode) {
    unsafe { crate::ffi::rlSetCullFace(mode) }
  }

  // Enable scissor test
  pub fn enable_scissor_test() {
    unsafe { crate::ffi::rlEnableScissorTest() }
  }

  // Disable scissor test
  pub fn disable_scissor_test() {
    unsafe { crate::ffi::rlDisableScissorTest() }
  }

  // Scissor test
  pub fn scissor(x: i32, y: i32, width: i32, height: i32) {
    unsafe { crate::ffi::rlScissor(x, y, width, height) }
  }

  // Enable point mode
  pub fn enable_point_mode() {
    unsafe { crate::ffi::rlEnablePointMode() }
  }

  // Disable point mode
  pub fn disable_point_mode() {
    unsafe { crate::ffi::rlDisablePointMode() }
  }

  // Set the point drawing size
  pub fn set_point_size(size: f32) {
    unsafe { crate::ffi::rlSetPointSize(size) }
  }

  // Get the point drawing size
  pub fn get_point_size() -> f32 {
    unsafe { crate::ffi::rlGetPointSize() }
  }

  // Enable wire mode
  pub fn enable_wire_mode() {
    unsafe { crate::ffi::rlEnableWireMode() }
  }

  // Disable wire mode
  pub fn disable_wire_mode() {
    unsafe { crate::ffi::rlDisableWireMode() }
  }

  // Set the line drawing width
  pub fn set_line_width(width: f32) {
    unsafe { crate::ffi::rlSetLineWidth(width) }
  }

  // Get the line drawing width
  pub fn get_line_width() -> f32 {
    unsafe { crate::ffi::rlGetLineWidth() }
  }

  // Enable line aliasing
  pub fn enable_smooth_lines() {
    unsafe { crate::ffi::rlEnableSmoothLines() }
  }

  // Disable line aliasing
  pub fn disable_smooth_lines() {
    unsafe { crate::ffi::rlDisableSmoothLines() }
  }

  // Enable stereo rendering
  pub fn enable_stereo_render() {
    unsafe { crate::ffi::rlEnableStereoRender() }
  }

  // Disable stereo rendering
  pub fn disable_stereo_render() {
    unsafe { crate::ffi::rlDisableStereoRender() }
  }

  // Check if stereo render is enabled
  pub fn is_stereo_render_enabled() -> bool {
    unsafe { crate::ffi::rlIsStereoRenderEnabled() }
  }

  // Clear color buffer with color
  pub fn clear_color(red: u8, green: u8, blue: u8, alpha: u8) {
    unsafe { crate::ffi::rlClearColor(red, green, blue, alpha) }
  }

  // Clear used screen buffers (color and depth)
  pub fn clear_screen_buffers() {
    unsafe { crate::ffi::rlClearScreenBuffers() }
  }

  // Check and log OpenGL error codes
  pub fn check_errors() {
    unsafe { crate::ffi::rlCheckErrors() }
  }

  // Set blending mode
  pub fn set_blend_mode(mode: crate::blend_mode::BlendMode) {
    unsafe { crate::ffi::rlSetBlendMode(mode) }
  }

  // Set blending mode factor and equation (using OpenGL factors)
  pub fn set_blend_factors(gl_src_factor: i32, gl_dst_factor: i32, gl_equation: i32) {
    unsafe { crate::ffi::rlSetBlendFactors(gl_src_factor, gl_dst_factor, gl_equation) }
  }

  // Set blending mode factors and equations separately (using OpenGL factors)
  pub fn set_blend_factors_separate(
    gl_src_rgb: i32,
    gl_dst_rgb: i32,
    gl_src_alpha: i32,
    gl_dst_alpha: i32,
    gl_eq_rgb: i32,
    gl_eq_alpha: i32,
  ) {
    unsafe {
      crate::ffi::rlSetBlendFactorsSeparate(
        gl_src_rgb,
        gl_dst_rgb,
        gl_src_alpha,
        gl_dst_alpha,
        gl_eq_rgb,
        gl_eq_alpha,
      )
    }
  }

  // Functions Declaration - rlgl functionality

  // rlgl initialization functions

  // Initialize rlgl (buffers, shaders, textures, states)
  pub fn init(width: i32, height: i32) {
    unsafe { crate::ffi::rlglInit(width, height) }
  }

  // De-initialize rlgl (buffers, shaders, textures)
  pub fn close() {
    unsafe { crate::ffi::rlglClose() }
  }

  /// Load OpenGL extensions (loader function required)
  ///
  /// # Safety
  /// TODO
  pub unsafe fn load_extensions(loader: *mut std::ffi::c_void) {
    crate::ffi::rlLoadExtensions(loader)
  }

  /// Get OpenGL procedure address
  ///
  /// # Safety
  /// TODO
  pub unsafe fn get_proc_address(proc_name: &str) -> *mut std::ffi::c_void {
    let proc_name = std::ffi::CString::new(proc_name).expect("[ERROR] Expecting a valid C string");

    crate::ffi::rlGetProcAddress(proc_name.as_ptr())
  }

  // Get current OpenGL version
  pub fn get_version() -> i32 {
    unsafe { crate::ffi::rlGetVersion() }
  }

  // Set current framebuffer width
  pub fn set_framebuffer_width(width: i32) {
    unsafe { crate::ffi::rlSetFramebufferWidth(width) }
  }

  // Get default framebuffer width
  pub fn get_framebuffer_width() -> i32 {
    unsafe { crate::ffi::rlGetFramebufferWidth() }
  }

  // Set current framebuffer height
  pub fn set_framebuffer_height(height: i32) {
    unsafe { crate::ffi::rlSetFramebufferHeight(height) }
  }

  // Get default framebuffer height
  pub fn get_framebuffer_height() -> i32 {
    unsafe { crate::ffi::rlGetFramebufferHeight() }
  }

  // Get default texture id
  pub fn get_texture_id_default() -> u32 {
    unsafe { crate::ffi::rlGetTextureIdDefault() }
  }

  // Get default shader id
  pub fn get_shader_id_default() -> u32 {
    unsafe { crate::ffi::rlGetShaderIdDefault() }
  }

  // Get default shader locations
  pub fn get_shader_locs_default() -> *mut i32 {
    unsafe { crate::ffi::rlGetShaderLocsDefault() }
  }

  // Render batch management
  // NOTE: rlgl provides a default render batch to behave like OpenGL 1.1 immediate mode but this render batch API is exposed in case of custom batches are required

  // Load a render batch system
  pub fn load_render_batch(
    num_buffers: i32,
    buffer_elements: i32,
  ) -> crate::render_batch::RenderBatch {
    unsafe { crate::ffi::rlLoadRenderBatch(num_buffers, buffer_elements) }
  }

  // Unload render batch system
  pub fn unload_render_batch(batch: crate::render_batch::RenderBatch) {
    unsafe { crate::ffi::rlUnloadRenderBatch(batch) }
  }

  // Draw render batch data (Update->Draw->Reset)
  pub fn draw_render_batch(batch: &mut crate::render_batch::RenderBatch) {
    unsafe { crate::ffi::rlDrawRenderBatch(batch) }
  }

  // Set the active render batch for rlgl (NULL for default internal)
  pub fn set_render_batch_active(batch: &mut crate::render_batch::RenderBatch) {
    unsafe { crate::ffi::rlSetRenderBatchActive(batch) }
  }

  // Update and draw internal render batch
  pub fn draw_render_batch_active() {
    unsafe { crate::ffi::rlDrawRenderBatchActive() }
  }

  // Check internal buffer overflow for a given number of vertex
  pub fn check_render_batch_limit(v_count: i32) -> bool {
    unsafe { crate::ffi::rlCheckRenderBatchLimit(v_count) }
  }

  // Set current texture for render batch and check buffers limits
  pub fn set_texture(id: u32) {
    unsafe { crate::ffi::rlSetTexture(id) }
  }

  // Vertex buffers management

  // Load vertex array (vao) if supported
  pub fn load_vertex_array() -> u32 {
    unsafe { crate::ffi::rlLoadVertexArray() }
  }

  /// Load a vertex buffer object
  ///
  /// # Safety
  /// TODO
  pub unsafe fn load_vertex_buffer(
    buffer: *const std::ffi::c_void,
    size: i32,
    dynamic: bool,
  ) -> u32 {
    crate::ffi::rlLoadVertexBuffer(buffer, size, dynamic)
  }

  /// Load vertex buffer elements object
  ///
  /// # Safety
  /// TODO
  pub unsafe fn load_vertex_buffer_element(
    buffer: *const std::ffi::c_void,
    size: i32,
    dynamic: bool,
  ) -> u32 {
    crate::ffi::rlLoadVertexBufferElement(buffer, size, dynamic)
  }

  /// Update vertex buffer object data on GPU buffer
  ///
  /// # Safety
  /// TODO
  pub unsafe fn update_vertex_buffer(
    buffer_id: u32,
    data: *const std::ffi::c_void,
    data_size: i32,
    offset: i32,
  ) {
    crate::ffi::rlUpdateVertexBuffer(buffer_id, data, data_size, offset)
  }

  /// Update vertex buffer elements data on GPU buffer
  ///
  /// # Safety
  /// TODO
  pub unsafe fn update_vertex_buffer_elements(
    id: u32,
    data: *const std::ffi::c_void,
    data_size: i32,
    offset: i32,
  ) {
    crate::ffi::rlUpdateVertexBufferElements(id, data, data_size, offset)
  }

  // Unload vertex array (vao)
  pub fn unload_vertex_array(vao_id: u32) {
    unsafe { crate::ffi::rlUnloadVertexArray(vao_id) }
  }

  // Unload vertex buffer object
  pub fn unload_vertex_buffer(vbo_id: u32) {
    unsafe { crate::ffi::rlUnloadVertexBuffer(vbo_id) }
  }

  // Set vertex attribute data configuration
  pub fn set_vertex_attribute(
    index: u32,
    comp_size: i32,
    typ: i32,
    normalized: bool,
    stride: i32,
    offset: i32,
  ) {
    unsafe { crate::ffi::rlSetVertexAttribute(index, comp_size, typ, normalized, stride, offset) }
  }

  // Set vertex attribute data divisor
  pub fn set_vertex_attribute_divisor(index: u32, divisor: i32) {
    unsafe { crate::ffi::rlSetVertexAttributeDivisor(index, divisor) }
  }

  /// Set vertex attribute default value, when attribute to provided
  ///
  /// # Safety
  /// TODO
  pub unsafe fn set_vertex_attribute_default(
    loc_index: i32,
    value: *const std::ffi::c_void,
    attrib_type: i32,
    count: i32,
  ) {
    crate::ffi::rlSetVertexAttributeDefault(loc_index, value, attrib_type, count)
  }

  // Draw vertex array (currently active vao)
  pub fn draw_vertex_array(offset: i32, count: i32) {
    unsafe { crate::ffi::rlDrawVertexArray(offset, count) }
  }

  /// Draw vertex array elements
  ///
  /// # Safety
  /// TODO
  pub unsafe fn draw_vertex_array_elements(
    offset: i32,
    count: i32,
    buffer: *const std::ffi::c_void,
  ) {
    crate::ffi::rlDrawVertexArrayElements(offset, count, buffer)
  }

  // Draw vertex array (currently active vao) with instancing
  pub fn draw_vertex_array_instanced(offset: i32, count: i32, instances: i32) {
    unsafe { crate::ffi::rlDrawVertexArrayInstanced(offset, count, instances) }
  }

  /// Draw vertex array elements with instancing
  ///
  /// # Safety
  /// TODO
  pub unsafe fn draw_vertex_array_elements_instanced(
    offset: i32,
    count: i32,
    buffer: *const std::ffi::c_void,
    instances: i32,
  ) {
    crate::ffi::rlDrawVertexArrayElementsInstanced(offset, count, buffer, instances)
  }

  // Textures management

  /// Load texture data
  ///
  /// # Safety
  /// TODO
  pub unsafe fn load_texture(
    data: *const std::ffi::c_void,
    width: i32,
    height: i32,
    format: i32,
    mipmap_count: i32,
  ) -> u32 {
    crate::ffi::rlLoadTexture(data, width, height, format, mipmap_count)
  }

  // Load depth texture/renderbuffer (to be attached to fbo)
  pub fn load_texture_depth(width: i32, height: i32, use_render_buffer: bool) -> u32 {
    unsafe { crate::ffi::rlLoadTextureDepth(width, height, use_render_buffer) }
  }

  /// Load texture cubemap data
  ///
  /// # Safety
  /// TODO
  pub unsafe fn load_texture_cubemap(
    data: *const std::ffi::c_void,
    size: i32,
    format: i32,
    mipmap_count: i32,
  ) -> u32 {
    crate::ffi::rlLoadTextureCubemap(data, size, format, mipmap_count)
  }

  /// Update texture with new data on GPU
  ///
  /// # Safety
  /// TODO
  pub unsafe fn update_texture(
    id: u32,
    offset_x: i32,
    offset_y: i32,
    width: i32,
    height: i32,
    format: i32,
    data: *const std::ffi::c_void,
  ) {
    crate::ffi::rlUpdateTexture(id, offset_x, offset_y, width, height, format, data)
  }

  /// Get OpenGL internal formats
  ///
  /// # Safety
  /// TODO
  pub unsafe fn get_gl_texture_formats(
    format: i32,
    gl_internal_format: &mut u32,
    gl_format: &mut u32,
    gl_type: &mut u32,
  ) {
    crate::ffi::rlGetGlTextureFormats(format, gl_internal_format, gl_format, gl_type)
  }

  // Get name string for pixel format
  pub fn get_pixel_format_name(format: crate::pixel_format::PixelFormat) -> &'static str {
    unsafe {
      let ptr = crate::ffi::rlGetPixelFormatName(format);

      std::ffi::CStr::from_ptr(ptr)
        .to_str()
        .expect("[ERROR] Expecting a valid string")
    }
  }

  // Unload texture from GPU memory
  pub fn unload_texture(id: u32) {
    unsafe { crate::ffi::rlUnloadTexture(id) }
  }

  // Generate mipmap data for selected texture
  pub fn gen_texture_mipmaps(id: u32, width: i32, height: i32, format: i32, mipmaps: &mut [i32]) {
    unsafe { crate::ffi::rlGenTextureMipmaps(id, width, height, format, mipmaps.as_mut_ptr()) }
  }

  // Read texture pixel data
  pub fn read_texture_pixels(
    id: u32,
    width: i32,
    height: i32,
    format: i32,
  ) -> *mut std::ffi::c_void {
    unsafe { crate::ffi::rlReadTexturePixels(id, width, height, format) }
  }

  // Read screen pixel data (color buffer)
  pub fn read_screen_pixels(width: i32, height: i32) -> Vec<u8> {
    unsafe {
      let ptr = crate::ffi::rlReadScreenPixels(width, height);
      let length = (width * height) as usize;

      Vec::from_raw_parts(ptr, length, length)
    }
  }

  // Buffer management

  // Bind image texture
  pub fn bind_image_texture(id: u32, index: u32, format: i32, readonly: bool) {
    unsafe { crate::ffi::rlBindImageTexture(id, index, format, readonly) }
  }

  // Framebuffer management (fbo)

  // Load an empty framebuffer
  pub fn load_framebuffer() -> u32 {
    unsafe { crate::ffi::rlLoadFramebuffer() }
  }

  // Attach texture/renderbuffer to a framebuffer
  pub fn framebuffer_attach(id: u32, tex_id: u32, attach_type: i32, tex_type: i32, mip_level: i32) {
    unsafe { crate::ffi::rlFramebufferAttach(id, tex_id, attach_type, tex_type, mip_level) }
  }

  // Verify framebuffer is complete
  pub fn framebuffer_complete(id: u32) -> bool {
    unsafe { crate::ffi::rlFramebufferComplete(id) }
  }

  // Delete framebuffer from GPU
  pub fn unload_framebuffer(id: u32) {
    unsafe { crate::ffi::rlUnloadFramebuffer(id) }
  }

  // WARNING: Copy and resize framebuffer functionality only defined for software backend

  /// Copy framebuffer pixel data to internal buffer
  ///
  /// # Safety
  /// TODO
  pub unsafe fn copy_framebuffer(
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    format: i32,
    pixels: *mut std::ffi::c_void,
  ) {
    crate::ffi::rlCopyFramebuffer(x, y, width, height, format, pixels)
  }

  // Resize internal framebuffer
  pub fn resize_framebuffer(width: i32, height: i32) {
    unsafe { crate::ffi::rlResizeFramebuffer(width, height) }
  }

  // Shaders management

  // Load (compile) shader and return shader id
  pub fn load_shader(code: &str, typ: crate::gl_shader::GlShader) -> u32 {
    let code = std::ffi::CString::new(code).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::rlLoadShader(code.as_ptr(), typ) }
  }

  // Load shader from code strings
  pub fn load_shader_program(vs_code: &str, fs_code: &str) -> u32 {
    let vs_code = std::ffi::CString::new(vs_code).expect("[ERROR] Expecting a valid string");
    let fs_code = std::ffi::CString::new(fs_code).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::rlLoadShaderProgram(vs_code.as_ptr(), fs_code.as_ptr()) }
  }

  // Load shader program, using already loaded shader ids
  pub fn load_shader_program_ex(vs_id: u32, fs_id: u32) -> u32 {
    unsafe { crate::ffi::rlLoadShaderProgramEx(vs_id, fs_id) }
  }

  // Load compute shader program
  pub fn load_shader_program_compute(cs_id: u32) -> u32 {
    unsafe { crate::ffi::rlLoadShaderProgramCompute(cs_id) }
  }

  // Unload shader, loaded with Rl::load_shader()
  pub fn unload_shader(id: u32) {
    unsafe { crate::ffi::rlUnloadShader(id) }
  }

  // Unload shader program
  pub fn unload_shader_program(id: u32) {
    unsafe { crate::ffi::rlUnloadShaderProgram(id) }
  }

  // Get shader location uniform, requires shader program id
  pub fn get_location_uniform(id: u32, uniform_name: &str) -> i32 {
    let uniform_name =
      std::ffi::CString::new(uniform_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::rlGetLocationUniform(id, uniform_name.as_ptr()) }
  }

  // Get shader location attribute, requires shader program id
  pub fn get_location_attrib(id: u32, attrib_name: &str) -> i32 {
    let attrib_name =
      std::ffi::CString::new(attrib_name).expect("[ERROR] Expecting a valid string");

    unsafe { crate::ffi::rlGetLocationAttrib(id, attrib_name.as_ptr()) }
  }

  /// Set shader value uniform
  ///
  /// # Safety
  /// TODO
  pub unsafe fn set_uniform(
    loc_index: i32,
    value: *const std::ffi::c_void,
    uniform_type: i32,
    count: i32,
  ) {
    crate::ffi::rlSetUniform(loc_index, value, uniform_type, count)
  }

  // Set shader value matrix
  pub fn set_uniform_matrix(loc_index: i32, mat: crate::matrix::Matrix) {
    unsafe { crate::ffi::rlSetUniformMatrix(loc_index, mat) }
  }

  // Set shader value matrices
  pub fn set_uniform_matrices(loc_index: i32, mat: &[crate::matrix::Matrix]) {
    unsafe { crate::ffi::rlSetUniformMatrices(loc_index, mat.as_ptr(), mat.len() as i32) }
  }

  // Set shader value sampler
  pub fn set_uniform_sampler(loc_index: i32, texture_id: u32) {
    unsafe { crate::ffi::rlSetUniformSampler(loc_index, texture_id) }
  }

  // Set shader currently active (id and locations)
  pub fn set_shader(id: u32, locs: &[i32]) {
    unsafe { crate::ffi::rlSetShader(id, locs.as_ptr()) }
  }

  // Compute shader management

  // Dispatch compute shader (equivalent to *draw* for graphics pipeline)
  pub fn compute_shader_dispatch(group_x: u32, group_y: u32, group_z: u32) {
    unsafe { crate::ffi::rlComputeShaderDispatch(group_x, group_y, group_z) }
  }

  // Shader buffer storage object management (ssbo)

  /// Load shader storage buffer object (SSBO)
  ///
  /// # Safety
  /// TODO
  pub unsafe fn load_shader_buffer(
    size: u32,
    data: *const std::ffi::c_void,
    usage_hint: i32,
  ) -> u32 {
    crate::ffi::rlLoadShaderBuffer(size, data, usage_hint)
  }

  // Unload shader storage buffer object (SSBO)
  pub fn unload_shader_buffer(ssbo_id: u32) {
    unsafe { crate::ffi::rlUnloadShaderBuffer(ssbo_id) }
  }

  /// Update SSBO buffer data
  ///
  /// # Safety
  /// TODO
  pub unsafe fn update_shader_buffer(
    id: u32,
    data: *const std::ffi::c_void,
    data_size: u32,
    offset: u32,
  ) {
    crate::ffi::rlUpdateShaderBuffer(id, data, data_size, offset)
  }

  // Bind SSBO buffer
  pub fn bind_shader_buffer(id: u32, index: u32) {
    unsafe { crate::ffi::rlBindShaderBuffer(id, index) }
  }

  /// Read SSBO buffer data (GPU->CPU)
  ///
  /// # Safety
  /// TODO
  pub unsafe fn read_shader_buffer(id: u32, dest: *mut std::ffi::c_void, count: u32, offset: u32) {
    crate::ffi::rlReadShaderBuffer(id, dest, count, offset)
  }

  // Copy SSBO data between buffers
  pub fn copy_shader_buffer(
    dest_id: u32,
    src_id: u32,
    dest_offset: u32,
    src_offset: u32,
    count: u32,
  ) {
    unsafe { crate::ffi::rlCopyShaderBuffer(dest_id, src_id, dest_offset, src_offset, count) }
  }

  // Get SSBO buffer size
  pub fn get_shader_buffer_size(id: u32) -> u32 {
    unsafe { crate::ffi::rlGetShaderBufferSize(id) }
  }

  // Matrix state management

  // Get internal modelview matrix
  pub fn get_matrix_modelview() -> crate::matrix::Matrix {
    unsafe { crate::ffi::rlGetMatrixModelview() }
  }

  // Get internal projection matrix
  pub fn get_matrix_projection() -> crate::matrix::Matrix {
    unsafe { crate::ffi::rlGetMatrixProjection() }
  }

  // Get internal accumulated transform matrix
  pub fn get_matrix_transform() -> crate::matrix::Matrix {
    unsafe { crate::ffi::rlGetMatrixTransform() }
  }

  // Get internal projection matrix for stereo render (selected eye)
  pub fn get_matrix_projection_stereo(eye: i32) -> crate::matrix::Matrix {
    unsafe { crate::ffi::rlGetMatrixProjectionStereo(eye) }
  }

  // Get internal view offset matrix for stereo render (selected eye)
  pub fn get_matrix_view_offset_stereo(eye: i32) -> crate::matrix::Matrix {
    unsafe { crate::ffi::rlGetMatrixViewOffsetStereo(eye) }
  }

  // Set a custom projection matrix (replaces internal projection matrix)
  pub fn set_matrix_projection(proj: crate::matrix::Matrix) {
    unsafe { crate::ffi::rlSetMatrixProjection(proj) }
  }

  // Set a custom modelview matrix (replaces internal modelview matrix)
  pub fn set_matrix_modelview(view: crate::matrix::Matrix) {
    unsafe { crate::ffi::rlSetMatrixModelview(view) }
  }

  // Set eyes projection matrices for stereo rendering
  pub fn set_matrix_projection_stereo(right: crate::matrix::Matrix, left: crate::matrix::Matrix) {
    unsafe { crate::ffi::rlSetMatrixProjectionStereo(right, left) }
  }

  // Set eyes view offsets matrices for stereo rendering
  pub fn set_matrix_view_offset_stereo(right: crate::matrix::Matrix, left: crate::matrix::Matrix) {
    unsafe { crate::ffi::rlSetMatrixViewOffsetStereo(right, left) }
  }
}
