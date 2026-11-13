#[repr(C)]
#[derive(Clone, Copy, Default)]
/// Texture, tex data stored in GPU memory (VRAM)
pub struct Texture {
  /// OpenGL texture id
  pub(crate) id: u32,

  /// Texture base width
  pub(crate) width: i32,

  /// Texture base height
  pub(crate) height: i32,

  /// Mipmap levels, 1 by default
  pub(crate) mipmaps: i32,

  /// Data format
  pub(crate) format: crate::prelude::PixelFormat,
}

impl Texture {
  pub fn to_image(&self) -> crate::prelude::Image {
    let raw = unsafe { crate::ffi::LoadImageFromTexture(*self) };

    return crate::prelude::Image { raw };
  }

  pub fn id(&self) -> u32 {
    return self.id;
  }

  pub fn width(&self) -> i32 {
    return self.width;
  }

  pub fn height(&self) -> i32 {
    return self.height;
  }

  pub fn update<T>(&self, data: *const T) {
    unsafe { crate::ffi::UpdateTexture(*self, data as *const std::ffi::c_void) };
  }

  pub fn gen_mipmaps(&mut self) {
    unsafe { crate::ffi::GenTextureMipmaps(self) };
  }

  pub fn set_filter(&self, filter: crate::prelude::TextureFilter) {
    unsafe { crate::ffi::SetTextureFilter(*self, filter) };
  }

  pub fn set_wrap(&self, wrap: crate::prelude::TextureWrap) {
    unsafe { crate::ffi::SetTextureWrap(*self, wrap) };
  }

  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsTextureValid(*self) };
  }

  pub fn draw(&self, x: i32, y: i32, tint: crate::prelude::Color) {
    unsafe { crate::ffi::DrawTexture(*self, x, y, tint) };
  }

  pub fn draw_ex(
    &self,
    position: crate::prelude::Vector2,
    rotation: f32,
    scale: f32,
    tint: crate::prelude::Color,
  ) {
    unsafe { crate::ffi::DrawTextureEx(*self, position, rotation, scale, tint) };
  }

  pub fn draw_rec(
    &self,
    source: crate::prelude::Rectangle,
    position: crate::prelude::Vector2,
    tint: crate::prelude::Color,
  ) {
    unsafe { crate::ffi::DrawTextureRec(*self, source, position, tint) };
  }

  pub fn draw_pro(
    &self,
    source: crate::prelude::Rectangle,
    dest: crate::prelude::Rectangle,
    origin: crate::prelude::Vector2,
    rotation: f32,
    tint: crate::prelude::Color,
  ) {
    unsafe { crate::ffi::DrawTexturePro(*self, source, dest, origin, rotation, tint) };
  }

  pub fn draw_n_patch(
    &self,
    n_patch_info: crate::n_patch_info::NPatchInfo,
    dest: crate::prelude::Rectangle,
    origin: crate::prelude::Vector2,
    rotation: f32,
    tint: crate::prelude::Color,
  ) {
    unsafe { crate::ffi::DrawTextureNPatch(*self, n_patch_info, dest, origin, rotation, tint) }
  }
}
