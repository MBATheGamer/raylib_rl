#[derive(Default)]
pub struct RenderTexture {
  pub(crate) raw: crate::ffi::RenderTexture,
}

impl RenderTexture {
  /// Load texture for rendering (framebuffer)
  pub fn load(width: i32, height: i32) -> RenderTexture {
    let raw = unsafe { crate::ffi::LoadRenderTexture(width, height) };

    return RenderTexture { raw };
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
