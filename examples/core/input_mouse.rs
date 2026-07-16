use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input mouse",
  );

  let mut ball = Circle::with_all(Vector2::new(-100.0, -100.0), 40.0, DARKBLUE);

  let mut hints = [
    Text::with_all(
      "move ball with mouse and click mouse button to change color",
      Vector2::new(10.0, 10.0),
      20,
      DARKGRAY,
    ),
    Text::with_all(
      "Press 'H' to toggle cursor visibility",
      Vector2::new(10.0, 30.0),
      20,
      DARKGRAY,
    ),
    Text::with_all("CURSOR VISIBLE", Vector2::new(20.0, 60.0), 20, LIME),
  ];

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::H.is_pressed() {
      if window.is_cursor_hidden() {
        window.show_cursor();
        hints[2].set_content("CURSOR VISIBLE");
        hints[2].color = LIME;
      } else {
        window.hide_cursor();
        hints[2].set_content("CURSOR HIDDEN");
        hints[2].color = RED;
      }
    }

    ball.set_center_v(Mouse::get_position());

    if MouseButton::Left.is_pressed() {
      ball.set_color(MAROON);
    } else if MouseButton::Middle.is_pressed() {
      ball.set_color(LIME);
    } else if MouseButton::Right.is_pressed() {
      ball.set_color(DARKBLUE);
    } else if MouseButton::Side.is_pressed() {
      ball.set_color(PURPLE);
    } else if MouseButton::Extra.is_pressed() {
      ball.set_color(YELLOW);
    } else if MouseButton::Forward.is_pressed() {
      ball.set_color(ORANGE);
    } else if MouseButton::Back.is_pressed() {
      ball.set_color(BEIGE);
    }

    window.prepare();
    window.clear_background(RAYWHITE);

    ball.draw();

    for hint in &hints {
      hint.draw();
    }

    window.display();
  }
}
