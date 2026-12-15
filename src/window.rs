/// Window-related functions container
pub struct Window;

impl Window {
  // Window-related functions

  /// Initialize window and OpenGL context
  pub fn new(width: i32, height: i32, title: &str) -> Window {
    let title = std::ffi::CString::new(title).expect("You must add title to your application");

    let profile = env!("PROFILE");

    unsafe {
      if profile == "release" {
        crate::ffi::SetTraceLogLevel(crate::prelude::TraceLogLevel::None);
      }
      crate::ffi::InitWindow(width, height, title.as_ptr());
    };

    Window
  }

  /// Set texture and rectangle to be used on shapes drawing
  pub fn set_shapes_texture(texture: crate::texture::Texture, rec: crate::rectangle::Rectangle) {
    unsafe { crate::ffi::SetShapesTexture(texture.raw, rec) };
  }

  /// Get texture that is used for shapes drawing
  pub fn shapes_texture() -> crate::texture::Texture {
    let raw = unsafe { crate::ffi::GetShapesTexture() };

    return crate::texture::Texture { raw };
  }

  /// Get texture source rectangle that is used for shapes drawing
  pub fn shapes_texture_rectangle() -> crate::rectangle::Rectangle {
    return unsafe { crate::ffi::GetShapesTextureRectangle() };
  }

  /// Check if application should close (Keyboard::Escape pressed or windows close icon clicked)
  pub fn should_close(&self) -> bool {
    unsafe { crate::ffi::WindowShouldClose() }
  }

  /// Check if window has been initialized successfully
  pub fn is_ready(&self) -> bool {
    return unsafe { crate::ffi::IsWindowReady() };
  }

  /// Check if window is currently fullscreen
  pub fn is_fullscreen(&self) -> bool {
    return unsafe { crate::ffi::IsWindowFullscreen() };
  }

  /// Check if window is currently hidden
  pub fn is_hidden(&self) -> bool {
    return unsafe { crate::ffi::IsWindowHidden() };
  }

  /// Check if window is currently minimized
  pub fn is_minimized(&self) -> bool {
    return unsafe { crate::ffi::IsWindowMinimized() };
  }

  /// Check if window is currently maximized
  pub fn is_maximized(&self) -> bool {
    return unsafe { crate::ffi::IsWindowMaximized() };
  }

  /// Check if window is currently focused
  pub fn is_focused(&self) -> bool {
    return unsafe { crate::ffi::IsWindowFocused() };
  }

  /// Check if window has been resized last frame
  pub fn is_resized(&self) -> bool {
    unsafe { crate::ffi::IsWindowResized() }
  }

  /// Check if one specific window flag is enabled
  pub fn is_state(&self, flag: crate::prelude::ConfigFlags) -> bool {
    unsafe { crate::ffi::IsWindowState(flag) }
  }

  /// Set window configuration state using flags
  pub fn set_state(&self, flag: crate::prelude::ConfigFlags) {
    unsafe { crate::ffi::SetWindowState(flag) };
  }

  /// Clear window configuration state flags
  pub fn clear_state(&self, flag: crate::prelude::ConfigFlags) {
    unsafe { crate::ffi::ClearWindowState(flag) };
  }

  /// Toggle window state: fullscreen/windowed, resizes monitor to match window resolution
  pub fn toggle_fullscreen(&self) {
    unsafe { crate::ffi::ToggleFullscreen() };
  }

  /// Toggle window state: borderless windowed, resizes window to match monitor resolution
  pub fn toggle_borderless(&self) {
    unsafe { crate::ffi::ToggleBorderlessWindowed() };
  }

  /// Set window state: maximized, if resizable
  pub fn maximize(&self) {
    unsafe { crate::ffi::MaximizeWindow() };
  }

  /// Set window state: minimized, if resizable
  pub fn minimize(&self) {
    unsafe { crate::ffi::MinimizeWindow() };
  }

  /// Restore window from being minimized/maximized
  pub fn restore(&self) {
    unsafe { crate::ffi::RestoreWindow() };
  }

  /// Set icon for window (single image, RGBA 32bit)
  pub fn set_icon(&self, image: crate::prelude::Image) {
    unsafe { crate::ffi::SetWindowIcon(image.raw) };
  }

  /// Set icon for window (multiple images, RGBA 32bit)
  pub fn set_icons(&self, images: &[crate::prelude::Image], count: i32) {
    let images: Vec<crate::ffi::Image> = images.iter().map(|image| image.raw).collect();

    unsafe { crate::ffi::SetWindowIcons(images.as_ptr(), count) };
  }

  /// Set title for window
  pub fn set_title(&self, title: &str) {
    let title = std::ffi::CString::new(title).expect("[ERROR] Expecting a valid title");

    unsafe { crate::ffi::SetWindowTitle(title.as_ptr()) };
  }

  /// Set window position on screen
  pub fn set_position(&self, x: i32, y: i32) {
    unsafe { crate::ffi::SetWindowPosition(x, y) };
  }

  /// Set monitor for the current window
  pub fn set_monitor(&self, monitor: i32) {
    unsafe { crate::ffi::SetWindowMonitor(monitor) };
  }

