use std::ffi::CString;

use crate::colors::BLACK;

pub struct Texture {
  texture: crate::_texture::_Texture,
  pos_x: i32,
  pos_y: i32,
  color: crate::color::Color,
}

impl Texture {
  pub fn load(file_name: &str) -> Texture {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    return unsafe {
      Texture {
        texture: crate::ffi::LoadTexture(file_name.as_ptr()),
        pos_x: 0,
        pos_y: 0,
        color: BLACK,
      }
    };
  }

  pub fn load_with_all(
    file_name: &str,
    pos_x: i32,
    pos_y: i32,
    color: crate::color::Color,
  ) -> Texture {
    let file_name = CString::new(file_name).expect("[ERROR]: Expecting a valid path");

    return unsafe {
      Texture {
        texture: crate::ffi::LoadTexture(file_name.as_ptr()),
        pos_x,
        pos_y,
        color,
      }
    };
  }
}
