use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - basic window",
  );

  window.set_target_fps(60);

  let text = Text::with_all(
    "Congrats! You created your first window!",
    190,
    200,
    20,
    LIGHTGRAY,
  );

  while !window.should_close() {
    window.prepare();
    window.clear_background(RAYWHITE);
    text.draw();
    window.display();
  }
}
