use std::ffi::CString;

use crate::colors::BLACK;

pub struct Texture {
  texture: crate::texture_raw::TextureRaw,
  pub x: i32,
  pub y: i32,
  pub tint: crate::color::Color,
}

impl Texture {
  pub fn load(file_name: &str) -> Texture {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    return unsafe {
      Texture {
        texture: crate::ffi::LoadTexture(file_name.as_ptr()),
        x: 0,
        y: 0,
        tint: BLACK,
      }
    };
  }

  pub fn load_with_all(
    file_name: &str,
    pos_x: i32,
    pos_y: i32,
    tint: crate::color::Color,
  ) -> Texture {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    return unsafe {
      Texture {
        texture: crate::ffi::LoadTexture(file_name.as_ptr()),
        x: pos_x,
        y: pos_y,
        tint,
      }
    };
  }

  pub fn draw(&self) {
    unsafe { crate::ffi::DrawTexture(self.texture, self.x, self.y, self.tint) };
  }
}
