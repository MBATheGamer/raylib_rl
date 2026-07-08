#[repr(C)]
#[derive(Clone, Copy)]
pub struct _Texture {
  id: u32,
  width: i32,
  height: i32,
  mipmaps: i32,
  format: i32,
}
