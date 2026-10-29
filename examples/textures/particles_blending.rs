use raylib_rl::prelude::*;

const MAX_PARTICLES: usize = 200;

#[derive(Clone, Copy)]
struct Particle {
  position: Vector2,
  color: Color,
  alpha: f32,
  size: f32,
  rotation: f32,
  active: bool,
}

impl Default for Particle {
  fn default() -> Self {
    Self {
      position: Vector2::zero(),
      color: BLACK,
      alpha: Default::default(),
      size: Default::default(),
      rotation: Default::default(),
      active: Default::default(),
    }
  }
}

fn main() {
  const SCREEN_WIDTH: i32 = 800;
  const SCREEN_HEIGHT: i32 = 450;

  let window = Window::new(
    SCREEN_WIDTH,
    SCREEN_HEIGHT,
    "raylib [textures] example - particles blending",
  );

  let mut mouse_tail = [Particle::default(); MAX_PARTICLES];

  for i in 0..MAX_PARTICLES {
    mouse_tail[i].position = Vector2::new(0.0, 0.0);
    mouse_tail[i].color = Color::new(
      Random::get_value(0, 255) as u8,
      Random::get_value(0, 255) as u8,
      Random::get_value(0, 255) as u8,
      255,
    );
    mouse_tail[i].alpha = 1.0;
    mouse_tail[i].size = Random::get_value(1, 30) as f32 / 20.0;
    mouse_tail[i].rotation = Random::get_value(0, 360) as f32;
    mouse_tail[i].active = false;
  }

  let gravity = 3.0;

  let smoke = Texture::load("resources/spark_flame.png");

  let mut blending = BlendMode::Alpha;

  window.set_target_fps(60);

  while !window.should_close() {
    let mut i = 0;
    while i < MAX_PARTICLES {
      if !mouse_tail[i].active {
        mouse_tail[i].active = true;
        mouse_tail[i].alpha = 1.0;
        mouse_tail[i].position = Mouse::get_position();
        i = MAX_PARTICLES;
      }

      i += 1;
    }

    for i in 0..MAX_PARTICLES {
      if mouse_tail[i].active {
        mouse_tail[i].position.y += gravity / 2.0;
        mouse_tail[i].alpha -= 0.005;

        if mouse_tail[i].alpha <= 0.0 {
          mouse_tail[i].active = false;
        }

        mouse_tail[i].rotation += 2.0;
      }
    }

    if KeyboardKey::Space.is_pressed() {
      blending = if blending == BlendMode::Alpha {
        BlendMode::Additive
      } else {
        BlendMode::Alpha
      };
    }

    window.draw(|| {
      window.clear_background(DARKGRAY);

      blending.blend_mode(|| {
        for i in 0..MAX_PARTICLES {
          if mouse_tail[i].active {
            smoke.draw_pro(
              Rectangle::new(0.0, 0.0, smoke.width() as f32, smoke.height() as f32),
              Rectangle::new(
                mouse_tail[i].position.x,
                mouse_tail[i].position.y,
                smoke.width() as f32 * mouse_tail[i].size,
                smoke.height() as f32 * mouse_tail[i].size,
              ),
              Vector2::new(
                smoke.width() as f32 * mouse_tail[i].size / 2.0,
                smoke.height() as f32 * mouse_tail[i].size / 2.0,
              ),
              mouse_tail[i].rotation,
              mouse_tail[i].color.fade(mouse_tail[i].alpha),
            );
          }
        }
      });

      Text::new("PRESS SPACE to CHANGE BLENDING MODE", 20).draw(180, 20, BLACK);

      if blending == BlendMode::Alpha {
        Text::new("ALPHA BLENDING", 20).draw(290, SCREEN_HEIGHT - 40, BLACK);
      } else {
        Text::new("ADDITIVE BLENDING", 20).draw(280, SCREEN_HEIGHT - 40, RAYWHITE);
      }
    });
  }
}
