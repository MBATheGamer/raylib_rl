use crate::color::Color;

unsafe extern "C" {
  // Window-related functions
  pub fn InitWindow(width: i32, height: i32, title: *const i8);
  pub fn CloseWindow();
  pub fn WindowShouldClose() -> bool;

  // Drawing-related functions
  pub fn ClearBackground(color: Color);
  pub fn BeginDrawing();
  pub fn EndDrawing();

  // Timing-related functions
  pub fn SetTargetFPS(fps: i32);
  pub fn GetFrameTime() -> f32;
  pub fn GetFPS() -> i32;
}
