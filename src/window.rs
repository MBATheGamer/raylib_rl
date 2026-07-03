use std::ffi::CString;

pub struct Window;

impl Window {
  pub fn new(width: i32, height: i32, title: &str) -> Window {
    let title = CString::new(title).expect("You must add title to your application");

    unsafe {
      crate::ffi::core::InitWindow(width, height, title.as_ptr());
    };

    return Window;
  }

  pub fn get_frame_time(&self) -> f32 {
    return unsafe { crate::ffi::core::GetFrameTime() };
  }

  pub fn get_fps(&self) -> i32 {
    return unsafe { crate::ffi::core::GetFPS() };
  }

  pub fn set_target_fps(&self, fps: i32) {
    unsafe { crate::ffi::core::SetTargetFPS(fps) };
  }

  pub fn should_close(&self) -> bool {
    return unsafe { crate::ffi::core::WindowShouldClose() };
  }

  pub fn prepare(&self) {
    unsafe { crate::ffi::core::BeginDrawing() };
  }

  pub fn clear_background(&self, color: crate::color::Color) {
    unsafe { crate::ffi::core::ClearBackground(color) };
  }

  pub fn display(&self) {
    unsafe { crate::ffi::core::EndDrawing() };
  }
}

impl Drop for Window {
  fn drop(&mut self) {
    unsafe { crate::ffi::core::CloseWindow() };
  }
}
