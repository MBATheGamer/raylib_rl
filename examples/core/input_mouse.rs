use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - input mouse",
  );

  let mut ball = Circle::new(Vector2::new(-100.0, -100.0), 40.0);

  let mut hints = [
    Text::new(
      "move ball with mouse and click mouse button to change color",
      20,
    ),
    Text::new("Press 'H' to toggle cursor visibility", 20),
    Text::new("CURSOR VISIBLE", 20),
  ];

  window.set_target_fps(60);

  let mut ball_color = DARKBLUE;

  while !window.should_close() {
    if KeyboardKey::H.is_pressed() {
      if window.is_cursor_hidden() {
        window.show_cursor();
        hints[2].set_content("CURSOR VISIBLE");
      } else {
        window.hide_cursor();
        hints[2].set_content("CURSOR HIDDEN");
      }
    }

    ball.center = Mouse::get_position();

    ball_color = if MouseButton::Left.is_pressed() {
      MAROON
    } else if MouseButton::Middle.is_pressed() {
      LIME
    } else if MouseButton::Right.is_pressed() {
      DARKBLUE
    } else if MouseButton::Side.is_pressed() {
      PURPLE
    } else if MouseButton::Extra.is_pressed() {
      YELLOW
    } else if MouseButton::Forward.is_pressed() {
      ORANGE
    } else if MouseButton::Back.is_pressed() {
      BEIGE
    } else {
      ball_color
    };

    window.draw(|| {
      window.clear_background(RAYWHITE);

      ball.draw(ball_color);

      hints[0].draw(10, 10, DARKGRAY);
      hints[1].draw(10, 30, DARKGRAY);
      hints[2].draw(20, 60, if window.is_cursor_hidden() { RED } else { LIME });
    });
  }
}
