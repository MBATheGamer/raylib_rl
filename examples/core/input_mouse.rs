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
      10,
      10,
      20,
      DARKGRAY,
    ),
    Text::with_all(
      "Press 'H' to toggle cursor visibility",
      10,
      30,
      20,
      DARKGRAY,
    ),
    Text::with_all("CURSOR VISIBLE", 20, 60, 20, LIME),
  ];

  let input = Input::new();

  window.set_target_fps(60);

  while !window.should_close() {
    if input.is_key_pressed(KeyboardKey::H) {
      if window.is_cursor_hidden() {
        window.show_cursor();
        hints[2].set_content("CURSOR VISIBLE");
        hints[2].set_color(LIME);
      } else {
        window.hide_cursor();
        hints[2].set_content("CURSOR HIDDEN");
        hints[2].set_color(RED);
      }
    }

    ball.set_center_v(input.get_mouse_position());

    if input.is_mouse_button_pressed(MouseButton::Left) {
      ball.set_color(MAROON);
    } else if input.is_mouse_button_pressed(MouseButton::Middle) {
      ball.set_color(LIME);
    } else if input.is_mouse_button_pressed(MouseButton::Right) {
      ball.set_color(DARKBLUE);
    } else if input.is_mouse_button_pressed(MouseButton::Side) {
      ball.set_color(PURPLE);
    } else if input.is_mouse_button_pressed(MouseButton::Extra) {
      ball.set_color(YELLOW);
    } else if input.is_mouse_button_pressed(MouseButton::Forward) {
      ball.set_color(ORANGE);
    } else if input.is_mouse_button_pressed(MouseButton::Back) {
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
