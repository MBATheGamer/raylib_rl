use std::mem::ManuallyDrop;

use crate::texture::Texture;

#[repr(C)]
#[derive(Clone, Default)]
pub struct RenderTexture {
  id: u32,
  pub texture: ManuallyDrop<Texture>,
  pub depth: ManuallyDrop<Texture>,
}

impl RenderTexture {
  pub fn load(width: i32, height: i32) -> RenderTexture {
    unsafe { crate::ffi::LoadRenderTexture(width, height) }
  }

  pub fn texture_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginTextureMode(self.clone()) };
    fun();
    unsafe { crate::ffi::EndTextureMode() };
  }
}

impl Drop for RenderTexture {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadRenderTexture(self.clone()) };
  }
}
