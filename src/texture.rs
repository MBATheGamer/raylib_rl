use std::ffi::{c_void, CString};

use crate::{
  color::Color, image::Image, rectangle::Rectangle, texture_filter::TextureFilter, vector2::Vector2,
};

#[repr(C)]
#[derive(Clone, Default)]
pub struct Texture {
  id: u32,
  pub width: i32,
  pub height: i32,
  mipmaps: i32,
  format: i32,
}

impl Texture {
  pub fn load(file_name: &str) -> Self {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    return unsafe { crate::ffi::LoadTexture(file_name.as_ptr()) };
  }

  pub fn load_from_image(image: Image) -> Texture {
    return unsafe { crate::ffi::LoadTextureFromImage(image) };
  }

  pub fn update(&self, pixels: *const c_void) {
    unsafe { crate::ffi::UpdateTexture(self.clone(), pixels) }
  }

  pub fn gen_mipmaps(&mut self) {
    unsafe { crate::ffi::GenTextureMipmaps(self) };
  }

  pub fn set_filter(&self, filter: TextureFilter) {
    unsafe { crate::ffi::SetTextureFilter(self.clone(), filter) }
  }

  pub fn is_valid(&self) -> bool {
    unsafe { crate::ffi::IsTextureValid(self.clone()) }
  }

  pub fn draw(&self, x: i32, y: i32, tint: Color) {
    unsafe { crate::ffi::DrawTexture(self.clone(), x, y, tint) };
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
}

impl Drop for Texture {
  fn drop(&mut self) {
    unsafe { crate::ffi::UnloadTexture(self.clone()) };
  }
}
