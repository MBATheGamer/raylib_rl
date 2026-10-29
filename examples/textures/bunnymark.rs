use raylib_rl::prelude::*;

const MAX_BUNNIES: usize = 80000;

const MAX_BATCH_ELEMENTS: usize = 8192;

#[derive(Clone, Copy)]
struct Bunny {
  position: Vector2,
  speed: Vector2,
  color: Color,
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - bunnymark",
  );

  let tex_bunny = Texture::load("resources/raybunny.png");

  let mut bunnies: Vec<Bunny> = vec![];

  let mut paused = false;

  while !window.should_close() {
    if MouseButton::Left.is_down() {
      for _ in 0..100 {
        if bunnies.len() < MAX_BUNNIES {
          bunnies.push(Bunny {
            position: Mouse::get_position(),
            speed: Vector2::new(
              Random::get_value(-250, 250) as f32,
              Random::get_value(-250, 250) as f32,
            ),
            color: Color::new(
              Random::get_value(50, 240) as u8,
              Random::get_value(80, 240) as u8,
              Random::get_value(100, 240) as u8,
              255,
            ),
          });
        }
      }
    }

    if KeyboardKey::P.is_pressed() {
      paused = !paused;
    }

    if !paused {
      for bunny in &mut bunnies {
        bunny.position.x += bunny.speed.x * window.get_frame_time();
        bunny.position.y += bunny.speed.y * window.get_frame_time();

        if (bunny.position.x + tex_bunny.width() as f32 / 2.0) > window.get_screen_width() as f32
          || (bunny.position.x + tex_bunny.width() as f32 / 2.0) < 0.0
        {
          bunny.speed.x *= -1.0;
        }
        if (bunny.position.y + tex_bunny.height() as f32 / 2.0) > window.get_screen_height() as f32
          || (bunny.position.y + tex_bunny.height() as f32 / 2.0 - 40.0) < 0.0
        {
          bunny.speed.y *= -1.0;
        }
      }
    }

    window.draw(|| {
      window.clear_background(RAYWHITE);

      for bunny in &bunnies {
        tex_bunny.draw(
          bunny.position.x as i32,
          bunny.position.y as i32,
          bunny.color,
        );
      }

      Rectangle::new(0.0, 0.0, SCREEN_WIDTH as f32, 40.0).draw(BLACK);
      Text::new(&format!("bunnies: {}", bunnies.len()), 20).draw(120, 10, GREEN);
      Text::new(
        &format!(
          "batched draw calls: {}",
          1 + bunnies.len() / MAX_BATCH_ELEMENTS
        ),
        20,
      )
      .draw(320, 10, MAROON);

      Text::draw_fps(10, 10);
    });
  }
}
