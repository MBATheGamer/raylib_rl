#[repr(C)]
pub struct Shader {
  pub id: u32,
  pub locs: *mut i32,
}