  /// Set window minimum dimensions (for ConfigFlag::WindowResizable)
  pub fn set_min_size(&self, width: i32, height: i32) {
    unsafe { crate::ffi::SetWindowMinSize(width, height) };
  }

  /// Set window maximum dimensions (for ConfigFlag::WindowResizable)
  pub fn set_max_size(&self, width: i32, height: i32) {
    unsafe { crate::ffi::SetWindowMaxSize(width, height) };
  }

  /// Set window dimensions
  pub fn set_size(&self, width: i32, height: i32) {
    unsafe { crate::ffi::SetWindowSize(width, height) };
  }

  /// Set window opacity [0.0..1.0]
  pub fn set_opacity(&self, opacity: f32) {
    unsafe { crate::ffi::SetWindowOpacity(opacity) };
  }

  /// Set window focused
  pub fn set_focused(&self) {
    unsafe { crate::ffi::SetWindowFocused() }
  }

  /// Get current screen width
  pub fn get_screen_width(&self) -> i32 {
    unsafe { crate::ffi::GetScreenWidth() }
  }

  /// Get current screen height
  pub fn get_screen_height(&self) -> i32 {
    unsafe { crate::ffi::GetScreenHeight() }
  }

  /// Get current render width (it considers HiDPI)
  pub fn get_render_width(&self) -> i32 {
    unsafe { crate::ffi::GetRenderWidth() }
  }

  /// Get current render height (it considers HiDPI)
  pub fn get_render_height(&self) -> i32 {
    unsafe { crate::ffi::GetRenderHeight() }
  }

  /// Get number of connected monitors
  pub fn get_monitor_count(&self) -> i32 {
    unsafe { crate::ffi::GetMonitorCount() }
  }

  /// Get current monitor where window is placed
  pub fn get_current_monitor(&self) -> i32 {
    unsafe { crate::ffi::GetCurrentMonitor() }
  }

  /// Get specified monitor position
  pub fn get_monitor_position(&self, monitor: i32) -> crate::prelude::Vector2 {
    unsafe { crate::ffi::GetMonitorPosition(monitor) }
  }

  /// Get specified monitor width (current video mode used by monitor)
  pub fn get_monitor_width(&self, monitor: i32) -> i32 {
    unsafe { crate::ffi::GetMonitorWidth(monitor) }
  }

  /// Get specified monitor height (current video mode used by monitor)
  pub fn get_monitor_height(&self, monitor: i32) -> i32 {
    unsafe { crate::ffi::GetMonitorHeight(monitor) }
  }

  /// Get specified monitor physical width in millimetres
  pub fn get_monitor_physical_width(&self, monitor: i32) -> i32 {
    unsafe { crate::ffi::GetMonitorPhysicalWidth(monitor) }
  }

  /// Get specified monitor physical height in millimetres
  pub fn get_monitor_physical_height(&self, monitor: i32) -> i32 {
    unsafe { crate::ffi::GetMonitorPhysicalHeight(monitor) }
  }

  /// Get specified monitor refresh rate
  pub fn get_monitor_refresh_rate(&self, monitor: i32) -> i32 {
    unsafe { crate::ffi::GetMonitorRefreshRate(monitor) }
  }

  /// Get window position XY on monitor
  pub fn get_position(&self) -> crate::prelude::Vector2 {
    unsafe { crate::ffi::GetWindowPosition() }
  }

  /// Get window scale DPI factor
  pub fn get_scale_dpi(&self) -> crate::prelude::Vector2 {
    unsafe { crate::ffi::GetWindowScaleDPI() }
  }

  /// Get the human-readable, UTF-8 encoded name of the specified monitor
  pub fn get_monitor_name(&self, monitor: i32) -> &'static str {
    let monitor_name = unsafe { super::ffi::GetMonitorName(monitor) };

