use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - window flags",
  );

  let mut ball_position = Vector2::new(
    window.get_screen_width() as f32 / 2.0,
    window.get_screen_height() as f32 / 2.0,
  );
  let mut ball_speed = Vector2::new(5.0, 4.0);
  let ball_radius = 20.0;

  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::F.is_pressed() {
      window.toggle_fullscreen();
    }

    if KeyboardKey::R.is_pressed() {
      if window.is_state(ConfigFlags::WindowResizable) {
        window.clear_state(ConfigFlags::WindowResizable);
      } else {
        window.set_state(ConfigFlags::WindowResizable);
      }
    }

    if KeyboardKey::D.is_pressed() {
      if window.is_state(ConfigFlags::WindowUndecorated) {
        window.clear_state(ConfigFlags::WindowUndecorated);
      } else {
        window.set_state(ConfigFlags::WindowUndecorated);
      }
    }

    if KeyboardKey::H.is_pressed() {
      if !window.is_state(ConfigFlags::WindowHidden) {
        window.set_state(ConfigFlags::WindowHidden);
      }

      frames_counter = 0;
    }

    if window.is_state(ConfigFlags::WindowHidden) {
      frames_counter += 1;
      if frames_counter >= 240 {
        window.clear_state(ConfigFlags::WindowHidden);
      }
    }

    if KeyboardKey::N.is_pressed() {
      if !window.is_state(ConfigFlags::WindowMinimized) {
        window.minimize();
      }

      frames_counter = 0;
    }

    if window.is_state(ConfigFlags::WindowMinimized) {
      frames_counter += 1;
      if frames_counter >= 240 {
        window.restore();
        frames_counter = 0;
      }
    }

    if KeyboardKey::M.is_pressed() {
      if window.is_state(ConfigFlags::WindowMaximized) {
        window.restore();
      } else {
        window.maximize();
      }
    }

    if KeyboardKey::U.is_pressed() {
      if window.is_state(ConfigFlags::WindowUnfocused) {
        window.clear_state(ConfigFlags::WindowUnfocused);
      } else {
        window.set_state(ConfigFlags::WindowUnfocused);
      }
    }

    if KeyboardKey::T.is_pressed() {
      if window.is_state(ConfigFlags::WindowTopmost) {
        window.clear_state(ConfigFlags::WindowTopmost);
      } else {
        window.set_state(ConfigFlags::WindowTopmost);
      }
    }

    if KeyboardKey::A.is_pressed() {
      if window.is_state(ConfigFlags::WindowAlwaysRun) {
        window.clear_state(ConfigFlags::WindowAlwaysRun);
      } else {
        window.set_state(ConfigFlags::WindowAlwaysRun);
      }
    }

    if KeyboardKey::V.is_pressed() {
      if window.is_state(ConfigFlags::VsyncHint) {
        window.clear_state(ConfigFlags::VsyncHint);
      } else {
        window.set_state(ConfigFlags::VsyncHint);
      }
    }

    if KeyboardKey::B.is_pressed() {
      window.toggle_borderless();
    }

    // Bouncing ball logic
    ball_position.x += ball_speed.x;
    ball_position.y += ball_speed.y;
    if ball_position.x >= (window.get_screen_width() as f32 - ball_radius)
      || ball_position.x <= ball_radius
    {
      ball_speed.x *= -1.0;
    }
    if ball_position.y >= (window.get_screen_height() as f32 - ball_radius)
      || ball_position.y <= ball_radius
    {
      ball_speed.y *= -1.0;
    }

    window.draw(|| {
      if window.is_state(ConfigFlags::WindowTransparent) {
        window.clear_background(BLANK);
      } else {
        window.clear_background(RAYWHITE);
      }

      Circle::new(ball_position, ball_radius).draw(MAROON);
      Rectangle::new(
        0.0,
        0.0,
        window.get_screen_width() as f32,
        window.get_screen_height() as f32,
      )
      .draw_border_ex(4.0, RAYWHITE);

      Circle::new(Mouse::get_position(), 10.0).draw(DARKBLUE);

      Text::draw_fps(10, 10);

      Text::new(
        &format!(
          "Screen Size: [{}, {}]",
          window.get_screen_width(),
          window.get_screen_height(),
        ),
        10,
      )
      .draw(10, 40, GREEN);

      Text::new("Following flags can be set after window creation:", 10).draw(10, 60, GRAY);
      if window.is_state(ConfigFlags::FullscreenMode) {
        Text::new("[F] FLAG_FULLSCREEN_MODE: on", 10).draw(10, 80, LIME);
      } else {
        Text::new("[F] FLAG_FULLSCREEN_MODE: off", 10).draw(10, 80, MAROON);
      }
      if window.is_state(ConfigFlags::WindowResizable) {
        Text::new("[R] FLAG_WINDOW_RESIZABLE: on", 10).draw(10, 100, LIME);
      } else {
        Text::new("[R] FLAG_WINDOW_RESIZABLE: off", 10).draw(10, 100, MAROON);
      }
      if window.is_state(ConfigFlags::WindowUndecorated) {
        Text::new("[D] FLAG_WINDOW_UNDECORATED: on", 10).draw(10, 120, LIME);
      } else {
        Text::new("[D] FLAG_WINDOW_UNDECORATED: off", 10).draw(10, 120, MAROON);
      }
      if window.is_state(ConfigFlags::WindowHidden) {
        Text::new("[H] FLAG_WINDOW_HIDDEN: on", 10).draw(10, 140, LIME);
      } else {
        Text::new("[H] FLAG_WINDOW_HIDDEN: off (hides for 3 seconds)", 10).draw(10, 140, MAROON);
      }
      if window.is_state(ConfigFlags::WindowMinimized) {
        Text::new("[N] FLAG_WINDOW_MINIMIZED: on", 10).draw(10, 160, LIME);
      } else {
        Text::new(
          "[N] FLAG_WINDOW_MINIMIZED: off (restores after 3 seconds)",
          10,
        )
        .draw(10, 160, MAROON);
      }
      if window.is_state(ConfigFlags::WindowMaximized) {
        Text::new("[M] FLAG_WINDOW_MAXIMIZED: on", 10).draw(10, 180, LIME);
      } else {
        Text::new("[M] FLAG_WINDOW_MAXIMIZED: off", 10).draw(10, 180, MAROON);
      }
      if window.is_state(ConfigFlags::WindowUnfocused) {
        Text::new("[U] FLAG_WINDOW_UNFOCUSED: on", 10).draw(10, 200, LIME);
      } else {
        Text::new("[U] FLAG_WINDOW_UNFOCUSED: off", 10).draw(10, 200, MAROON);
      }
      if window.is_state(ConfigFlags::WindowTopmost) {
        Text::new("[T] FLAG_WINDOW_TOPMOST: on", 10).draw(10, 220, LIME);
      } else {
        Text::new("[T] FLAG_WINDOW_TOPMOST: off", 10).draw(10, 220, MAROON);
      }
      if window.is_state(ConfigFlags::WindowAlwaysRun) {
        Text::new("[A] FLAG_WINDOW_ALWAYS_RUN: on", 10).draw(10, 240, LIME);
      } else {
        Text::new("[A] FLAG_WINDOW_ALWAYS_RUN: off", 10).draw(10, 240, MAROON);
      }
      if window.is_state(ConfigFlags::VsyncHint) {
        Text::new("[V] FLAG_VSYNC_HINT: on", 10).draw(10, 260, LIME);
      } else {
        Text::new("[V] FLAG_VSYNC_HINT: off", 10).draw(10, 260, MAROON);
      }
      if window.is_state(ConfigFlags::BorderlessWindowedMode) {
        Text::new("[B] FLAG_BORDERLESS_WINDOWED_MODE: on", 10).draw(10, 280, LIME);
      } else {
        Text::new("[B] FLAG_BORDERLESS_WINDOWED_MODE: off", 10).draw(10, 280, MAROON);
      }

      Text::new(
        "Following flags can only be set before window creation:",
        10,
      )
      .draw(10, 320, GRAY);
      if window.is_state(ConfigFlags::WindowHighDPI) {
        Text::new("FLAG_WINDOW_HIGHDPI: on", 10).draw(10, 340, LIME);
      } else {
        Text::new("FLAG_WINDOW_HIGHDPI: off", 10).draw(10, 340, MAROON);
      }
      if window.is_state(ConfigFlags::WindowTransparent) {
        Text::new("FLAG_WINDOW_TRANSPARENT: on", 10).draw(10, 360, LIME);
      } else {
        Text::new("FLAG_WINDOW_TRANSPARENT: off", 10).draw(10, 360, MAROON);
      }
      if window.is_state(ConfigFlags::MSAA4xHint) {
        Text::new("FLAG_MSAA_4X_HINT: on", 10).draw(10, 380, LIME);
      } else {
        Text::new("FLAG_MSAA_4X_HINT: off", 10).draw(10, 380, MAROON);
      }
    });
  }
}
