use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - window should close",
  );

  window.set_exit_key(KeyboardKey::Null);

  let mut exit_window_requested = false;
  let mut exit_window = false;

  window.set_target_fps(60);

  while !exit_window {
    if window.should_close() || KeyboardKey::Escape.is_pressed() {
      exit_window_requested = true;
    }

    if exit_window_requested {
      if KeyboardKey::Y.is_pressed() {
        exit_window = true;
      } else if KeyboardKey::N.is_pressed() {
        exit_window_requested = false;
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      if exit_window_requested {
        Rectangle::new(0.0, 100.0, SCREEN_WIDTH as f32, 200.0).draw(BLACK);
        Text::new("Are you sure you want to exit program? [Y/N]", 30).draw(40, 180, WHITE);
      } else {
        Text::new("Try to close the window to get confirmation message!", 20)
          .draw(120, 200, LIGHTGRAY);
      }
    });
  }
}
