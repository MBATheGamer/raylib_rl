use raylib_rl::prelude::*;

const STAR_COUNT: usize = 420;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - starfield effect",
  );

  let bg_color = DARKBLUE.lerp(BLACK, 0.69);

  let mut speed = 10.0 / 9.0;

  let mut draw_lines = true;

  let mut stars = vec![Vector3::zero(); STAR_COUNT];
  let mut stars_screen_pos = vec![Vector2::zero(); STAR_COUNT];

  for i in 0..STAR_COUNT {
    stars[i].x = Random::get_value(-SCREEN_WIDTH / 2, SCREEN_WIDTH / 2) as f32;
    stars[i].y = Random::get_value(-SCREEN_HEIGHT / 2, SCREEN_HEIGHT / 2) as f32;
    stars[i].z = 1.0;
  }

  window.set_target_fps(60);

  while !window.should_close() {
    let mouse_move = Mouse::get_wheel_move();
    if mouse_move != 0.0 {
      speed += 2.0 * mouse_move / 9.0;
    }
    if speed < 0.0 {
      speed = 0.1;
    } else if speed > 2.0 {
      speed = 2.0;
    }

    if KeyboardKey::Space.is_pressed() {
      draw_lines = !draw_lines;
    }

    let dt = window.get_frame_time();
    for i in 0..STAR_COUNT {
      stars[i].z -= dt * speed;

      stars_screen_pos[i] = Vector2::new(
        SCREEN_WIDTH as f32 * 0.5 + stars[i].x / stars[i].z,
        SCREEN_HEIGHT as f32 * 0.5 + stars[i].y / stars[i].z,
      );

      if stars[i].z < 0.0
        || stars_screen_pos[i].x < 0.0
        || stars_screen_pos[i].y < 0.0
        || stars_screen_pos[i].x > SCREEN_WIDTH as f32
        || stars_screen_pos[i].y > SCREEN_HEIGHT as f32
      {
        stars[i].x = Random::get_value(-SCREEN_WIDTH / 2, SCREEN_WIDTH / 2) as f32;
        stars[i].y = Random::get_value(-SCREEN_HEIGHT / 2, SCREEN_HEIGHT / 2) as f32;
        stars[i].z = 1.0;
      }
    }

    window.draw(|| {
      window.clear_background(bg_color);

      for i in 0..STAR_COUNT {
        if draw_lines {
          let t = (stars[i].z + 1.0 / 32.0).clamp(0.0, 1.0);

          if t - stars[i].z > 1e-3 {
            let start_pos = Vector2::new(
              SCREEN_WIDTH as f32 * 0.5 + stars[i].x / t,
              SCREEN_HEIGHT as f32 * 0.5 + stars[i].y / t,
            );

            Line::new(start_pos, stars_screen_pos[i]).draw(RAYWHITE);
          }
        } else {
          let radius = Utils::lerp(stars[i].z, 1.0, 5.0);

          Circle::new(stars_screen_pos[i], radius).draw(RAYWHITE);
        }
      }

      Text::new(
        &format!("[MOUSE WHEEL] Current Speed: {:.0}", 9.0 * speed / 2.0),
        20,
      )
      .draw(10, 40, RAYWHITE);
      Text::new(
        &format!(
          "[SPACE] Current draw mode: {}",
          if draw_lines { "Lines" } else { "Circles" }
        ),
        20,
      )
      .draw(10, 70, RAYWHITE);

      Text::draw_fps(10, 10);
    });
  }
}
