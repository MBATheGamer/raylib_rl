use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input keys",
  );

  let mut ball = Circle::with_all(
    Vector2::new(SCREEN_WIDTH as f32 / 2.0, SCREEN_HEIGHT as f32 / 2.0),
    50.0,
    MAROON,
  );

  let hint = Text::with_all("move the ball with arrow keys", 10, 10, 20, DARKGRAY);

  let input = Input::new();

  window.set_target_fps(60);

  while !window.should_close() {
    ball.mut_center().x += if input.is_key_down(KeyboardKey::Right) {
      2.0
    } else if input.is_key_down(KeyboardKey::Left) {
      -2.0
    } else {
      0.0
    };

    ball.mut_center().y += if input.is_key_down(KeyboardKey::Up) {
      -2.0
    } else if input.is_key_down(KeyboardKey::Down) {
      2.0
    } else {
      0.0
    };

    window.prepare();
    window.clear_background(RAYWHITE);
    hint.draw();
    ball.draw();
    window.display();
  }
}
