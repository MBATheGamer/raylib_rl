#[repr(C)]
#[derive(Clone, Copy, Default)]
/// Texture, tex data stored in GPU memory (VRAM)
pub struct Texture {
  /// OpenGL texture id
  pub(crate) id: std::ffi::c_uint,

  /// Texture base width
  pub(crate) width: std::ffi::c_int,

  /// Texture base height
  pub(crate) height: std::ffi::c_int,

  /// Mipmap levels, 1 by default
  pub(crate) mipmaps: std::ffi::c_int,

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
  pub fn update<T>(&self, pixels: *const T) {
    unsafe {
      crate::ffi::rlUpdateTexture(
        self.id,
        0,
        0,
        self.width,
        self.height,
        self.format as i32,
        pixels as *const std::ffi::c_void,
      )
    };
  }

  /// Update GPU texture rectangle with new data (pixels and rec should fit in texture)
  pub fn update_rec<T>(&self, rec: crate::rectangle::Rectangle, pixels: *const T) {
    unsafe {
      crate::ffi::rlUpdateTexture(
        self.id,
        rec.x as i32,
        rec.y as i32,
        rec.width as i32,
        rec.height as i32,
        self.format as i32,
        pixels as *const std::ffi::c_void,
      )
    };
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
    let srcrec = crate::rectangle::Rectangle {
      x: 0.0,
      y: 0.0,
      width: self.width as f32,
      height: self.height as f32,
    };
    let dstrec = crate::rectangle::Rectangle {
      x: x as f32,
      y: y as f32,
      width: self.width as f32,
      height: self.height as f32,
    };
    let origin = crate::vector2::Vector2 { x: 0.0, y: 0.0 };

    unsafe { crate::ffi::DrawTexturePro(*self, srcrec, dstrec, origin, 0.0, tint) };
  }

  /// Draw a Texture with rotation and scale
  pub fn draw_ex(
    &self,
    position: crate::prelude::Vector2,
    rotation: f32,
    scale: f32,
    tint: crate::prelude::Color,
  ) {
    let srcrec = crate::rectangle::Rectangle {
      x: 0.0,
      y: 0.0,
      width: self.width as f32,
      height: self.height as f32,
    };
    let dstrec = crate::rectangle::Rectangle {
      x: position.x,
      y: position.y,
      width: self.width as f32 * scale,
      height: self.height as f32 * scale,
    };
    let origin = crate::vector2::Vector2 { x: 0.0, y: 0.0 };

    unsafe { crate::ffi::DrawTexturePro(*self, srcrec, dstrec, origin, rotation, tint) };
  }

  /// Draw a part of a texture defined by a rectangle
  pub fn draw_rec(
    &self,
    rec: crate::prelude::Rectangle,
    position: crate::prelude::Vector2,
    tint: crate::prelude::Color,
  ) {
    let dstrec = crate::rectangle::Rectangle {
      x: position.x,
      y: position.y,
      width: rec.width.abs(),
      height: rec.height.abs(),
    };
    let origin = crate::vector2::Vector2 { x: 0.0, y: 0.0 };

    unsafe { crate::ffi::DrawTexturePro(*self, rec, dstrec, origin, 0.0, tint) };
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
