use std::ffi::{CStr, CString};

use crate::{
  file_path_list::FilePathList, image::Image, keyboard_key::KeyboardKey, prelude::ConfigFlags,
  trace_log_level::TraceLogLevel, vector2::Vector2,
};

pub struct Window;

impl Window {
  pub fn new(width: i32, height: i32, title: &str) -> Window {
    let title = CString::new(title).expect("You must add title to your application");

    let profile = env!("PROFILE");

    unsafe {
      if profile == "release" {
        crate::ffi::SetTraceLogLevel(TraceLogLevel::None);
      }
      crate::ffi::InitWindow(width, height, title.as_ptr());
    };

    return Window;
  }

  pub fn get_clipboard(&self) -> Image {
    unsafe { crate::ffi::GetClipboardImage() }
  }

  pub fn get_frame_time(&self) -> f32 {
    return unsafe { crate::ffi::GetFrameTime() };
  }

  pub fn get_fps(&self) -> i32 {
    return unsafe { crate::ffi::GetFPS() };
  }

  pub fn set_target_fps(&self, fps: i32) {
    unsafe { crate::ffi::SetTargetFPS(fps) };
  }

  pub fn should_close(&self) -> bool {
    return unsafe { crate::ffi::WindowShouldClose() };
  }

  pub fn draw<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginDrawing() };
    fun();
    unsafe { crate::ffi::EndDrawing() };
  }

  pub fn clear_background(&self, color: crate::color::Color) {
    unsafe { crate::ffi::ClearBackground(color) };
  }

  pub fn show_cursor(&self) {
    unsafe { crate::ffi::ShowCursor() };
  }

  pub fn hide_cursor(&self) {
    unsafe { crate::ffi::HideCursor() };
  }

  pub fn is_cursor_hidden(&self) -> bool {
    return unsafe { crate::ffi::IsCursorHidden() };
  }

  pub fn enable_cursor(&self) {
    return unsafe { crate::ffi::EnableCursor() };
  }

  pub fn disable_cursor(&self) {
    return unsafe { crate::ffi::DisableCursor() };
  }

  pub fn set_config_flags(&self, flags: &[ConfigFlags]) {
    let mut sum = 0u32;

    for flag in flags {
      sum = *flag | sum;
    }

    unsafe { crate::ffi::SetConfigFlags(sum) };
  }

  pub fn get_screen_width(&self) -> i32 {
    return unsafe { crate::ffi::GetScreenWidth() };
  }

  pub fn get_screen_height(&self) -> i32 {
    return unsafe { crate::ffi::GetScreenHeight() };
  }

  pub fn toggle_fullscreen(&self) {
    unsafe { crate::ffi::ToggleFullscreen() };
  }

  pub fn is_state(&self, flag: ConfigFlags) -> bool {
    return unsafe { crate::ffi::IsWindowState(flag) };
  }

  pub fn clear_state(&self, flag: ConfigFlags) {
    unsafe { crate::ffi::ClearWindowState(flag) };
  }

  pub fn set_state(&self, flag: ConfigFlags) {
    unsafe { crate::ffi::SetWindowState(flag) };
  }

  pub fn minimize(&self) {
    unsafe { crate::ffi::MinimizeWindow() };
  }

  pub fn restore(&self) {
    unsafe { crate::ffi::RestoreWindow() };
  }

  pub fn maximize(&self) {
    unsafe { crate::ffi::MaximizeWindow() };
  }

  pub fn toggle_borderless(&self) {
    unsafe { crate::ffi::ToggleBorderlessWindowed() };
  }

  pub fn set_min_size(&self, width: i32, height: i32) {
    unsafe { crate::ffi::SetWindowMinSize(width, height) };
  }

  pub fn set_exit_key(&self, key: KeyboardKey) {
    unsafe { crate::ffi::SetExitKey(key) }
  }

  pub fn get_current_monitor(&self) -> i32 {
    return unsafe { crate::ffi::GetCurrentMonitor() };
  }

  pub fn get_monitor_count(&self) -> i32 {
    return unsafe { crate::ffi::GetMonitorCount() };
  }

  pub fn get_monitor_position(&self, monitor: i32) -> Vector2 {
    return unsafe { crate::ffi::GetMonitorPosition(monitor) };
  }

  pub fn get_monitor_name(&self, monitor: i32) -> &'static str {
    unsafe {
      let monitor_name = super::ffi::GetMonitorName(monitor);

      if monitor_name.is_null() {
        return "";
      }

      return CStr::from_ptr(monitor_name)
        .to_str()
        .expect("[ERROR] Expecting a valid monitor name");
    };
  }

  pub fn get_monitor_width(&self, monitor: i32) -> i32 {
    return unsafe { crate::ffi::GetMonitorWidth(monitor) };
  }

  pub fn get_monitor_height(&self, monitor: i32) -> i32 {
    return unsafe { crate::ffi::GetMonitorHeight(monitor) };
  }

  pub fn get_monitor_physical_width(&self, monitor: i32) -> i32 {
    return unsafe { crate::ffi::GetMonitorPhysicalWidth(monitor) };
  }

  pub fn get_monitor_physical_height(&self, monitor: i32) -> i32 {
    return unsafe { crate::ffi::GetMonitorPhysicalHeight(monitor) };
  }

  pub fn get_monitor_refresh_rate(&self, monitor: i32) -> i32 {
    return unsafe { crate::ffi::GetMonitorRefreshRate(monitor) };
  }

  pub fn set_monitor(&self, monitor: i32) {
    unsafe { crate::ffi::SetWindowMonitor(monitor) };
  }

  pub fn get_window_position(&self) -> Vector2 {
    return unsafe { crate::ffi::GetWindowPosition() };
  }

  pub fn is_file_dropped(&self) -> bool {
    return unsafe { crate::ffi::IsFileDropped() };
  }

  pub fn load_dropped_files(&self) -> FilePathList {
    return unsafe { crate::ffi::LoadDroppedFiles() };
  }

  pub fn get_time(&self) -> f64 {
    unsafe { crate::ffi::GetTime() }
  }

  pub fn poll_input_events(&self) {
    unsafe { crate::ffi::PollInputEvents() }
  }

  pub fn swap_screen_buffer(&self) {
    unsafe { crate::ffi::SwapScreenBuffer() }
  }

  pub fn wait_time(&self, seconds: f32) {
    unsafe { crate::ffi::WaitTime(seconds) }
  }

  pub fn get_scale_dpi(&self) -> Vector2 {
    unsafe { crate::ffi::GetWindowScaleDPI() }
  }

  pub fn get_render_width(&self) -> i32 {
    unsafe { crate::ffi::GetRenderWidth() }
  }

  pub fn get_render_height(&self) -> i32 {
    unsafe { crate::ffi::GetRenderHeight() }
  }

  pub fn is_resized(&self) -> bool {
    unsafe { crate::ffi::IsWindowResized() }
  }
}

impl Drop for Window {
  fn drop(&mut self) {
    unsafe { crate::ffi::CloseWindow() };
  }
}
