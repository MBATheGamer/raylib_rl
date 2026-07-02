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

  let mut text = Text::new("Congrats! You created your first window!");

  text.set_position(190, 200);
  text.set_font_size(20);
  text.set_color(LIGHTGRAY);

  while !window.should_close() {
    window.prepare();
    window.clear_background(RAYWHITE);
    text.draw();
    window.display();
  }
}
