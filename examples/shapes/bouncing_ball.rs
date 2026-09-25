use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  Window::set_config_flags(&[ConfigFlags::MSAA4xHint]);

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - bouncing ball",
  );

  let mut ball_position = Vector2::new(
    window.get_screen_width() as f32 / 2.0,
    window.get_screen_height() as f32 / 2.0,
  );
  let mut ball_speed = Vector2::new(5.0, 4.0);
  let ball_radius = 20;
  let gravity = 0.2;

  let mut use_gravity = true;
  let mut pause = false;
  let mut frames_counter = 0;

  window.set_target_fps(60);

  while !window.should_close() {
    if KeyboardKey::G.is_pressed() {
      use_gravity = !use_gravity;
    }
    if KeyboardKey::Space.is_pressed() {
      pause = !pause;
    }

    if !pause {
      ball_position.x += ball_speed.x;
      ball_position.y += ball_speed.y;

      if use_gravity {
        ball_speed.y += gravity;
      }

      if ball_position.x >= (window.get_screen_width() - ball_radius) as f32
        || ball_position.x <= ball_radius as f32
      {
        ball_speed.x *= -1.0;
      }
      if ball_position.y >= (window.get_screen_height() - ball_radius) as f32
        || ball_position.y <= ball_radius as f32
      {
        ball_speed.y *= -0.95;
      }
    } else {
      frames_counter += 1;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Circle::new(ball_position, ball_radius as f32).draw(MAROON);
      Text::new("PRESS SPACE to PAUSE BALL MOVEMENT", 20).draw(
        10,
        window.get_screen_height() - 25,
        LIGHTGRAY,
      );

      if use_gravity {
        Text::new("GRAVITY: ON (Press G to disable)", 20).draw(
          10,
          window.get_screen_height() - 50,
          DARKGREEN,
        );
      } else {
        Text::new("GRAVITY: OFF (Press G to enable)", 20).draw(
          10,
          window.get_screen_height() - 50,
          RED,
        );
      }

      if pause && (frames_counter / 30) % 2 == 1 {
        Text::new("PAUSED", 30).draw(350, 200, GRAY);
      }

      Text::draw_fps(10, 10);
    });
  }
}
