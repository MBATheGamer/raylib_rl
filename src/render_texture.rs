use crate::texture_raw::TextureRaw;

#[repr(C)]
pub struct RenderTexture {
  id: u32,
  pub texture: TextureRaw,
  pub depth: TextureRaw,
}
