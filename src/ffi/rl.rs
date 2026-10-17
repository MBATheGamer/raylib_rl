unsafe extern "C" {
  // Choose the current matrix to be transformed
  pub fn rlMatrixMode(mode: crate::matrix_mode::MatrixMode);
  // Push the current matrix to stack
  pub fn rlPushMatrix();
  // Pop latest inserted matrix from stack
  pub fn rlPopMatrix();
  // Reset current matrix to identity matrix
  // pub fn rlLoadIdentity();
  // Multiply the current matrix by a translation matrix
  pub fn rlTranslatef(x: f32, y: f32, z: f32);
  // Multiply the current matrix by a rotation matrix
  pub fn rlRotatef(angle: f32, x: f32, y: f32, z: f32);
  // Multiply the current matrix by a scaling matrix
  // pub fn rlScalef(x: f32, y: f32, z: f32);
  // Multiply the current matrix by another matrix
  // pub fn rlMultMatrixf(matf: *const f32);
  // pub fn rlFrustum(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64);
  // pub fn rlOrtho(left: f64, right: f64, bottom: f64, top: f64, znear: f64, zfar: f64);
  // Set the viewport area
  // pub fn rlViewport(x: i32, y: i32, width: i32, height: i32);
  // Set clip planes distances
  // pub fn rlSetClipPlanes(nearPlane: f64, farPlane: f64);
  // Get cull plane distance near
  // pub fn rlGetCullDistanceNear() -> f64;
  // Get cull plane distance far
  // pub fn rlGetCullDistanceFar() -> f64;
  //------------------------------------------------------------------------------------
  // Functions Declaration - Vertex level operations

  //------------------------------------------------------------------------------------
  // Initialize drawing mode (how to organize vertex)
  // pub fn rlBegin(mode: i32);
  // Finish vertex providing
  // pub fn rlEnd();
  // Define one vertex (position) - 2 int
  // pub fn rlVertex2i(x: i32, y: i32);
  // Define one vertex (position) - 2 float
  // pub fn rlVertex2f(x: f32, y: f32);
  // Define one vertex (position) - 3 float
  // pub fn rlVertex3f(x: f32, y: f32, z: f32);
  // Define one vertex (texture coordinate) - 2 float
  // pub fn rlTexCoord2f(x: f32, y: f32);
  // Define one vertex (normal) - 3 float
  // pub fn rlNormal3f(x: f32, y: f32, z: f32);
  // Define one vertex (color) - 4 byte
  // pub fn rlColor4ub(red: u8, green: u8, blue: u8, alpha: u8);
  // Define one vertex (color) - 3 float
  // pub fn rlColor3f(x: f32, y: f32, z: f32);
  // Define one vertex (color) - 4 float
  // pub fn rlColor4f(x: f32, y: f32, z: f32, w: f32);

  //------------------------------------------------------------------------------------
  // Functions Declaration - OpenGL style functions (common to 1.1, 3.3+, ES2)

  // NOTE: This functions are used to completely abstract raylib code from OpenGL layer,

  // some of them are direct wrappers over OpenGL calls, some others are custom

  //------------------------------------------------------------------------------------

  // Vertex buffers state

  // Enable vertex array (VAO, if supported)
  // pub fn rlEnableVertexArray(vaoId: u32) -> bool;
  // Disable vertex array (VAO, if supported)
  // pub fn rlDisableVertexArray();
  // Enable vertex buffer (VBO)
  // pub fn rlEnableVertexBuffer(id: u32);
  // Disable vertex buffer (VBO)
  // pub fn rlDisableVertexBuffer();
  // Enable vertex buffer element (VBO element)
  // pub fn rlEnableVertexBufferElement(id: u32);
  // Disable vertex buffer element (VBO element)
  // pub fn rlDisableVertexBufferElement();
  // Enable vertex attribute index
  // pub fn rlEnableVertexAttribute(index: u32);
  // Disable vertex attribute index
  // pub fn rlDisableVertexAttribute(index: u32);
  // Enable attribute state pointer
  // pub fn rlEnableStatePointer(vertexAttribType: i32, buffer: *mut c_void);
  // Disable attribute state pointer
  // pub fn rlDisableStatePointer(vertexAttribType: i32);

  // Textures state

  // Select and active a texture slot
  // pub fn rlActiveTextureSlot(slot: i32);
  // Enable texture
  // pub fn rlEnableTexture(id: u32);
  // Disable texture
  // pub fn rlDisableTexture();
  // Enable texture cubemap
  // pub fn rlEnableTextureCubemap(id: u32);
  // Disable texture cubemap
  // pub fn rlDisableTextureCubemap();
  // Set texture parameters (filter, wrap)
  // pub fn rlTextureParameters(id: u32, param: i32, value: i32);
  // Set cubemap parameters (filter, wrap)
  // pub fn rlCubemapParameters(id: u32, param: i32, value: i32);

  // Shader state

  // Enable shader program
  // pub fn rlEnableShader(id: u32);
  // Disable shader program
  // pub fn rlDisableShader();

  // Framebuffer state

  // Enable render texture (fbo)
  // pub fn rlEnableFramebuffer(id: u32);
  // Disable render texture (fbo), return to default framebuffer
  // pub fn rlDisableFramebuffer();
  // Get the currently active render texture (fbo), 0 for default framebuffer
  // pub fn rlGetActiveFramebuffer() -> u32;
  // Activate multiple draw color buffers
  // pub fn rlActiveDrawBuffers(count: i32);
  // Blit active framebuffer to main framebuffer
  // pub fn rlBlitFramebuffer(srcX: i32, srcY: i32, srcWidth: i32, srcHeight: i32, dstX: i32, dstY: i32, dstWidth: i32, dstHeight: i32, bufferMask: i32);
  // Bind framebuffer (FBO)
  // pub fn rlBindFramebuffer(target: u32, framebuffer: u32);

  // General render state

  // Enable color blending
  // pub fn rlEnableColorBlend();
  // Disable color blending
  // pub fn rlDisableColorBlend();
  // Enable depth test
  // pub fn rlEnableDepthTest();
  // Disable depth test
  // pub fn rlDisableDepthTest();
  // Enable depth write
  // pub fn rlEnableDepthMask();
  // Disable depth write
  // pub fn rlDisableDepthMask();
  // Enable backface culling
  // pub fn rlEnableBackfaceCulling();
  // Disable backface culling
  // pub fn rlDisableBackfaceCulling();
  // Color mask control
  // pub fn rlColorMask(red: bool, green: bool, blue: bool, alpha: bool);
  // Set face culling mode
  // pub fn rlSetCullFace(mode: i32);
  // Enable scissor test
  // pub fn rlEnableScissorTest();
  // Disable scissor test
  // pub fn rlDisableScissorTest();
  // Scissor test
  // pub fn rlScissor(x: i32, y: i32, width: i32, height: i32);
  // Enable point mode
  // pub fn rlEnablePointMode();
  // Disable point mode
  // pub fn rlDisablePointMode();
  // Set the point drawing size
  // pub fn rlSetPointSize(size: f32);
  // Get the point drawing size
  // pub fn rlGetPointSize() -> f32;
  // Enable wire mode
  // pub fn rlEnableWireMode();
  // Disable wire mode
  // pub fn rlDisableWireMode();
  // Set the line drawing width
  // pub fn rlSetLineWidth(width: f32);
  // Get the line drawing width
  // pub fn rlGetLineWidth() -> f32;
  // Enable line aliasing
  // pub fn rlEnableSmoothLines();
  // Disable line aliasing
  // pub fn rlDisableSmoothLines();
  // Enable stereo rendering
  // pub fn rlEnableStereoRender();
  // Disable stereo rendering
  // pub fn rlDisableStereoRender();
  // Check if stereo render is enabled
  // pub fn rlIsStereoRenderEnabled() -> bool;

  // Clear color buffer with color
  // pub fn rlClearColor(red: u8, green: u8, blue: u8, alpha: u8);
  // Clear used screen buffers (color and depth)
  // pub fn rlClearScreenBuffers();
  // Check and log OpenGL error codes
  // pub fn rlCheckErrors();
  // Set blending mode
  // pub fn rlSetBlendMode(mode: i32);
  // Set blending mode factor and equation (using OpenGL factors)
  // pub fn rlSetBlendFactors(glSrcFactor: i32, glDstFactor: i32, glEquation: i32);
  // Set blending mode factors and equations separately (using OpenGL factors)
  // pub fn rlSetBlendFactorsSeparate(glSrcRGB: i32, glDstRGB: i32, glSrcAlpha: i32, glDstAlpha: i32, glEqRGB: i32, glEqAlpha: i32);

  //------------------------------------------------------------------------------------
  // Functions Declaration - rlgl functionality

  //------------------------------------------------------------------------------------
  // rlgl initialization functions

  // Initialize rlgl (buffers, shaders, textures, states)
  // pub fn rlglInit(width: i32, height: i32);
  // De-initialize rlgl (buffers, shaders, textures)
  // pub fn rlglClose();
  // Load OpenGL extensions (loader function required)
  // pub fn rlLoadExtensions(loader: *mut c_void);
  // Get OpenGL procedure address
  // pub fn rlGetProcAddress(proc_name: *const i8) -> *mut c_void;
  // Get current OpenGL version
  // pub fn rlGetVersion() -> i32;
  // Set current framebuffer width
  // pub fn rlSetFramebufferWidth(width: i32);
  // Get default framebuffer width
  // pub fn rlGetFramebufferWidth() -> i32;
  // Set current framebuffer height
  // pub fn rlSetFramebufferHeight(height: i32);
  // Get default framebuffer height
  // pub fn rlGetFramebufferHeight() -> i32;

  // Get default texture id
  // pub fn rlGetTextureIdDefault() -> u32;
  // Get default shader id
  // pub fn rlGetShaderIdDefault() -> u32;
  // Get default shader locations
  // pub fn rlGetShaderLocsDefault() -> *mut i32;

  // Render batch management

  // NOTE: rlgl provides a default render batch to behave like OpenGL 1.1 immediate mode

  // but this render batch API is exposed in case of custom batches are required

  // Load a render batch system
  // pub fn rlLoadRenderBatch(numBuffers: i32, bufferElements: i32) -> rlRenderBatch;
  // Unload render batch system
  // pub fn rlUnloadRenderBatch(batch: rlRenderBatch);
  // Draw render batch data (Update->Draw->Reset)
  // pub fn rlDrawRenderBatch(batch: *mut rlRenderBatch);
  // Set the active render batch for rlgl (NULL for default internal)
  // pub fn rlSetRenderBatchActive(batch: *mut rlRenderBatch);
  // Update and draw internal render batch
  // pub fn rlDrawRenderBatchActive();
  // Check internal buffer overflow for a given number of vertex
  // pub fn rlCheckRenderBatchLimit(vCount: i32) -> bool;

  // Set current texture for render batch and check buffers limits
  // pub fn rlSetTexture(id: u32);

  //------------------------------------------------------------------------------------------------------------------------

  // Vertex buffers management

  // Load vertex array (vao) if supported
  // pub fn rlLoadVertexArray() -> u32;
  // Load a vertex buffer object
  // pub fn rlLoadVertexBuffer(buffer: *const c_void, size: i32, dynamic: bool) -> u32;
  // Load vertex buffer elements object
  // pub fn rlLoadVertexBufferElement(buffer: *const c_void, size: i32, dynamic: bool) -> u32;
  // Update vertex buffer object data on GPU buffer
  // pub fn rlUpdateVertexBuffer(bufferId: u32, data: *const c_void, dataSize: i32, offset: i32);
  // Update vertex buffer elements data on GPU buffer
  // pub fn rlUpdateVertexBufferElements(id: u32, data: *const c_void, dataSize: i32, offset: i32);
  // Unload vertex array (vao)
  // pub fn rlUnloadVertexArray(vaoId: u32);
  // Unload vertex buffer object
  // pub fn rlUnloadVertexBuffer(vboId: u32);
  // Set vertex attribute data configuration
  // pub fn rlSetVertexAttribute(index: u32, compSize: i32, typ: i32, normalized: bool, stride: i32, offset: i32);
  // Set vertex attribute data divisor
  // pub fn rlSetVertexAttributeDivisor(index: u32, divisor: i32);
  // Set vertex attribute default value, when attribute to provided
  // pub fn rlSetVertexAttributeDefault(locIndex: i32, value: *const c_void, attribType: i32, count: i32);
  // Draw vertex array (currently active vao)
  // pub fn rlDrawVertexArray(offset: i32, count: i32);
  // Draw vertex array elements
  // pub fn rlDrawVertexArrayElements(offset: i32, count: i32, buffer: *const c_void);
  // Draw vertex array (currently active vao) with instancing
  // pub fn rlDrawVertexArrayInstanced(offset: i32, count: i32, instances: i32);
  // Draw vertex array elements with instancing
  // pub fn rlDrawVertexArrayElementsInstanced(offset: i32, count: i32, buffer: *const c_void, instances: i32);

  // Textures management

  // Load texture data
  // pub fn rlLoadTexture(data: *const c_void, width: i32, height: i32, format: i32, mipmapCount: i32) -> u32;
  // Load depth texture/renderbuffer (to be attached to fbo)
  // pub fn rlLoadTextureDepth(width: i32, height: i32, useRenderBuffer: bool) -> u32;
  // Load texture cubemap data
  // pub fn rlLoadTextureCubemap(data: *const c_void, size: i32, format: i32, mipmapCount: i32) -> u32;
  // Update texture with new data on GPU
  // pub fn rlUpdateTexture(id: u32, offsetX: i32, offsetY: i32, width: i32, height: i32, format: i32, data: *const c_void);
  // Get OpenGL internal formats
  // pub fn rlGetGlTextureFormats(format: i32, glInternalFormat: *mut u32, glFormat: *mut u32, glType: *mut u32);
  // Get name string for pixel format
  // pub fn rlGetPixelFormatName(format: u32) -> *const i8;
  // Unload texture from GPU memory
  // pub fn rlUnloadTexture(id: u32);
  // Generate mipmap data for selected texture
  // pub fn rlGenTextureMipmaps(id: u32, width: i32, height: i32, format: i32, mipmaps: *mut i32);
  // Read texture pixel data
  // pub fn rlReadTexturePixels(id: u32, width: i32, height: i32, format: i32) -> *mut c_void;
  // Read screen pixel data (color buffer)
  // pub fn rlReadScreenPixels(width: i32, height: i32) -> *mut u8;

  // Framebuffer management (fbo)

  // Load an empty framebuffer
  // pub fn rlLoadFramebuffer() -> u32;
  // Attach texture/renderbuffer to a framebuffer
  // pub fn rlFramebufferAttach(id: u32, texId: u32, attachType: i32, texType: i32, mipLevel: i32);
  // Verify framebuffer is complete
  // pub fn rlFramebufferComplete(id: u32) -> bool;
  // Delete framebuffer from GPU
  // pub fn rlUnloadFramebuffer(id: u32);
  // WARNING: Copy and resize framebuffer functionality only defined for software backend

  // Copy framebuffer pixel data to internal buffer
  // pub fn rlCopyFramebuffer(x: i32, y: i32, width: i32, height: i32, format: i32, pixels: *mut c_void);
  // Resize internal framebuffer
  // pub fn rlResizeFramebuffer(width: i32, height: i32);

  // Shaders management

  // Load (compile) shader and return shader id (type: RL_VERTEX_SHADER, RL_FRAGMENT_SHADER, RL_COMPUTE_SHADER)
  // pub fn rlLoadShader(code: *const i8, typ: i32) -> u32;
  // Load shader from code strings
  // pub fn rlLoadShaderProgram(vsCode: *const i8, fsCode: *const i8) -> u32;
  // Load shader program, using already loaded shader ids
  // pub fn rlLoadShaderProgramEx(vsId: u32, fsId: u32) -> u32;
  // Load compute shader program
  // pub fn rlLoadShaderProgramCompute(csId: u32) -> u32;
  // Unload shader, loaded with rlLoadShader()
  // pub fn rlUnloadShader(id: u32);
  // Unload shader program
  // pub fn rlUnloadShaderProgram(id: u32);
  // Get shader location uniform, requires shader program id
  // pub fn rlGetLocationUniform(id: u32, uniformName: *const i8) -> i32;
  // Get shader location attribute, requires shader program id
  // pub fn rlGetLocationAttrib(id: u32, attribName: *const i8) -> i32;
  // Set shader value uniform
  // pub fn rlSetUniform(locIndex: i32, value: *const c_void, uniformType: i32, count: i32);
  // Set shader value matrix
  // pub fn rlSetUniformMatrix(locIndex: i32, mat: Matrix);
  // Set shader value matrices
  // pub fn rlSetUniformMatrices(locIndex: i32, mat: *const Matrix, count: i32);
  // Set shader value sampler
  // pub fn rlSetUniformSampler(locIndex: i32, textureId: u32);
  // Set shader currently active (id and locations)
  // pub fn rlSetShader(id: u32, locs: *mut i32);

  // Compute shader management

  // Dispatch compute shader (equivalent to *draw* for graphics pipeline)
  // pub fn rlComputeShaderDispatch(groupX: u32, groupY: u32, groupZ: u32);

  // Shader buffer storage object management (ssbo)

  // Load shader storage buffer object (SSBO)
  // pub fn rlLoadShaderBuffer(size: u32, data: *const c_void, usageHint: i32) -> u32;
  // Unload shader storage buffer object (SSBO)
  // pub fn rlUnloadShaderBuffer(ssboId: u32);
  // Update SSBO buffer data
  // pub fn rlUpdateShaderBuffer(id: u32, data: *const c_void, dataSize: u32, offset: u32);
  // Bind SSBO buffer
  // pub fn rlBindShaderBuffer(id: u32, index: u32);
  // Read SSBO buffer data (GPU->CPU)
  // pub fn rlReadShaderBuffer(id: u32, dest: *mut c_void, count: u32, offset: u32);
  // Copy SSBO data between buffers
  // pub fn rlCopyShaderBuffer(destId: u32, srcId: u32, destOffset: u32, srcOffset: u32, count: u32);
  // Get SSBO buffer size
  // pub fn rlGetShaderBufferSize(id: u32) -> u32;

  // Buffer management

  // Bind image texture
  // pub fn rlBindImageTexture(id: u32, index: u32, format: i32, readonly: bool);

  // Matrix state management

  // Get internal modelview matrix
  // pub fn rlGetMatrixModelview() -> Matrix;
  // Get internal projection matrix
  // pub fn rlGetMatrixProjection() -> Matrix;
  // Get internal accumulated transform matrix
  // pub fn rlGetMatrixTransform() -> Matrix;
  // Get internal projection matrix for stereo render (selected eye)
  // pub fn rlGetMatrixProjectionStereo(eye: i32) -> Matrix;
  // Get internal view offset matrix for stereo render (selected eye)
  // pub fn rlGetMatrixViewOffsetStereo(eye: i32) -> Matrix;
  // Set a custom projection matrix (replaces internal projection matrix)
  // pub fn rlSetMatrixProjection(proj: Matrix);
  // Set a custom modelview matrix (replaces internal modelview matrix)
  // pub fn rlSetMatrixModelview(view: Matrix);
  // Set eyes projection matrices for stereo rendering
  // pub fn rlSetMatrixProjectionStereo(right: Matrix, left: Matrix);
  // Set eyes view offsets matrices for stereo rendering
  // pub fn rlSetMatrixViewOffsetStereo(right: Matrix, left: Matrix);

  // Quick and dirty cube/quad buffers load->draw->unload

  // Load and draw a cube
  // pub fn rlLoadDrawCube();
  // Load and draw a quad
  // pub fn rlLoadDrawQuad();
}
