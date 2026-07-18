use crate::texture_raw::TextureRaw;

#[repr(C)]
pub struct RenderTexture {
  id: u32,
  pub texture: TextureRaw,
  pub depth: TextureRaw,
}

impl RenderTexture {
  pub fn load(width: i32, height: i32) -> Self {
    return unsafe { crate::ffi::LoadRenderTexture(width, height) };
  }
}
