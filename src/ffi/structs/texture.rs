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
  /// Get texture id
  pub fn id(&self) -> u32 {
    return self.id;
  }

  /// Get texture width
  pub fn width(&self) -> i32 {
    return self.width;
  }

  /// Get texture height
  pub fn height(&self) -> i32 {
    return self.height;
  }

  /// Load image from GPU texture data
  pub fn to_image(self) -> crate::prelude::Image {
    let raw = unsafe { crate::ffi::LoadImageFromTexture(self) };

    return crate::prelude::Image { raw };
  }

  /// Check if texture is valid (loaded in GPU)
  pub fn is_valid(&self) -> bool {
    return unsafe { crate::ffi::IsTextureValid(*self) };
  }

  /// Update GPU texture with new data (pixels should be able to fill texture)
  pub fn update<T>(&self, data: *const T) {
    unsafe { crate::ffi::UpdateTexture(*self, data as *const std::ffi::c_void) };
  }

  /// Generate GPU mipmaps for a texture
  pub fn gen_mipmaps(&mut self) {
    unsafe { crate::ffi::GenTextureMipmaps(self) };
  }

  /// Set texture scaling filter mode
  pub fn set_filter(&self, filter: crate::prelude::TextureFilter) {
    unsafe { crate::ffi::SetTextureFilter(*self, filter) };
  }

  /// Set texture wrapping mode
  pub fn set_wrap(&self, wrap: crate::prelude::TextureWrap) {
    unsafe { crate::ffi::SetTextureWrap(*self, wrap) };
  }

  /// Draw a Texture
  pub fn draw(&self, x: i32, y: i32, tint: crate::prelude::Color) {
    unsafe { crate::ffi::DrawTexture(*self, x, y, tint) };
  }

  /// Draw a Texture with rotation and scale
  pub fn draw_ex(
    &self,
    position: crate::prelude::Vector2,
    rotation: f32,
    scale: f32,
    tint: crate::prelude::Color,
  ) {
    unsafe { crate::ffi::DrawTextureEx(*self, position, rotation, scale, tint) };
  }

  /// Draw a part of a texture defined by a rectangle
  pub fn draw_rec(
    &self,
    source: crate::prelude::Rectangle,
    position: crate::prelude::Vector2,
    tint: crate::prelude::Color,
  ) {
    unsafe { crate::ffi::DrawTextureRec(*self, source, position, tint) };
  }

  /// Draw a part of a texture defined by a source rectangle to destination rectangle, with scaling and rotation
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

  /// Draw a texture (or part of it) that stretches or shrinks nicely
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
