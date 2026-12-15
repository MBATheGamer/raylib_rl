#[derive(Clone, Default)]
/// RenderTexture, fbo for texture rendering
pub struct RenderTexture {
  pub(crate) raw: crate::ffi::RenderTexture,
}

impl RenderTexture {
  /// Load texture for rendering (framebuffer)
  pub fn load(width: i32, height: i32) -> RenderTexture {
    let raw = unsafe {
      crate::ffi::LoadRenderTextureEx(
        width,
        height,
        crate::pixel_format::PixelFormat::UncompressedR8G8B8A8,
      )
    };

    return RenderTexture { raw };
  }

  /// Load texture for rendering (framebuffer), with specific format
  pub fn load_ex(
    width: i32,
    height: i32,
    format: crate::pixel_format::PixelFormat,
  ) -> RenderTexture {
    let raw = unsafe { crate::ffi::LoadRenderTextureEx(width, height, format) };

    return RenderTexture { raw };
  }

  /// Check if render texture is valid (loaded in GPU)
  pub fn is_valid(&self) -> bool {
    // Validate OpenGL id (loaded on GPU) and FBO depth texture/renderbuffer attachment
    if self.id > 0 && self.depth.is_valid() && self.texture.is_valid() {
      return true; // Validate FBO texture attachment
    }

    return false;
  }

  /// draw to render texture
  pub fn texture_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginTextureMode(self.raw) };
    fun();
    unsafe { crate::ffi::EndTextureMode() };
  }
}

impl Drop for RenderTexture {
  /// Unload render texture from GPU memory (VRAM)
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadRenderTexture(self.raw) };
  }
}

impl std::ops::Deref for RenderTexture {
  type Target = crate::ffi::RenderTexture;

  fn deref(&self) -> &crate::ffi::RenderTexture {
    return &self.raw;
  }
}

impl std::ops::DerefMut for RenderTexture {
  fn deref_mut(&mut self) -> &mut crate::ffi::RenderTexture {
    return &mut self.raw;
  }
}
