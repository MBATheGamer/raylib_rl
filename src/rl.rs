pub struct Rl;

impl Rl {
  pub fn matrix<Fn: FnOnce()>(fun: Fn) {
    unsafe { crate::ffi::rlPushMatrix() };
    fun();
    unsafe { crate::ffi::rlPopMatrix() };
  }

  pub fn translate(x: f32, y: f32, z: f32) {
    unsafe { crate::ffi::rlTranslatef(x, y, z) };
  }
}
