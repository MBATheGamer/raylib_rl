unsafe extern "C" {
  //------------------------------------------------------------------------------------
  // Functions Declaration - Matrix operations
  //------------------------------------------------------------------------------------
  pub fn rlMatrixMode(mode: crate::matrix_mode::MatrixMode);
  pub fn rlPushMatrix();
  pub fn rlPopMatrix();
  pub fn rlLoadIdentity();
  pub fn rlTranslatef(x: std::ffi::c_float, y: std::ffi::c_float, z: std::ffi::c_float);
  pub fn rlRotatef(
    angle: std::ffi::c_float,
    x: std::ffi::c_float,
    y: std::ffi::c_float,
    z: std::ffi::c_float,
  );
  pub fn rlScalef(x: std::ffi::c_float, y: std::ffi::c_float, z: std::ffi::c_float);
  pub fn rlMultMatrixf(matf: *const std::ffi::c_float);
  pub fn rlFrustum(
    left: std::ffi::c_double,
    right: std::ffi::c_double,
    bottom: std::ffi::c_double,
    top: std::ffi::c_double,
    znear: std::ffi::c_double,
    zfar: std::ffi::c_double,
  );
  pub fn rlOrtho(
    left: std::ffi::c_double,
    right: std::ffi::c_double,
    bottom: std::ffi::c_double,
    top: std::ffi::c_double,
    znear: std::ffi::c_double,
    zfar: std::ffi::c_double,
  );
  pub fn rlViewport(
    x: std::ffi::c_int,
    y: std::ffi::c_int,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
  );
  pub fn rlSetClipPlanes(near_plane: std::ffi::c_double, far_plane: std::ffi::c_double);
  pub fn rlGetCullDistanceNear() -> std::ffi::c_double;
  pub fn rlGetCullDistanceFar() -> std::ffi::c_double;

  //------------------------------------------------------------------------------------
  // Functions Declaration - Vertex level operations
  //------------------------------------------------------------------------------------
  pub fn rlBegin(mode: crate::draw_mode::DrawMode);
  pub fn rlEnd();
  pub fn rlVertex2i(x: std::ffi::c_int, y: std::ffi::c_int);
  pub fn rlVertex2f(x: std::ffi::c_float, y: std::ffi::c_float);
  pub fn rlVertex3f(x: std::ffi::c_float, y: std::ffi::c_float, z: std::ffi::c_float);
  pub fn rlTexCoord2f(x: std::ffi::c_float, y: std::ffi::c_float);
  pub fn rlNormal3f(x: std::ffi::c_float, y: std::ffi::c_float, z: std::ffi::c_float);
  pub fn rlColor4ub(
    red: std::ffi::c_uchar,
    green: std::ffi::c_uchar,
    blue: std::ffi::c_uchar,
    alpha: std::ffi::c_uchar,
  );
  pub fn rlColor3f(x: std::ffi::c_float, y: std::ffi::c_float, z: std::ffi::c_float);
  pub fn rlColor4f(
    x: std::ffi::c_float,
    y: std::ffi::c_float,
    z: std::ffi::c_float,
    w: std::ffi::c_float,
  );

  //------------------------------------------------------------------------------------
  // Functions Declaration - OpenGL style functions (common to 1.1, 3.3+, ES2)
  // NOTE: This functions are used to completely abstract raylib code from OpenGL layer,
  // some of them are direct wrappers over OpenGL calls, some others are custom
  //------------------------------------------------------------------------------------

  // Vertex buffers state
  pub fn rlEnableVertexArray(vao_id: std::ffi::c_uint) -> bool;
  pub fn rlDisableVertexArray();
  pub fn rlEnableVertexBuffer(id: std::ffi::c_uint);
  pub fn rlDisableVertexBuffer();
  pub fn rlEnableVertexBufferElement(id: std::ffi::c_uint);
  pub fn rlDisableVertexBufferElement();
  pub fn rlEnableVertexAttribute(index: std::ffi::c_uint);
  pub fn rlDisableVertexAttribute(index: std::ffi::c_uint);
  pub fn rlEnableStatePointer(vertex_attrib_type: std::ffi::c_int, buffer: *mut std::ffi::c_void);
  pub fn rlDisableStatePointer(vertex_attrib_type: std::ffi::c_int);

  // Textures state
  pub fn rlActiveTextureSlot(slot: std::ffi::c_int);
  pub fn rlEnableTexture(id: std::ffi::c_uint);
  pub fn rlDisableTexture();
  pub fn rlEnableTextureCubemap(id: std::ffi::c_uint);
  pub fn rlDisableTextureCubemap();
  pub fn rlTextureParameters(id: std::ffi::c_uint, param: std::ffi::c_int, value: std::ffi::c_int);
  pub fn rlCubemapParameters(id: std::ffi::c_uint, param: std::ffi::c_int, value: std::ffi::c_int);

  // Shader state
  pub fn rlEnableShader(id: std::ffi::c_uint);
  pub fn rlDisableShader();

  // Framebuffer state
  pub fn rlEnableFramebuffer(id: std::ffi::c_uint);
  pub fn rlDisableFramebuffer();
  pub fn rlGetActiveFramebuffer() -> std::ffi::c_uint;
  pub fn rlActiveDrawBuffers(count: std::ffi::c_int);
  pub fn rlBlitFramebuffer(
    src_x: std::ffi::c_int,
    src_y: std::ffi::c_int,
    src_width: std::ffi::c_int,
    src_height: std::ffi::c_int,
    dst_x: std::ffi::c_int,
    dst_y: std::ffi::c_int,
    dst_width: std::ffi::c_int,
    dst_height: std::ffi::c_int,
    buffer_mask: std::ffi::c_int,
  );
  pub fn rlBindFramebuffer(target: std::ffi::c_uint, framebuffer: std::ffi::c_uint);

  // General render state
  pub fn rlEnableColorBlend();
  pub fn rlDisableColorBlend();
  pub fn rlEnableDepthTest();
  pub fn rlDisableDepthTest();
  pub fn rlEnableDepthMask();
  pub fn rlDisableDepthMask();
  pub fn rlEnableBackfaceCulling();
  pub fn rlDisableBackfaceCulling();
  pub fn rlColorMask(red: bool, green: bool, blue: bool, alpha: bool);
  pub fn rlSetCullFace(mode: crate::cull_mode::CullMode);
  pub fn rlEnableScissorTest();
  pub fn rlDisableScissorTest();
  pub fn rlScissor(
    x: std::ffi::c_int,
    y: std::ffi::c_int,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
  );
  pub fn rlEnablePointMode();
  pub fn rlDisablePointMode();
  pub fn rlSetPointSize(size: std::ffi::c_float);
  pub fn rlGetPointSize() -> std::ffi::c_float;
  pub fn rlEnableWireMode();
  pub fn rlDisableWireMode();
  pub fn rlSetLineWidth(width: std::ffi::c_float);
  pub fn rlGetLineWidth() -> std::ffi::c_float;
  pub fn rlEnableSmoothLines();
  pub fn rlDisableSmoothLines();
  pub fn rlEnableStereoRender();
  pub fn rlDisableStereoRender();
  pub fn rlIsStereoRenderEnabled() -> bool;

  pub fn rlClearColor(
    red: std::ffi::c_uchar,
    green: std::ffi::c_uchar,
    blue: std::ffi::c_uchar,
    alpha: std::ffi::c_uchar,
  );
  pub fn rlClearScreenBuffers();
  pub fn rlCheckErrors();
  pub fn rlSetBlendMode(mode: crate::blend_mode::BlendMode);
  pub fn rlSetBlendFactors(
    glSrcFactor: std::ffi::c_int,
    glDstFactor: std::ffi::c_int,
    glEquation: std::ffi::c_int,
  );
  pub fn rlSetBlendFactorsSeparate(
    gl_src_rgb: std::ffi::c_int,
    gl_dst_rgb: std::ffi::c_int,
    gl_src_alpha: std::ffi::c_int,
    gl_dst_alpha: std::ffi::c_int,
    gl_eq_rgb: std::ffi::c_int,
    gl_eq_alpha: std::ffi::c_int,
  );

  //------------------------------------------------------------------------------------
  // Functions Declaration - rlgl functionality
  //------------------------------------------------------------------------------------

  // rlgl initialization functions
  pub fn rlglInit(width: std::ffi::c_int, height: std::ffi::c_int);
  pub fn rlglClose();
  pub fn rlLoadExtensions(loader: *mut std::ffi::c_void);
  pub fn rlGetProcAddress(proc_name: *const std::ffi::c_char) -> *mut std::ffi::c_void;
  pub fn rlGetVersion() -> std::ffi::c_int;
  pub fn rlSetFramebufferWidth(width: std::ffi::c_int);
  pub fn rlGetFramebufferWidth() -> std::ffi::c_int;
  pub fn rlSetFramebufferHeight(height: std::ffi::c_int);
  pub fn rlGetFramebufferHeight() -> std::ffi::c_int;

  pub fn rlGetTextureIdDefault() -> std::ffi::c_uint;
  pub fn rlGetShaderIdDefault() -> std::ffi::c_uint;
  pub fn rlGetShaderLocsDefault() -> *mut std::ffi::c_int;

  // Render batch management
  // NOTE: rlgl provides a default render batch to behave like OpenGL 1.1 immediate mode
  // but this render batch API is exposed in case of custom batches are required
  pub fn rlLoadRenderBatch(
    num_buffers: std::ffi::c_int,
    buffer_elements: std::ffi::c_int,
  ) -> crate::render_batch::RenderBatch;
  pub fn rlUnloadRenderBatch(batch: crate::render_batch::RenderBatch);
  pub fn rlDrawRenderBatch(batch: *mut crate::render_batch::RenderBatch);
  pub fn rlSetRenderBatchActive(batch: *mut crate::render_batch::RenderBatch);
  pub fn rlDrawRenderBatchActive();
  pub fn rlCheckRenderBatchLimit(v_count: std::ffi::c_int) -> bool;

  pub fn rlSetTexture(id: std::ffi::c_uint);

  // Vertex buffers management
  pub fn rlLoadVertexArray() -> std::ffi::c_uint;
  pub fn rlLoadVertexBuffer(
    buffer: *const std::ffi::c_void,
    size: std::ffi::c_int,
    dynamic: bool,
  ) -> std::ffi::c_uint;
  pub fn rlLoadVertexBufferElement(
    buffer: *const std::ffi::c_void,
    size: std::ffi::c_int,
    dynamic: bool,
  ) -> std::ffi::c_uint;
  pub fn rlUpdateVertexBuffer(
    buffer_id: std::ffi::c_uint,
    data: *const std::ffi::c_void,
    data_size: std::ffi::c_int,
    offset: std::ffi::c_int,
  );
  pub fn rlUpdateVertexBufferElements(
    id: std::ffi::c_uint,
    data: *const std::ffi::c_void,
    data_size: std::ffi::c_int,
    offset: std::ffi::c_int,
  );
  pub fn rlUnloadVertexArray(vao_id: std::ffi::c_uint);
  pub fn rlUnloadVertexBuffer(vbo_id: std::ffi::c_uint);
  pub fn rlSetVertexAttribute(
    index: std::ffi::c_uint,
    comp_size: std::ffi::c_int,
    typ: std::ffi::c_int,
    normalized: bool,
    stride: std::ffi::c_int,
    offset: std::ffi::c_int,
  );
  pub fn rlSetVertexAttributeDivisor(index: std::ffi::c_uint, divisor: std::ffi::c_int);
  pub fn rlSetVertexAttributeDefault(
    loc_index: std::ffi::c_int,
    value: *const std::ffi::c_void,
    attrib_type: std::ffi::c_int,
    count: std::ffi::c_int,
  );
  pub fn rlDrawVertexArray(offset: std::ffi::c_int, count: std::ffi::c_int);
  pub fn rlDrawVertexArrayElements(
    offset: std::ffi::c_int,
    count: std::ffi::c_int,
    buffer: *const std::ffi::c_void,
  );
  pub fn rlDrawVertexArrayInstanced(
    offset: std::ffi::c_int,
    count: std::ffi::c_int,
    instances: std::ffi::c_int,
  );
  pub fn rlDrawVertexArrayElementsInstanced(
    offset: std::ffi::c_int,
    count: std::ffi::c_int,
    buffer: *const std::ffi::c_void,
    instances: std::ffi::c_int,
  );

  // Textures management
  pub fn rlLoadTexture(
    data: *const std::ffi::c_void,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: std::ffi::c_int,
    mipmap_count: std::ffi::c_int,
  ) -> std::ffi::c_uint;
  pub fn rlLoadTextureDepth(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    use_render_buffer: bool,
  ) -> std::ffi::c_uint;
  pub fn rlLoadTextureCubemap(
    data: *const std::ffi::c_void,
    size: std::ffi::c_int,
    format: std::ffi::c_int,
    mipmap_count: std::ffi::c_int,
  ) -> std::ffi::c_uint;
  pub fn rlUpdateTexture(
    id: std::ffi::c_uint,
    offset_x: std::ffi::c_int,
    offset_y: std::ffi::c_int,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: std::ffi::c_int,
    data: *const std::ffi::c_void,
  );
  pub fn rlGetGlTextureFormats(
    format: std::ffi::c_int,
    gl_internal_format: *mut std::ffi::c_uint,
    gl_format: *mut std::ffi::c_uint,
    gl_type: *mut std::ffi::c_uint,
  );
  pub fn rlGetPixelFormatName(format: crate::pixel_format::PixelFormat) -> *const std::ffi::c_char;
  pub fn rlUnloadTexture(id: std::ffi::c_uint);
  pub fn rlGenTextureMipmaps(
    id: std::ffi::c_uint,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: std::ffi::c_int,
    mipmaps: *mut std::ffi::c_int,
  );
  pub fn rlReadTexturePixels(
    id: std::ffi::c_uint,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: std::ffi::c_int,
  ) -> *mut std::ffi::c_void;
  pub fn rlReadScreenPixels(
    width: std::ffi::c_int,
    height: std::ffi::c_int,
  ) -> *mut std::ffi::c_uchar;

  // Buffer management
  pub fn rlBindImageTexture(
    id: std::ffi::c_uint,
    index: std::ffi::c_uint,
    format: std::ffi::c_int,
    readonly: bool,
  );

  // Framebuffer management (fbo)
  pub fn rlLoadFramebuffer() -> std::ffi::c_uint;
  pub fn rlFramebufferAttach(
    id: std::ffi::c_uint,
    tex_id: std::ffi::c_uint,
    attach_type: std::ffi::c_int,
    tex_type: std::ffi::c_int,
    mip_level: std::ffi::c_int,
  );
  pub fn rlFramebufferComplete(id: std::ffi::c_uint) -> bool;
  pub fn rlUnloadFramebuffer(id: std::ffi::c_uint);
  // WARNING: Copy and resize framebuffer functionality only defined for software backend
  pub fn rlCopyFramebuffer(
    x: std::ffi::c_int,
    y: std::ffi::c_int,
    width: std::ffi::c_int,
    height: std::ffi::c_int,
    format: std::ffi::c_int,
    pixels: *mut std::ffi::c_void,
  );
  pub fn rlResizeFramebuffer(width: std::ffi::c_int, height: std::ffi::c_int);

  // Shaders management
  pub fn rlLoadShader(
    code: *const std::ffi::c_char,
    typ: crate::gl_shader::GlShader,
  ) -> std::ffi::c_uint;
  pub fn rlLoadShaderProgram(
    vs_code: *const std::ffi::c_char,
    fs_code: *const std::ffi::c_char,
  ) -> std::ffi::c_uint;
  pub fn rlLoadShaderProgramEx(
    vs_id: std::ffi::c_uint,
    fs_id: std::ffi::c_uint,
  ) -> std::ffi::c_uint;
  pub fn rlLoadShaderProgramCompute(cs_id: std::ffi::c_uint) -> std::ffi::c_uint;
  pub fn rlUnloadShader(id: std::ffi::c_uint);
  pub fn rlUnloadShaderProgram(id: std::ffi::c_uint);
  pub fn rlGetLocationUniform(
    id: std::ffi::c_uint,
    uniform_name: *const std::ffi::c_char,
  ) -> std::ffi::c_int;
  pub fn rlGetLocationAttrib(
    id: std::ffi::c_uint,
    attrib_name: *const std::ffi::c_char,
  ) -> std::ffi::c_int;
  pub fn rlSetUniform(
    loc_index: std::ffi::c_int,
    value: *const std::ffi::c_void,
    uniform_type: std::ffi::c_int,
    count: std::ffi::c_int,
  );
  pub fn rlSetUniformMatrix(loc_index: std::ffi::c_int, mat: crate::matrix::Matrix);
  pub fn rlSetUniformMatrices(
    loc_index: std::ffi::c_int,
    mat: *const crate::matrix::Matrix,
    count: std::ffi::c_int,
  );
  pub fn rlSetUniformSampler(loc_index: std::ffi::c_int, texture_id: std::ffi::c_uint);
  pub fn rlSetShader(id: std::ffi::c_uint, locs: *const std::ffi::c_int);

  // Compute shader management
  pub fn rlComputeShaderDispatch(
    group_x: std::ffi::c_uint,
    group_y: std::ffi::c_uint,
    group_z: std::ffi::c_uint,
  );

  // Shader buffer storage object management (ssbo)
  pub fn rlLoadShaderBuffer(
    size: std::ffi::c_uint,
    data: *const std::ffi::c_void,
    usage_hint: std::ffi::c_int,
  ) -> std::ffi::c_uint;
  pub fn rlUnloadShaderBuffer(ssboId: std::ffi::c_uint);
  pub fn rlUpdateShaderBuffer(
    id: std::ffi::c_uint,
    data: *const std::ffi::c_void,
    data_size: std::ffi::c_uint,
    offset: std::ffi::c_uint,
  );
  pub fn rlBindShaderBuffer(id: std::ffi::c_uint, index: std::ffi::c_uint);
  pub fn rlReadShaderBuffer(
    id: std::ffi::c_uint,
    dest: *mut std::ffi::c_void,
    count: std::ffi::c_uint,
    offset: std::ffi::c_uint,
  );
  pub fn rlCopyShaderBuffer(
    dest_id: std::ffi::c_uint,
    src_id: std::ffi::c_uint,
    dest_offset: std::ffi::c_uint,
    src_offset: std::ffi::c_uint,
    count: std::ffi::c_uint,
  );
  pub fn rlGetShaderBufferSize(id: std::ffi::c_uint) -> std::ffi::c_uint;

  // Matrix state management
  pub fn rlGetMatrixModelview() -> crate::matrix::Matrix;
  pub fn rlGetMatrixProjection() -> crate::matrix::Matrix;
  pub fn rlGetMatrixTransform() -> crate::matrix::Matrix;
  pub fn rlGetMatrixProjectionStereo(eye: std::ffi::c_int) -> crate::matrix::Matrix;
  pub fn rlGetMatrixViewOffsetStereo(eye: std::ffi::c_int) -> crate::matrix::Matrix;
  pub fn rlSetMatrixProjection(proj: crate::matrix::Matrix);
  pub fn rlSetMatrixModelview(view: crate::matrix::Matrix);
  pub fn rlSetMatrixProjectionStereo(right: crate::matrix::Matrix, left: crate::matrix::Matrix);
  pub fn rlSetMatrixViewOffsetStereo(right: crate::matrix::Matrix, left: crate::matrix::Matrix);

  // Quick and dirty cube/quad buffers load->draw->unload

  // Load and draw a cube
  // pub fn rlLoadDrawCube();
  // Load and draw a quad
  // pub fn rlLoadDrawQuad();
}
