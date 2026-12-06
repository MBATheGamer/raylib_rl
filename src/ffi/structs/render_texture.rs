#[repr(C)]
#[derive(Clone, Copy, Default)]
/// RenderTexture, fbo for texture rendering
pub struct RenderTexture {
  /// OpenGL framebuffer object id
  pub(crate) id: std::ffi::c_uint,

  /// Color buffer attachment texture
  pub(crate) texture: crate::ffi::Texture,

  /// Depth buffer attachment texture
  pub(crate) depth: crate::ffi::Texture,
}

impl RenderTexture {
  pub fn texture(&self) -> &super::Texture {
    return &self.texture;
  }
}
