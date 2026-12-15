#[derive(Clone, Copy)]
/// Scissor struct
pub struct Scissor {
  x: i32,
  y: i32,
  width: i32,
  height: i32,
}

impl Scissor {
  /// Scissor constructor
  pub fn new(x: i32, y: i32, width: i32, height: i32) -> Scissor {
    Scissor {
      x,
      y,
      width,
      height,
    }
  }

  /// Scissor mode (define screen area for following drawing)
  pub fn draw_mode<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginScissorMode(self.x, self.y, self.width, self.height) };
    fun();

    // EndScissorMode()
    unsafe { crate::ffi::rlDrawRenderBatchActive() };
    unsafe { crate::ffi::rlDisableScissorTest() };
  }
}
