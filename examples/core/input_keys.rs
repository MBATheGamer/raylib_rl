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

  let hint = Text::with_all(
    "move the ball with arrow keys",
    Vector2::new(10.0, 10.0),
    20,
    DARKGRAY,
  );

  window.set_target_fps(60);

  while !window.should_close() {
    ball.mut_center().x += if KeyboardKey::Right.is_down() {
      2.0
    } else if KeyboardKey::Left.is_down() {
      -2.0
    } else {
      0.0
    };

    ball.mut_center().y += if KeyboardKey::Up.is_down() {
      -2.0
    } else if KeyboardKey::Down.is_down() {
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
