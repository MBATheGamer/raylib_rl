use std::env;

use raylib_rl::prelude::*;

fn main() {
  let platform = match env::var("PLATFORM") {
    Ok(platform) => platform,
    _ => format!("DESKTOP"),
  };

  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [core] example - custom frame control",
  );

  let mut previous_time = window.get_time();
  let mut delta_time = 0.0;

  let mut time_counter = 0.0;
  let mut position = 0.0;
  let mut pause = false;

  let mut target_fps = 60;

  while !window.should_close() {
    if platform != "WEB" {
      window.poll_input_events();
    }
    if KeyboardKey::Space.is_pressed() {
      pause = !pause;
    }

    if KeyboardKey::Up.is_pressed() {
      target_fps += 20;
    } else if KeyboardKey::Down.is_pressed() {
      target_fps -= 20;
    }

    if target_fps < 0 {
      target_fps = 0;
    }

    if !pause {
      position += 200.0 * delta_time;
      if position as i32 >= window.get_screen_width() {
        position = 0.0;
      }
      time_counter += delta_time;
    }

    if platform == "WEB" {
      window.poll_input_events();
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for i in 0..(window.get_screen_width() / 200) {
        Rectangle::new(
          200.0 * i as f32,
          0.0,
          1.0,
          window.get_screen_height() as f32,
        )
        .draw(SKYBLUE);
      }

      Circle::new(
        Vector2::new(position, window.get_screen_height() as f32 / 2.0 - 25.0),
        50.0,
      )
      .draw(RED);

      Text::new(&format!("{:.0} ms", time_counter * 1000.0), 20).draw(
        position as i32 - 40,
        window.get_screen_height() / 2 - 100,
        MAROON,
      );
      Text::new(&format!("PosX: {}", position as i32), 20).draw(
        position as i32 - 50,
        window.get_screen_height() / 2 + 40,
        BLACK,
      );

      Text::new(
        "Circle is moving at a constant 200 pixels/sec,\nindependently of the frame rate.",
        20,
      )
      .draw(10, 10, DARKGRAY);
      Text::new("PRESS SPACE to PAUSE MOVEMENT", 20).draw(
        10,
        window.get_screen_height() - 60,
        GRAY,
      );
      Text::new("PRESS UP | DOWN to CHANGE TARGET FPS", 20).draw(
        10,
        window.get_screen_height() - 30,
        GRAY,
      );
      Text::new(&format!("TARGET FPS: {}", target_fps), 20).draw(
        window.get_screen_width() - 220,
        10,
        LIME,
      );
      if delta_time != 0.0 {
        Text::new(&format!("CURRENT FPS: {}", (1.0 / delta_time) as i32), 20).draw(
          window.get_screen_width() - 220,
          40,
          GREEN,
        );
      }
    });

    window.swap_screen_buffer();

    let mut current_time = window.get_time();
    let update_draw_time = current_time - previous_time;

    if target_fps > 0 {
      let waiting_time = (1.0 / target_fps as f64) - update_draw_time as f64;
      if waiting_time > 0.0 {
        window.wait_time(waiting_time as f32);
        current_time = window.get_time();
        delta_time = (current_time - previous_time) as f32;
      }
    } else {
      delta_time = update_draw_time as f32;
    }

    previous_time = current_time;
  }
}