    if monitor_name.is_null() {
      return "";
    } else {
      return unsafe {
        std::ffi::CStr::from_ptr(monitor_name)
          .to_str()
          .expect("[ERROR] Expecting a valid monitor name")
      };
    }
  }

  /// Set clipboard text content
  pub fn set_clipboard_text(&self, text: &str) {
    let text = std::ffi::CString::new(text).expect("[ERROR] Expecting a valid text");

    unsafe { crate::ffi::SetClipboardText(text.as_ptr()) };
  }

  /// Get clipboard text content
  pub fn get_clipboard_text(&self) -> &'static str {
    let text = unsafe { crate::ffi::GetClipboardText() };

    if text.is_null() {
      return "";
    } else {
      return unsafe {
        std::ffi::CStr::from_ptr(text)
          .to_str()
          .expect("[ERROR] Expecting a valid text")
      };
    }
  }

  /// Get clipboard image content
  pub fn get_clipboard_image(&self) -> crate::prelude::Image {
    let raw = unsafe { crate::ffi::GetClipboardImage() };

    return crate::prelude::Image { raw };
  }

  /// Enable waiting for events on end Window::draw(), no automatic event polling
  pub fn enable_event_waiting(&self) {
    unsafe { crate::ffi::EnableEventWaiting() };
  }

  /// Disable waiting for events on end Window::draw(), automatic events polling
  pub fn disable_event_waiting(&self) {
    unsafe { crate::ffi::DisableEventWaiting() };
  }

  // Cursor-related functions

  /// Show cursor
  pub fn show_cursor(&self) {
    unsafe { crate::ffi::ShowCursor() };
  }

  /// Hide cursor
  pub fn hide_cursor(&self) {
    unsafe { crate::ffi::HideCursor() };
  }

  /// Check if cursor is not visible
  pub fn is_cursor_hidden(&self) -> bool {
    return unsafe { crate::ffi::IsCursorHidden() };
  }

  /// Enable cursor (unlock cursor)
  pub fn enable_cursor(&self) {
    unsafe { crate::ffi::EnableCursor() };
  }

  /// Disable cursor (lock cursor)
  pub fn disable_cursor(&self) {
    unsafe { crate::ffi::DisableCursor() };
  }

  /// Check if cursor is on the screen
  pub fn is_cursor_on_screen(&self) -> bool {
    return unsafe { crate::ffi::IsCursorOnScreen() };
  }

  // Drawing-related functions

  /// Clear background (framebuffer) to color
  pub fn clear_background(&self, color: crate::color::Color) {
    // Set clear color
    unsafe { crate::ffi::rlClearColor(color.red, color.green, color.blue, color.alpha) };
    // Clear current framebuffers
    unsafe { crate::ffi::rlClearScreenBuffers() };
  }

  /// Draw canvas (framebuffer) and swap buffer (double buffering)
  pub fn draw<Fn: FnOnce()>(&self, fun: Fn) {
    unsafe { crate::ffi::BeginDrawing() };
    fun();
    unsafe { crate::ffi::EndDrawing() };
  }

  // Timing-related functions

  /// Set target FPS (maximum)
  pub fn set_target_fps(&self, fps: i32) {
    unsafe { crate::ffi::SetTargetFPS(fps) };
  }

  /// Get time in seconds for last frame drawn (delta time)
  pub fn frame_time(&self) -> f32 {
    return unsafe { crate::ffi::GetFrameTime() };
  }

  /// Get elapsed time in seconds since window initialization
  pub fn time(&self) -> f64 {
    return unsafe { crate::ffi::GetTime() };
  }

  /// Get current FPS
  pub fn fps(&self) -> i32 {
    return unsafe { crate::ffi::GetFPS() };
  }

  // Custom frame control functions
  // NOTE: Those functions are intended for advanced users that want full control over the frame processing
  // By default EndDrawing() does this job: draws everything + SwapScreenBuffer() + manage frame timing + PollInputEvents()
  // To avoid that behaviour and control frame processes manually, enable in config.h: SUPPORT_CUSTOM_FRAME_CONTROL

  /// Swap back buffer with front buffer (screen drawing)
  pub fn swap_screen_buffer(&self) {
    unsafe { crate::ffi::SwapScreenBuffer() }
  }

  /// Register all input events
  pub fn poll_input_events(&self) {
    unsafe { crate::ffi::PollInputEvents() }
  }

  /// Wait for some time (halt program execution)
  pub fn wait_time(&self, seconds: f32) {
    unsafe { crate::ffi::WaitTime(seconds) }
  }

  // Misc. functions

  /// Takes a screenshot of current screen (filename extension defines format)
  pub fn take_screenshot(file_name: &str) {
    let file_name = std::ffi::CString::new(file_name).expect("[ERROR] Expecting a valid file name");

    unsafe { crate::ffi::TakeScreenshot(file_name.as_ptr()) };
  }

  /// Set init configuration flags (view ConfigFlags)
  pub fn set_config_flags(flags: &[crate::prelude::ConfigFlags]) {
    let mut sum = 0u32;

    for flag in flags {
      sum = *flag | sum;
    }

    unsafe { crate::ffi::SetConfigFlags(sum) };
  }

  // Open URL with default system browser (if available)
  pub fn open_url(url: &str) {
    let url = std::ffi::CString::new(url).expect("[ERROR] Expecting a valid url");

    unsafe { crate::ffi::OpenURL(url.as_ptr()) };
  }

  // File access

  /// Check if file has been dropped into window
  pub fn is_file_dropped(&self) -> bool {
    unsafe { crate::ffi::IsFileDropped() }
  }

  /// Load dropped filepaths
  pub fn load_dropped_files(&self) -> crate::prelude::FilePathList {
    let raw = unsafe { crate::ffi::LoadDroppedFiles() };

    return crate::prelude::FilePathList { raw };
  }

  // Input-related functions: keyboard

  /// Set a custom key to exit program (default is ESC)
  pub fn set_exit_key(&self, key: crate::prelude::KeyboardKey) {
    unsafe { crate::ffi::SetExitKey(key) }
  }
}

impl Drop for Window {
  /// Close window and unload OpenGL context
  fn drop(&mut self) {
    unsafe { crate::ffi::CloseWindow() };
  }
}
