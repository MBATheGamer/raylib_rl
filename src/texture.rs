use std::ffi::{c_void, CString};

use crate::{
  color::Color, image::Image, rectangle::Rectangle, texture_filter::TextureFilter,
  texture_wrap::TextureWrap, vector2::Vector2,
};

#[repr(C)]
#[derive(Clone, Default)]
pub struct Texture {
  id: u32,
  width: i32,
  height: i32,
  mipmaps: i32,
  format: i32,
}

impl Texture {
  pub fn load(file_name: &str) -> Texture {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    unsafe { crate::ffi::LoadTexture(file_name.as_ptr()) }
  }

  pub fn to_image(&self) -> Image {
    let raw = unsafe { super::ffi::LoadImageFromTexture(self.clone()) };

    return Image { raw };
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
    unsafe { crate::ffi::UpdateTexture(self.clone(), data as *const c_void) }
  }

  pub fn gen_mipmaps(&mut self) {
    unsafe { crate::ffi::GenTextureMipmaps(self) };
  }

  pub fn set_filter(&self, filter: TextureFilter) {
    unsafe { crate::ffi::SetTextureFilter(self.clone(), filter) }
  }

  pub fn set_wrap(&self, wrap: TextureWrap) {
    unsafe { crate::ffi::SetTextureWrap(self.clone(), wrap) }
  }

  pub fn is_valid(&self) -> bool {
    unsafe { crate::ffi::IsTextureValid(self.clone()) }
  }

  pub fn draw(&self, x: i32, y: i32, tint: Color) {
    unsafe { crate::ffi::DrawTexture(self.clone(), x, y, tint) };
  }
  pub fn draw_ex(&self, position: Vector2, rotation: f32, scale: f32, tint: Color) {
    unsafe { crate::ffi::DrawTextureEx(self.clone(), position, rotation, scale, tint) }
  }

  pub fn draw_rec(&self, source: Rectangle, position: Vector2, tint: Color) {
    unsafe { crate::ffi::DrawTextureRec(self.clone(), source, position, tint) };
  }

  pub fn draw_pro(
    &self,
    source: Rectangle,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
  ) {
    unsafe { crate::ffi::DrawTexturePro(self.clone(), source, dest, origin, rotation, tint) };
  }

  pub fn draw_n_patch(
    &self,
    n_patch_info: crate::n_patch_info::NPatchInfo,
    dest: Rectangle,
    origin: Vector2,
    rotation: f32,
    tint: Color,
  ) {
    unsafe {
      crate::ffi::DrawTextureNPatch(self.clone(), n_patch_info, dest, origin, rotation, tint);
    }
  }
}

impl Drop for Texture {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadTexture(self.clone()) };
  }
}
