use crate::texture::Texture;

#[repr(C)]
pub struct RenderTexture {
  id: u32,
  pub texture: Texture,
  pub depth: Texture,
}

impl RenderTexture {
  pub fn load(width: i32, height: i32) -> Self {
    return unsafe { crate::ffi::LoadRenderTexture(width, height) };
  }
}
