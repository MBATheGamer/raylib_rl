use raylib_rl::prelude::*;

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [shapes] example - collision area",
  );

  let mut box_a = Rectangle::new(
    10.0,
    window.get_screen_height() as f32 / 2.0 - 50.0,
    200.0,
    100.0,
  );
  let mut box_aspeed_x = 4;

  let mut box_b = Rectangle::new(
    window.get_screen_width() as f32 / 2.0 - 30.0,
    window.get_screen_height() as f32 / 2.0 - 30.0,
    60.0,
    60.0,
  );

  let mut box_collision = Rectangle::new(0.0, 0.0, 0.0, 0.0);

  let screen_upper_limit = 40;

  let mut pause = false;

  window.set_target_fps(60);

  while !window.should_close() {
    if !pause {
      box_a.x += box_aspeed_x as f32;
    }

    if (box_a.x + box_a.width) >= window.get_screen_width() as f32 || box_a.x <= 0.0 {
      box_aspeed_x *= -1;
    }

    box_b.x = Mouse::get_x() as f32 - box_b.width / 2.0;
    box_b.y = Mouse::get_y() as f32 - box_b.height / 2.0;

    if box_b.x + box_b.width >= window.get_screen_width() as f32 {
      box_b.x = window.get_screen_width() as f32 - box_b.width;
    } else if box_b.x <= 0.0 {
      box_b.x = 0.0;
    }

    if box_b.y + box_b.height >= window.get_screen_height() as f32 {
      box_b.y = window.get_screen_height() as f32 - box_b.height;
    } else if box_b.y <= screen_upper_limit as f32 {
      box_b.y = screen_upper_limit as f32;
    }

    let collision = box_a.intersects(box_b);

    if collision {
      box_collision = box_a.intersection(box_b);
    }

    if KeyboardKey::Space.is_pressed() {
      pause = !pause;
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, screen_upper_limit as f32).draw(if collision {
        RED
      } else {
        BLACK
      });

      box_a.draw(GOLD);
      box_b.draw(BLUE);

      if collision {
        box_collision.draw(LIME);

        Text::new("COLLISION!", 20).draw(
          window.get_screen_width() / 2 - Text::new("COLLISION!", 20).measure() / 2,
          screen_upper_limit / 2 - 10,
          BLACK,
        );

        Text::new(
          &format!(
            "Collision Area: {}",
            box_collision.width as i32 * box_collision.height as i32
          ),
          20,
        )
        .draw(
          window.get_screen_width() / 2 - 100,
          screen_upper_limit + 10,
          BLACK,
        );
      }

      Text::new("Press SPACE to PAUSE/RESUME", 20).draw(20, SCREEN_HEIGHT - 35, LIGHTGRAY);

      Text::draw_fps(10, 10);
    });
  }
}
