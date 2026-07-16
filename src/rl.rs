pub struct Rl;

impl Rl {
  pub fn matrix<Fn: FnOnce()>(fun: Fn) {
    unsafe { crate::ffi::rlPushMatrix() };
    fun();
    unsafe { crate::ffi::rlPopMatrix() };
  }
}
